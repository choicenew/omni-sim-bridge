// OmniSIM Bridge Source-Available Noncommercial License
// Copyright (c) 2026 choicenew. All rights reserved.
// See LICENSE in the repository root for full terms.

//! VoWiFi / Wi-Fi Calling tunnel primitives modeled on RFC 4187 (EAP-AKA),
//! RFC 3948 (UDP NAT-T port 4500), RFC 4303 (ESP framing), and 3GPP TS 24.302
//! (`epdg` -> `P-CSCF` IMS registration flow, as in `pagecat/vowifi_gateway`).

use crate::{epdg_fqdn, IkeExchangeType, IkeV2Header, IkeV2Session, IkeV2State, VoWifiError};

/// Standard 4-byte non-ESP marker prepended to IKEv2 packets on UDP port 4500.
pub const NATT_NON_ESP_MARKER: [u8; 4] = [0, 0, 0, 0];

/// Standard UDP ports for IKEv2 / VoWiFi ePDG negotiation.
pub const IKEV2_UDP_PORT: u16 = 500;
pub const IKEV2_NATT_UDP_PORT: u16 = 4500;

/// 16-byte USIM RAND/AUTN challenge received during `EAP-AKA` `IKE_AUTH`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EapAkaChallenge {
    pub rand: [u8; 16],
    pub autn: [u8; 16],
}

/// Result of a USIM `AUTHENTICATE` (3G security context) APDU call.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EapAkaResponse {
    Success {
        res: Vec<u8>,
        ck: [u8; 16],
        ik: [u8; 16],
    },
    /// UMTS synchronization failure (SQN out of range); carries 14-byte `AUTS`.
    SyncFailure { auts: [u8; 14] },
}

/// Pluggable SIM/eUICC authentication backend (Android OMAPI, PC/SC, `lpac`, or test mock).
pub trait SimAkaProvider {
    fn imsi(&self) -> Result<String, VoWifiError>;
    fn authenticate(&mut self, challenge: &EapAkaChallenge) -> Result<EapAkaResponse, VoWifiError>;
}

/// Deterministic in-memory USIM mock for headless VoWiFi tunnel testing.
#[derive(Debug, Clone)]
pub struct MockSimAkaProvider {
    pub imsi_value: String,
    pub force_sync_failure_once: bool,
    sync_failed: bool,
}

impl MockSimAkaProvider {
    pub fn new(imsi: impl Into<String>) -> Self {
        Self {
            imsi_value: imsi.into(),
            force_sync_failure_once: false,
            sync_failed: false,
        }
    }
}

impl SimAkaProvider for MockSimAkaProvider {
    fn imsi(&self) -> Result<String, VoWifiError> {
        Ok(self.imsi_value.clone())
    }

    fn authenticate(&mut self, challenge: &EapAkaChallenge) -> Result<EapAkaResponse, VoWifiError> {
        if self.force_sync_failure_once && !self.sync_failed {
            self.sync_failed = true;
            return Ok(EapAkaResponse::SyncFailure { auts: [0xA5; 14] });
        }
        // Deterministic XOR derivation strictly for local test simulation (never for production crypto).
        let mut ck = [0u8; 16];
        let mut ik = [0u8; 16];
        for i in 0..16 {
            ck[i] = challenge.rand[i] ^ 0x5A;
            ik[i] = challenge.autn[i] ^ 0x3C;
        }
        let res = challenge.rand[..8]
            .iter()
            .zip(challenge.autn[..8].iter())
            .map(|(a, b)| a ^ b)
            .collect();
        Ok(EapAkaResponse::Success { res, ck, ik })
    }
}

/// Builds a minimal RFC 7296 `IKE_SA_INIT` packet with the given initiator SPI.
pub fn build_sa_init_packet(initiator_spi: u64, payload: &[u8]) -> Vec<u8> {
    let total_len = (crate::IKEV2_HEADER_LEN + payload.len()) as u32;
    let hdr = IkeV2Header {
        initiator_spi,
        responder_spi: 0,
        next_payload: 33, // SA
        version: crate::IKEV2_VERSION,
        exchange_type: IkeExchangeType::IkeSaInit,
        flags: 0x08, // Initiator flag
        message_id: 0,
        length: total_len,
    };
    let mut out = Vec::with_capacity(total_len as usize);
    out.extend_from_slice(&hdr.encode());
    out.extend_from_slice(payload);
    out
}

/// Prepends the 4-byte zero non-ESP marker for UDP port 4500 NAT-T transport (RFC 3948).
pub fn encode_natt_udp4500(ike_packet: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(NATT_NON_ESP_MARKER.len() + ike_packet.len());
    out.extend_from_slice(&NATT_NON_ESP_MARKER);
    out.extend_from_slice(ike_packet);
    out
}

/// Strips the 4-byte zero non-ESP marker from a UDP port 4500 IKEv2 datagram.
pub fn decode_natt_udp4500(datagram: &[u8]) -> Option<&[u8]> {
    datagram.strip_prefix(&NATT_NON_ESP_MARKER)
}

/// Minimal RFC 4303 ESP header (8 bytes: SPI + monotonic sequence number).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EspHeader {
    pub spi: u32,
    pub seq: u32,
}

impl EspHeader {
    pub const LEN: usize = 8;

    pub fn encode(&self) -> [u8; Self::LEN] {
        let mut buf = [0u8; Self::LEN];
        buf[0..4].copy_from_slice(&self.spi.to_be_bytes());
        buf[4..8].copy_from_slice(&self.seq.to_be_bytes());
        buf
    }

    pub fn decode(bytes: &[u8]) -> Option<Self> {
        if bytes.len() < Self::LEN {
            return None;
        }
        let spi = u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
        let seq = u32::from_be_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]);
        Some(Self { spi, seq })
    }
}

/// Configuration for a VoWiFi / Wi-Fi Calling tunnel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VoWifiTunnelConfig {
    pub mcc: String,
    pub mnc: String,
    pub apn: String,
    pub use_natt_4500: bool,
}

impl VoWifiTunnelConfig {
    pub fn new(mcc: impl Into<String>, mnc: impl Into<String>) -> Self {
        Self {
            mcc: mcc.into(),
            mnc: mnc.into(),
            apn: "ims".to_string(),
            use_natt_4500: true,
        }
    }
}

/// Established VoWiFi tunnel metadata ready for IMS SIP registration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EstablishedVoWifiTunnel {
    pub epdg: String,
    pub imsi: String,
    pub port: u16,
    pub pcscf_ipv4: Option<String>,
    pub esp_spi: u32,
    pub next_esp_seq: u32,
}

/// Drives the full `SA_INIT -> EAP-AKA AUTH -> Established` state machine using
/// any [`SimAkaProvider`]. Returns the ready-to-register IMS tunnel summary.
pub fn establish_tunnel_with_sim<P: SimAkaProvider>(
    cfg: &VoWifiTunnelConfig,
    sim: &mut P,
    initiator_spi: u64,
    challenge: &EapAkaChallenge,
    pcscf_ipv4: Option<String>,
) -> Result<(IkeV2Session, EstablishedVoWifiTunnel), VoWifiError> {
    let epdg = epdg_fqdn(&cfg.mcc, &cfg.mnc)?;
    let imsi = sim.imsi()?;
    let mut session = IkeV2Session::new(&epdg, initiator_spi);
    session.transition(IkeV2State::SaInitSent)?;
    session.transition(IkeV2State::AuthChallenge)?;
    session.transition(IkeV2State::EapAkaSubmitted)?;

    match sim.authenticate(challenge)? {
        EapAkaResponse::Success { .. } => {
            session.transition(IkeV2State::Established)?;
        }
        EapAkaResponse::SyncFailure { .. } => {
            // One resynchronization retry is required by RFC 4187 §6.3.3.
            match sim.authenticate(challenge)? {
                EapAkaResponse::Success { .. } => {
                    session.transition(IkeV2State::Established)?;
                }
                EapAkaResponse::SyncFailure { .. } => {
                    session.transition(IkeV2State::Closed)?;
                    return Err(VoWifiError::IpsecParseFailed(
                        "EAP-AKA sync failure persisted after retry".to_string(),
                    ));
                }
            }
        }
    }

    let tunnel = EstablishedVoWifiTunnel {
        epdg,
        imsi,
        port: if cfg.use_natt_4500 {
            IKEV2_NATT_UDP_PORT
        } else {
            IKEV2_UDP_PORT
        },
        pcscf_ipv4,
        esp_spi: (initiator_spi & 0xFFFF_FFFF) as u32,
        next_esp_seq: 1,
    };
    Ok((session, tunnel))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn natt_and_esp_framing_round_trip() {
        let sa_init = build_sa_init_packet(0xDEAD_BEEF_CAFE_BABE, &[0x01, 0x02, 0x03, 0x04]);
        let natt = encode_natt_udp4500(&sa_init);
        assert_eq!(&natt[..4], &NATT_NON_ESP_MARKER);
        let unwrapped = decode_natt_udp4500(&natt).unwrap();
        assert_eq!(unwrapped, sa_init.as_slice());
        assert!(decode_natt_udp4500(&[1, 2, 3, 4]).is_none());

        let esp = EspHeader {
            spi: 0x1122_3344,
            seq: 42,
        };
        let encoded = esp.encode();
        assert_eq!(EspHeader::decode(&encoded), Some(esp));
        assert!(EspHeader::decode(&[0u8; 4]).is_none());
    }

    #[test]
    fn establish_tunnel_handles_normal_and_sync_failure_retry() {
        let cfg = VoWifiTunnelConfig::new("310", "260");
        let challenge = EapAkaChallenge {
            rand: [0x11; 16],
            autn: [0x22; 16],
        };
        let mut sim = MockSimAkaProvider::new("310260123456789");
        sim.force_sync_failure_once = true;

        let (session, tunnel) = establish_tunnel_with_sim(
            &cfg,
            &mut sim,
            0x0102_0304_0506_0708,
            &challenge,
            Some("10.11.12.13".to_string()),
        )
        .unwrap();

        assert_eq!(session.state, IkeV2State::Established);
        assert_eq!(tunnel.epdg, "epdg.epc.mnc260.mcc310.pub.3gppnetwork.org");
        assert_eq!(tunnel.imsi, "310260123456789");
        assert_eq!(tunnel.port, IKEV2_NATT_UDP_PORT);
        assert_eq!(tunnel.pcscf_ipv4.as_deref(), Some("10.11.12.13"));
        assert_eq!(tunnel.esp_spi, 0x0506_0708);
        assert_eq!(tunnel.next_esp_seq, 1);
    }
}
