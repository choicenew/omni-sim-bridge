//! Manual endpoint configuration for VoWLAN direct mode (LAN, Hotspot, Tailscale).

pub const PAIRING_CODE_LEN: usize = 6;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EndpointMode {
    Lan,
    Hotspot,
    Tailscale,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConfigError {
    EmptyHost,
    InvalidHost(String),
    InvalidPort,
    InvalidPairingCode(String),
}

impl std::fmt::Display for ConfigError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ConfigError::EmptyHost => write!(f, "host must not be empty"),
            ConfigError::InvalidHost(h) => write!(f, "invalid host: {h}"),
            ConfigError::InvalidPort => write!(f, "port must be between 1 and 65535"),
            ConfigError::InvalidPairingCode(c) => {
                write!(f, "pairing code must be exactly 6 ASCII digits, got: {c:?}")
            }
        }
    }
}

impl std::error::Error for ConfigError {}

/// Validates that a pairing code is exactly 6 ASCII digits (e.g., `"042918"`).
pub fn validate_pairing_code(code: &str) -> Result<(), ConfigError> {
    if code.len() != PAIRING_CODE_LEN || !code.bytes().all(|b| b.is_ascii_digit()) {
        return Err(ConfigError::InvalidPairingCode(code.to_string()));
    }
    Ok(())
}

/// Manual endpoint configuration for connecting to a bridge peer over LAN, Hotspot, or Tailscale.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VoWlanEndpointConfig {
    pub host: String,
    pub port: u16,
    pub tls_enabled: bool,
    pub pairing_code: String,
    pub mode: EndpointMode,
}

impl VoWlanEndpointConfig {
    pub fn new(
        host: impl Into<String>,
        port: u16,
        tls_enabled: bool,
        pairing_code: impl Into<String>,
        mode: EndpointMode,
    ) -> Result<Self, ConfigError> {
        let cfg = Self {
            host: host.into().trim().to_string(),
            port,
            tls_enabled,
            pairing_code: pairing_code.into().trim().to_string(),
            mode,
        };
        cfg.validate()?;
        Ok(cfg)
    }

    /// Validates host, port, and 6-digit pairing code.
    pub fn validate(&self) -> Result<(), ConfigError> {
        if self.host.is_empty() {
            return Err(ConfigError::EmptyHost);
        }
        if self.host.chars().any(|c| c.is_whitespace() || c.is_control()) {
            return Err(ConfigError::InvalidHost(self.host.clone()));
        }
        if self.port == 0 {
            return Err(ConfigError::InvalidPort);
        }
        validate_pairing_code(&self.pairing_code)?;
        Ok(())
    }

    /// Formats `host:port`, bracketing IPv6 literals.
    pub fn socket_addr_string(&self) -> String {
        if self.host.contains(':') && !self.host.starts_with('[') {
            format!("[{}]:{}", self.host, self.port)
        } else {
            format!("{}:{}", self.host, self.port)
        }
    }
}
