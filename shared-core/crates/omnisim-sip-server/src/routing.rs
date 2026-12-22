//! App-level network routing policy for call transport selection.

use omnisim_core::protocol::TransportKind;

/// User-selected network routing preference for OmniSIM calls.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NetworkMode {
    Auto,
    WifiOnly,
    CellularOnly,
    HotspotLan,
}

impl NetworkMode {
    pub fn as_str(&self) -> &'static str {
        match self {
            NetworkMode::Auto => "auto",
            NetworkMode::WifiOnly => "wifi_only",
            NetworkMode::CellularOnly => "cellular_only",
            NetworkMode::HotspotLan => "hotspot_lan",
        }
    }
}

/// Snapshot of device connectivity and optional SIP toggle used to pick a transport.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NetworkState {
    pub wifi_connected: bool,
    pub hotspot_active: bool,
    pub cellular_available: bool,
    pub sip_enabled: bool,
    pub preferred_mode: NetworkMode,
}

/// Selects the optimal call transport given the current network state and user preference.
///
/// Rules:
/// - `WifiOnly`: requires `wifi_connected`; prefers `Sip` when `sip_enabled`, else `VoWlan`.
/// - `HotspotLan`: requires `hotspot_active`; prefers `Sip` when `sip_enabled`, else `VoWlan`.
/// - `CellularOnly`: requires `cellular_available`; returns `Relay` (falls back to `None` if unavailable).
/// - `Auto`: prefers `VoWlan`/`Sip` on Wi-Fi or Hotspot LAN, then `Relay` on cellular, then `None`.
pub fn select_call_transport(state: &NetworkState) -> Option<TransportKind> {
    let lan_transport = if state.sip_enabled {
        TransportKind::Sip
    } else {
        TransportKind::VoWlan
    };

    match state.preferred_mode {
        NetworkMode::WifiOnly => {
            if state.wifi_connected {
                Some(lan_transport)
            } else {
                None
            }
        }
        NetworkMode::HotspotLan => {
            if state.hotspot_active {
                Some(lan_transport)
            } else {
                None
            }
        }
        NetworkMode::CellularOnly => {
            if state.cellular_available {
                Some(TransportKind::Relay)
            } else {
                None
            }
        }
        NetworkMode::Auto => {
            if state.wifi_connected || state.hotspot_active {
                Some(lan_transport)
            } else if state.cellular_available {
                Some(TransportKind::Relay)
            } else {
                Some(TransportKind::Ble)
            }
        }
    }
}
