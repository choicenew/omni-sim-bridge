//! Encrypted Wi-Fi credential sync and remote hotspot password management.
//!
//! Zero external dependencies. Payloads produced here MUST be sent over an
//! E2EE session (BLE P-256 + AES-256-GCM or authenticated VoWLAN/TLS).

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WifiSecurity {
    Open,
    Wpa2Psk,
    Wpa3Sae,
    Wpa2Wpa3,
}

impl WifiSecurity {
    pub fn as_wire(&self) -> &'static str {
        match self {
            WifiSecurity::Open => "open",
            WifiSecurity::Wpa2Psk => "wpa2",
            WifiSecurity::Wpa3Sae => "wpa3",
            WifiSecurity::Wpa2Wpa3 => "wpa2_wpa3",
        }
    }

    pub fn from_wire(value: &str) -> Result<Self, WifiSyncError> {
        match value {
            "open" => Ok(WifiSecurity::Open),
            "wpa2" => Ok(WifiSecurity::Wpa2Psk),
            "wpa3" => Ok(WifiSecurity::Wpa3Sae),
            "wpa2_wpa3" => Ok(WifiSecurity::Wpa2Wpa3),
            _ => Err(WifiSyncError::InvalidSecurity(value.to_string())),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HotspotBand {
    Band2_4GHz,
    Band5GHz,
    Dual,
}

impl HotspotBand {
    pub fn as_wire(&self) -> &'static str {
        match self {
            HotspotBand::Band2_4GHz => "2.4ghz",
            HotspotBand::Band5GHz => "5ghz",
            HotspotBand::Dual => "dual",
        }
    }
}

/// Upstream connection re-shared by the device hotspot (supports secondary Wi-Fi repeater mode).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HotspotUpstream {
    Cellular,
    WifiBridge,
    Auto,
}

impl HotspotUpstream {
    pub fn as_wire(&self) -> &'static str {
        match self {
            HotspotUpstream::Cellular => "cellular",
            HotspotUpstream::WifiBridge => "wifi_bridge",
            HotspotUpstream::Auto => "auto",
        }
    }

    pub fn from_wire(value: &str) -> Result<Self, WifiSyncError> {
        match value {
            "cellular" => Ok(HotspotUpstream::Cellular),
            "wifi_bridge" => Ok(HotspotUpstream::WifiBridge),
            "auto" => Ok(HotspotUpstream::Auto),
            _ => Err(WifiSyncError::InvalidUpstream(value.to_string())),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WifiSyncError {
    EmptySsid,
    SsidTooLong(usize),
    InvalidPasswordLength(usize),
    PasswordNotAsciiPrintable,
    InvalidSecurity(String),
    InvalidUpstream(String),
}

impl core::fmt::Display for WifiSyncError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            WifiSyncError::EmptySsid => write!(f, "SSID must not be empty"),
            WifiSyncError::SsidTooLong(n) => write!(f, "SSID length {n} exceeds 32 bytes"),
            WifiSyncError::InvalidPasswordLength(n) => {
                write!(f, "Wi-Fi/hotspot password length {n} must be 8..=63 bytes")
            }
            WifiSyncError::PasswordNotAsciiPrintable => {
                write!(f, "password must contain printable ASCII characters (0x20..=0x7e)")
            }
            WifiSyncError::InvalidSecurity(s) => write!(f, "unknown Wi-Fi security mode: {s}"),
            WifiSyncError::InvalidUpstream(s) => write!(f, "unknown hotspot upstream mode: {s}"),
        }
    }
}

impl std::error::Error for WifiSyncError {}

pub fn validate_ssid(ssid: &str) -> Result<(), WifiSyncError> {
    if ssid.is_empty() {
        return Err(WifiSyncError::EmptySsid);
    }
    if ssid.len() > 32 {
        return Err(WifiSyncError::SsidTooLong(ssid.len()));
    }
    Ok(())
}

pub fn validate_wifi_password(password: &str, security: &WifiSecurity) -> Result<(), WifiSyncError> {
    if *security == WifiSecurity::Open {
        return Ok(());
    }
    let len = password.len();
    if !(8..=63).contains(&len) {
        return Err(WifiSyncError::InvalidPasswordLength(len));
    }
    if !password.bytes().all(|b| (0x20..=0x7e).contains(&b)) {
        return Err(WifiSyncError::PasswordNotAsciiPrintable);
    }
    Ok(())
}

/// Primary device Wi-Fi credential synced to secondary/hotspot devices over E2EE.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WifiCredential {
    pub ssid: String,
    pub password: String,
    pub security: WifiSecurity,
    pub updated_at_ms: u64,
}

impl WifiCredential {
    pub fn new(
        ssid: impl Into<String>,
        password: impl Into<String>,
        security: WifiSecurity,
        updated_at_ms: u64,
    ) -> Result<Self, WifiSyncError> {
        let ssid = ssid.into();
        let password = password.into();
        validate_ssid(&ssid)?;
        validate_wifi_password(&password, &security)?;
        Ok(Self {
            ssid,
            password,
            security,
            updated_at_ms,
        })
    }
}

/// Remote hotspot configuration pushed to the SIM/hotspot device.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HotspotConfig {
    pub ssid: String,
    pub password: String,
    pub security: WifiSecurity,
    pub band: HotspotBand,
    pub enabled: bool,
    pub upstream: HotspotUpstream,
}

impl HotspotConfig {
    pub fn new(
        ssid: impl Into<String>,
        password: impl Into<String>,
        security: WifiSecurity,
        band: HotspotBand,
        enabled: bool,
    ) -> Result<Self, WifiSyncError> {
        let ssid = ssid.into();
        let password = password.into();
        validate_ssid(&ssid)?;
        validate_wifi_password(&password, &security)?;
        Ok(Self {
            ssid,
            password,
            security,
            band,
            enabled,
            upstream: HotspotUpstream::Auto,
        })
    }

    pub fn update_password(&mut self, new_password: impl Into<String>) -> Result<(), WifiSyncError> {
        let new_password = new_password.into();
        validate_wifi_password(&new_password, &self.security)?;
        self.password = new_password;
        Ok(())
    }

    pub fn set_upstream(&mut self, upstream: HotspotUpstream) {
        self.upstream = upstream;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wifi_credential_validates_ssid_and_wpa_password() {
        let cred = WifiCredential::new("HomeWiFi", "supersecret123", WifiSecurity::Wpa2Psk, 1000).unwrap();
        assert_eq!(cred.ssid, "HomeWiFi");
        assert_eq!(cred.security.as_wire(), "wpa2");

        assert_eq!(
            WifiCredential::new("", "supersecret123", WifiSecurity::Wpa2Psk, 1000).unwrap_err(),
            WifiSyncError::EmptySsid
        );
        assert_eq!(
            WifiCredential::new("HomeWiFi", "short", WifiSecurity::Wpa2Psk, 1000).unwrap_err(),
            WifiSyncError::InvalidPasswordLength(5)
        );
        assert!(WifiCredential::new("Guest", "", WifiSecurity::Open, 1000).is_ok());
    }

    #[test]
    fn hotspot_config_updates_password_safely() {
        let mut hs = HotspotConfig::new(
            "OmniSIM-Hotspot",
            "initialPass1",
            WifiSecurity::Wpa2Wpa3,
            HotspotBand::Dual,
            true,
        )
        .unwrap();
        assert_eq!(hs.band.as_wire(), "dual");
        assert_eq!(hs.upstream, HotspotUpstream::Auto);

        assert!(hs.update_password("123").is_err());
        assert_eq!(hs.password, "initialPass1");

        hs.update_password("newStrongPass99").unwrap();
        assert_eq!(hs.password, "newStrongPass99");
    }

    #[test]
    fn hotspot_upstream_supports_wifi_bridge_repeater_mode() {
        let mut hs = HotspotConfig::new(
            "OmniSIM-Repeater",
            "repeaterPass1",
            WifiSecurity::Wpa2Psk,
            HotspotBand::Band5GHz,
            true,
        )
        .unwrap();
        hs.set_upstream(HotspotUpstream::WifiBridge);
        assert_eq!(hs.upstream.as_wire(), "wifi_bridge");
        assert_eq!(
            HotspotUpstream::from_wire("wifi_bridge").unwrap(),
            HotspotUpstream::WifiBridge
        );
        assert_eq!(
            HotspotUpstream::from_wire("cellular").unwrap(),
            HotspotUpstream::Cellular
        );
        assert_eq!(
            HotspotUpstream::from_wire("auto").unwrap(),
            HotspotUpstream::Auto
        );
        assert!(HotspotUpstream::from_wire("satellite").is_err());
    }
}
