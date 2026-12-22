//! VoWiFi and SIP trunk configuration state models.

use crate::error::ModemError;

/// VoWiFi (ePDG / IKEv2) state configuration model.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VoWifiConfig {
    pub enabled: bool,
    pub epdg_fqdn: String,
    pub imsi: String,
    pub mcc: String,
    pub mnc: String,
    pub prefer_wifi: bool,
    pub ike_version: u8,
}

impl VoWifiConfig {
    pub fn validate(&self) -> Result<(), ModemError> {
        if self.enabled && self.epdg_fqdn.trim().is_empty() {
            return Err(ModemError::InvalidInput(
                "epdg_fqdn is required when VoWiFi is enabled".to_string(),
            ));
        }
        if self.ike_version != 2 {
            return Err(ModemError::InvalidInput(format!(
                "unsupported IKE version for VoWiFi: {} (expected 2)",
                self.ike_version
            )));
        }
        if self.mcc.len() != 3 || !self.mcc.bytes().all(|b| b.is_ascii_digit()) {
            return Err(ModemError::InvalidInput(format!(
                "mcc must be 3 ASCII digits, got {:?}",
                self.mcc
            )));
        }
        if !(2..=3).contains(&self.mnc.len()) || !self.mnc.bytes().all(|b| b.is_ascii_digit()) {
            return Err(ModemError::InvalidInput(format!(
                "mnc must be 2 or 3 ASCII digits, got {:?}",
                self.mnc
            )));
        }
        Ok(())
    }
}

/// Transport protocol for SIP trunk registration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SipTransport {
    Udp,
    Tcp,
    Tls,
}

impl SipTransport {
    pub fn as_str(&self) -> &'static str {
        match self {
            SipTransport::Udp => "udp",
            SipTransport::Tcp => "tcp",
            SipTransport::Tls => "tls",
        }
    }
}

/// SIP trunk configuration state model (compatible with GSM2SIP / Madoka gateway bridges).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SipTrunkConfig {
    pub enabled: bool,
    pub host: String,
    pub port: u16,
    pub username: String,
    pub password: String,
    pub realm: Option<String>,
    pub transport: SipTransport,
    pub register_expires_s: u32,
}

impl SipTrunkConfig {
    pub fn validate(&self) -> Result<(), ModemError> {
        if self.host.trim().is_empty() {
            return Err(ModemError::InvalidInput(
                "SIP trunk host must not be empty".to_string(),
            ));
        }
        if self.port == 0 {
            return Err(ModemError::InvalidInput(
                "SIP trunk port must be between 1 and 65535".to_string(),
            ));
        }
        if self.username.trim().is_empty() {
            return Err(ModemError::InvalidInput(
                "SIP trunk username must not be empty".to_string(),
            ));
        }
        if self.register_expires_s == 0 {
            return Err(ModemError::InvalidInput(
                "register_expires_s must be greater than 0".to_string(),
            ));
        }
        Ok(())
    }
}
