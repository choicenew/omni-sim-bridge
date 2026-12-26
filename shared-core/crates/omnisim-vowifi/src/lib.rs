//! VoWiFi (`ePDG` / `IKEv2` / `EAP-AKA`) protocol foundations and VoHive
//! multi-modem gateway descriptor for OmniSIM Bridge.
//!
//! Zero external dependencies. Implements:
//! - 3GPP TS 23.003 ePDG FQDN derivation from MCC/MNC
//! - RFC 7296 28-byte fixed IKEv2 header encode/decode
//! - IKEv2 + EAP-AKA tunnel state machine
//! - VoHive / VoCat / DJI 4G / EC20 multi-module gateway node descriptor

pub use ipsec_parser;
pub mod tunnel;

pub const IKEV2_HEADER_LEN: usize = 28;
pub const IKEV2_VERSION: u8 = 0x20; // major=2, minor=0

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum IkeExchangeType {
    IkeSaInit = 34,
    IkeAuth = 35,
    CreateChildSa = 36,
    Informational = 37,
}

impl IkeExchangeType {
    pub fn from_u8(val: u8) -> Result<Self, VoWifiError> {
        match val {
            34 => Ok(Self::IkeSaInit),
            35 => Ok(Self::IkeAuth),
            36 => Ok(Self::CreateChildSa),
            37 => Ok(Self::Informational),
            _ => Err(VoWifiError::UnknownExchangeType(val)),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VoWifiError {
    InvalidPlmn,
    HeaderTooShort(usize),
    InvalidVersion(u8),
    UnknownExchangeType(u8),
    InvalidTransition { from: IkeV2State, to: IkeV2State },
    IpsecParseFailed(String),
}

/// Derives the standard 3GPP TS 23.003 ePDG FQDN from MCC and MNC.
pub fn epdg_fqdn(mcc: &str, mnc: &str) -> Result<String, VoWifiError> {
    if mcc.len() != 3 || !mcc.bytes().all(|b| b.is_ascii_digit()) {
        return Err(VoWifiError::InvalidPlmn);
    }
    if !(2..=3).contains(&mnc.len()) || !mnc.bytes().all(|b| b.is_ascii_digit()) {
        return Err(VoWifiError::InvalidPlmn);
    }
    let mnc3 = if mnc.len() == 2 {
        format!("0{mnc}")
    } else {
        mnc.to_string()
    };
    Ok(format!("epdg.epc.mnc{mnc3}.mcc{mcc}.pub.3gppnetwork.org"))
}

/// RFC 7296 fixed 28-byte IKEv2 message header.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IkeV2Header {
    pub initiator_spi: u64,
    pub responder_spi: u64,
    pub next_payload: u8,
    pub version: u8,
    pub exchange_type: IkeExchangeType,
    pub flags: u8,
    pub message_id: u32,
    pub length: u32,
}

impl IkeV2Header {
    pub fn encode(&self) -> [u8; IKEV2_HEADER_LEN] {
        let mut out = [0u8; IKEV2_HEADER_LEN];
        out[0..8].copy_from_slice(&self.initiator_spi.to_be_bytes());
        out[8..16].copy_from_slice(&self.responder_spi.to_be_bytes());
        out[16] = self.next_payload;
        out[17] = self.version;
        out[18] = self.exchange_type as u8;
        out[19] = self.flags;
        out[20..24].copy_from_slice(&self.message_id.to_be_bytes());
        out[24..28].copy_from_slice(&self.length.to_be_bytes());
        out
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, VoWifiError> {
        if bytes.len() < IKEV2_HEADER_LEN {
            return Err(VoWifiError::HeaderTooShort(bytes.len()));
        }
        let version = bytes[17];
        if version != IKEV2_VERSION {
            return Err(VoWifiError::InvalidVersion(version));
        }
        Ok(Self {
            initiator_spi: u64::from_be_bytes(bytes[0..8].try_into().unwrap()),
            responder_spi: u64::from_be_bytes(bytes[8..16].try_into().unwrap()),
            next_payload: bytes[16],
            version,
            exchange_type: IkeExchangeType::from_u8(bytes[18])?,
            flags: bytes[19],
            message_id: u32::from_be_bytes(bytes[20..24].try_into().unwrap()),
            length: u32::from_be_bytes(bytes[24..28].try_into().unwrap()),
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IkeV2State {
    Idle,
    SaInitSent,
    AuthChallenge,
    EapAkaSubmitted,
    Established,
    Closed,
}

/// Validates and tracks legal IKEv2/EAP-AKA state transitions.
#[derive(Debug, Clone)]
pub struct IkeV2Session {
    pub state: IkeV2State,
    pub epdg: String,
    pub initiator_spi: u64,
    pub responder_spi: u64,
}

impl IkeV2Session {
    pub fn new(epdg: impl Into<String>, initiator_spi: u64) -> Self {
        Self {
            state: IkeV2State::Idle,
            epdg: epdg.into(),
            initiator_spi,
            responder_spi: 0,
        }
    }

    pub fn transition(&mut self, next: IkeV2State) -> Result<(), VoWifiError> {
        let valid = matches!(
            (self.state, next),
            (IkeV2State::Idle, IkeV2State::SaInitSent)
                | (IkeV2State::SaInitSent, IkeV2State::AuthChallenge)
                | (IkeV2State::AuthChallenge, IkeV2State::EapAkaSubmitted)
                | (IkeV2State::EapAkaSubmitted, IkeV2State::Established)
                | (_, IkeV2State::Closed)
        );
        if !valid {
            return Err(VoWifiError::InvalidTransition {
                from: self.state,
                to: next,
            });
        }
        self.state = next;
        Ok(())
    }
}

/// Descriptor for an external VoHive / VoCat / DJI 4G / EC20 multi-modem node.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VoHiveNode {
    pub node_id: String,
    pub api_base_url: String,
    pub modem_model: String,
    pub imei: Option<String>,
    pub vowifi_ready: bool,
    pub esim_ready: bool,
}

/// Parses an RFC 7296 IKEv2 message using the real `ipsec-parser` crate.
///
/// Calls `ipsec_parser::parse_ikev2_header` followed by
/// `ipsec_parser::parse_ikev2_payload_list` over the declared message body.
pub fn parse_ikev2_with_ipsec_parser(
    bytes: &[u8],
) -> Result<(ipsec_parser::IkeV2Header, Vec<ipsec_parser::IkeV2Payload<'_>>), VoWifiError> {
    let (rest, header) = ipsec_parser::parse_ikev2_header(bytes)
        .map_err(|e| VoWifiError::IpsecParseFailed(format!("header parse error: {e}")))?;

    let declared_len = header.length as usize;
    if declared_len < IKEV2_HEADER_LEN {
        return Err(VoWifiError::IpsecParseFailed(format!(
            "declared IKEv2 length {declared_len} < {IKEV2_HEADER_LEN}"
        )));
    }
    let body_len = declared_len - IKEV2_HEADER_LEN;
    if rest.len() < body_len {
        return Err(VoWifiError::IpsecParseFailed(format!(
            "truncated IKEv2 body: expected {body_len} bytes, got {}",
            rest.len()
        )));
    }

    let payload_bytes = &rest[..body_len];
    let (_, payloads_res) =
        ipsec_parser::parse_ikev2_payload_list(payload_bytes, header.next_payload)
            .map_err(|e| VoWifiError::IpsecParseFailed(format!("payload parse error: {e}")))?;
    let payloads = payloads_res
        .map_err(|e| VoWifiError::IpsecParseFailed(format!("payload list error: {e:?}")))?;

    // Drop the leading Dummy sentinel inserted by ipsec-parser's fold.
    let parsed_payloads = payloads
        .into_iter()
        .filter(|p| !matches!(p.content, ipsec_parser::IkeV2PayloadContent::Dummy))
        .collect();

    Ok((header, parsed_payloads))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn derives_3gpp_epdg_fqdn() {
        assert_eq!(
            epdg_fqdn("460", "00").unwrap(),
            "epdg.epc.mnc000.mcc460.pub.3gppnetwork.org"
        );
        assert_eq!(
            epdg_fqdn("310", "260").unwrap(),
            "epdg.epc.mnc260.mcc310.pub.3gppnetwork.org"
        );
        assert!(epdg_fqdn("46", "00").is_err());
        assert!(epdg_fqdn("460", "a").is_err());
    }

    #[test]
    fn ikev2_header_round_trip() {
        let hdr = IkeV2Header {
            initiator_spi: 0x0102_0304_0506_0708,
            responder_spi: 0x1112_1314_1516_1718,
            next_payload: 33, // SA
            version: IKEV2_VERSION,
            exchange_type: IkeExchangeType::IkeSaInit,
            flags: 0x08, // Initiator
            message_id: 0,
            length: 28,
        };
        let encoded = hdr.encode();
        let decoded = IkeV2Header::decode(&encoded).unwrap();
        assert_eq!(decoded, hdr);
        assert!(IkeV2Header::decode(&[0u8; 10]).is_err());
    }

    #[test]
    fn ikev2_state_machine_enforces_order() {
        let mut s = IkeV2Session::new("epdg.epc.mnc000.mcc460.pub.3gppnetwork.org", 42);
        assert!(s.transition(IkeV2State::Established).is_err());
        s.transition(IkeV2State::SaInitSent).unwrap();
        s.transition(IkeV2State::AuthChallenge).unwrap();
        s.transition(IkeV2State::EapAkaSubmitted).unwrap();
        s.transition(IkeV2State::Established).unwrap();
        s.transition(IkeV2State::Closed).unwrap();
    }

    #[test]
    fn vohive_node_holds_modem_capabilities() {
        let node = VoHiveNode {
            node_id: "ec20-home-1".to_string(),
            api_base_url: "http://192.168.1.50:8080".to_string(),
            modem_model: "Quectel EC20 / DJI 4G".to_string(),
            imei: None,
            vowifi_ready: true,
            esim_ready: true,
        };
        assert!(node.vowifi_ready && node.esim_ready);
    }

    #[test]
    fn parses_real_rfc7296_header_and_nonce_payload_with_ipsec_parser() {
        // RFC 7296 IKE_SA_INIT header (28 bytes) + Nonce payload (4-byte hdr + 16-byte nonce = 20 bytes)
        let nonce_data = [0xAA_u8; 16];
        let total_len = (IKEV2_HEADER_LEN + 4 + nonce_data.len()) as u32;
        let hdr = IkeV2Header {
            initiator_spi: 0xDEAD_BEEF_0102_0304,
            responder_spi: 0x0000_0000_0000_0000,
            next_payload: 40, // Nonce (RFC 7296 section 3.2)
            version: IKEV2_VERSION,
            exchange_type: IkeExchangeType::IkeSaInit,
            flags: 0x08, // Initiator
            message_id: 0,
            length: total_len,
        };

        let mut pkt = Vec::with_capacity(total_len as usize);
        pkt.extend_from_slice(&hdr.encode());
        // Generic payload header: next_payload=0 (None), critical+reserved=0, length=20
        pkt.push(0);
        pkt.push(0);
        pkt.extend_from_slice(&((4 + nonce_data.len()) as u16).to_be_bytes());
        pkt.extend_from_slice(&nonce_data);

        let (parsed_hdr, payloads) = parse_ikev2_with_ipsec_parser(&pkt).unwrap();
        assert_eq!(parsed_hdr.init_spi, 0xDEAD_BEEF_0102_0304);
        assert_eq!(parsed_hdr.resp_spi, 0);
        assert_eq!(parsed_hdr.exch_type, ipsec_parser::IkeExchangeType::IKE_SA_INIT);
        assert_eq!(parsed_hdr.maj_ver, 2);
        assert_eq!(parsed_hdr.min_ver, 0);
        assert_eq!(parsed_hdr.length, total_len);
        assert_eq!(payloads.len(), 1);
        match &payloads[0].content {
            ipsec_parser::IkeV2PayloadContent::Nonce(n) => assert_eq!(n.nonce_data, &nonce_data[..]),
            other => panic!("expected Nonce payload, got {other:?}"),
        }
    }

    #[test]
    fn ipsec_parser_rejects_truncated_ikev2_packet() {
        let hdr = IkeV2Header {
            initiator_spi: 1,
            responder_spi: 2,
            next_payload: 40,
            version: IKEV2_VERSION,
            exchange_type: IkeExchangeType::IkeSaInit,
            flags: 0x08,
            message_id: 0,
            length: 48, // claims 20 bytes of payload, none provided
        };
        assert!(parse_ikev2_with_ipsec_parser(&hdr.encode()).is_err());
        assert!(parse_ikev2_with_ipsec_parser(&[0u8; 8]).is_err());
    }
}
