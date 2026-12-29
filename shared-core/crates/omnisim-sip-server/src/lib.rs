//! Optional local SIP registrar, parallel ringing forking, and app-level
//! network routing policy for OmniSIM Bridge.

pub mod registrar;
pub mod routing;
pub mod rtp_dtmf;
pub mod udp;

pub use registrar::{CancelTarget, LocalSipRegistrar, RingingLeg, SipError, SipRegistration};
pub use routing::{select_call_transport, NetworkMode, NetworkState};
pub use rtp_dtmf::{DtmfEvent, RtpJitterBuffer};
pub use udp::UdpSipServer;

#[cfg(test)]
mod tests {
    use super::*;
    use omnisim_core::protocol::TransportKind;
    use std::collections::HashSet;

    #[test]
    fn disabled_registrar_returns_disabled_error() {
        let mut reg = LocalSipRegistrar::new(false);
        assert!(!reg.is_enabled());
        assert_eq!(
            reg.register(
                "sip:sim0@home.local",
                0,
                "phone-1",
                "sip:phone-1@192.168.1.10:5060",
                300,
                1_000,
            ),
            Err(SipError::Disabled)
        );
        assert_eq!(
            reg.fork_incoming_invite("sip:sim0@home.local", "call-1", "sip:alice@pstn"),
            Err(SipError::Disabled)
        );
        assert_eq!(
            reg.winner_answered("call-1", "phone-1"),
            Err(SipError::Disabled)
        );
    }

    #[test]
    fn multi_device_registration_and_expiry_pruning() {
        let mut reg = LocalSipRegistrar::new(true);
        reg.register(
            "sip:sim0@home.local",
            0,
            "iphone-living",
            "sip:iphone@192.168.1.11:5060",
            60,
            10_000,
        )
        .unwrap();
        reg.register(
            "sip:sim0@home.local",
            0,
            "ipad-desk",
            "sip:ipad@192.168.1.12:5060",
            300,
            10_000,
        )
        .unwrap();
        assert_eq!(reg.registrations_for("sip:sim0@home.local").len(), 2);

        // At t = 70_000ms, the 60s registration has expired; the 300s one remains.
        assert_eq!(reg.prune_expired(70_000), 1);
        let remaining = reg.registrations_for("sip:sim0@home.local");
        assert_eq!(remaining.len(), 1);
        assert_eq!(remaining[0].device_id, "ipad-desk");

        // expires_secs == 0 deregisters the device.
        reg.register(
            "sip:sim0@home.local",
            0,
            "ipad-desk",
            "sip:ipad@192.168.1.12:5060",
            0,
            75_000,
        )
        .unwrap();
        assert!(reg.registrations_for("sip:sim0@home.local").is_empty());
    }

    #[test]
    fn parallel_ringing_and_cancel_on_first_answer() {
        let mut reg = LocalSipRegistrar::new(true);
        for (id, ip) in [
            ("phone-a", "192.168.1.10"),
            ("tablet-b", "192.168.1.11"),
            ("laptop-c", "192.168.1.12"),
        ] {
            reg.register(
                "sip:sim1@home.local",
                1,
                id,
                format!("sip:{id}@{ip}:5060"),
                300,
                1_000,
            )
            .unwrap();
        }

        let legs = reg
            .fork_incoming_invite("sip:sim1@home.local", "call-42", "sip:+15550199@pstn")
            .unwrap();
        assert_eq!(legs.len(), 3);

        // Every forked leg must have a unique RFC 3261 Via branch starting with z9hG4bK-.
        let branches: HashSet<&str> = legs.iter().map(|l| l.via_branch.as_str()).collect();
        assert_eq!(branches.len(), 3);
        assert!(branches.iter().all(|b| b.starts_with("z9hG4bK-")));

        let cancels = reg.winner_answered("call-42", "tablet-b").unwrap();
        assert_eq!(cancels.len(), 2);
        let cancel_ids: HashSet<&str> = cancels.iter().map(|c| c.device_id.as_str()).collect();
        assert!(cancel_ids.contains("phone-a"));
        assert!(cancel_ids.contains("laptop-c"));
        assert!(!cancel_ids.contains("tablet-b"));

        // Second answer on already-answered call fails cleanly.
        assert_eq!(
            reg.winner_answered("call-42", "phone-a"),
            Err(SipError::UnknownCall("call-42".to_string()))
        );
    }

    #[test]
    fn network_mode_routing_decisions() {
        // Auto with Wi-Fi + SIP enabled -> Sip
        assert_eq!(
            select_call_transport(&NetworkState {
                wifi_connected: true,
                hotspot_active: false,
                cellular_available: true,
                sip_enabled: true,
                preferred_mode: NetworkMode::Auto,
            }),
            Some(TransportKind::Sip)
        );
        // Auto with Wi-Fi + SIP disabled -> VoWlan
        assert_eq!(
            select_call_transport(&NetworkState {
                wifi_connected: true,
                hotspot_active: false,
                cellular_available: true,
                sip_enabled: false,
                preferred_mode: NetworkMode::Auto,
            }),
            Some(TransportKind::VoWlan)
        );
        // Auto with cellular only -> Relay
        assert_eq!(
            select_call_transport(&NetworkState {
                wifi_connected: false,
                hotspot_active: false,
                cellular_available: true,
                sip_enabled: true,
                preferred_mode: NetworkMode::Auto,
            }),
            Some(TransportKind::Relay)
        );
        // Auto with nothing -> Ble fallback
        assert_eq!(
            select_call_transport(&NetworkState {
                wifi_connected: false,
                hotspot_active: false,
                cellular_available: false,
                sip_enabled: false,
                preferred_mode: NetworkMode::Auto,
            }),
            Some(TransportKind::Ble)
        );
        // WifiOnly without Wi-Fi -> None
        assert_eq!(
            select_call_transport(&NetworkState {
                wifi_connected: false,
                hotspot_active: true,
                cellular_available: true,
                sip_enabled: true,
                preferred_mode: NetworkMode::WifiOnly,
            }),
            None
        );
        // HotspotLan with hotspot active and SIP disabled -> VoWlan
        assert_eq!(
            select_call_transport(&NetworkState {
                wifi_connected: false,
                hotspot_active: true,
                cellular_available: false,
                sip_enabled: false,
                preferred_mode: NetworkMode::HotspotLan,
            }),
            Some(TransportKind::VoWlan)
        );
        // CellularOnly with cellular available -> Relay
        assert_eq!(
            select_call_transport(&NetworkState {
                wifi_connected: true,
                hotspot_active: true,
                cellular_available: true,
                sip_enabled: true,
                preferred_mode: NetworkMode::CellularOnly,
            }),
            Some(TransportKind::Relay)
        );
    }
}
