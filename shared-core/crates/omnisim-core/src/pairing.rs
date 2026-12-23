//! OmniSIM Bridge Source-Available Noncommercial License.
//! Copyright (c) 2026 choicenew. All rights reserved.
//!
//! Zero-dependency pairing URI codec (`omnisim://pair?...`), device roles,
//! expiry checks, and role-based permission rules for OmniSIM Bridge.

use std::collections::HashMap;
use std::fmt;

/// Logical role of a device inside an OmniSIM Bridge pairing group.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DeviceRole {
    SimHolder,
    Primary,
    Client,
}

impl DeviceRole {
    pub fn as_wire(&self) -> &'static str {
        match self {
            DeviceRole::SimHolder => "sim_holder",
            DeviceRole::Primary => "primary",
            DeviceRole::Client => "client",
        }
    }

    pub fn from_wire(value: &str) -> Result<Self, PairingError> {
        match value.trim() {
            "sim_holder" => Ok(DeviceRole::SimHolder),
            "primary" => Ok(DeviceRole::Primary),
            "client" => Ok(DeviceRole::Client),
            other => Err(PairingError::InvalidRole(other.to_string())),
        }
    }
}

/// Errors produced when parsing or validating a pairing URI / bundle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PairingError {
    InvalidScheme,
    MissingField(String),
    InvalidPort,
    InvalidCode,
    InvalidRole(String),
}

impl fmt::Display for PairingError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PairingError::InvalidScheme => write!(f, "pairing URI must start with omnisim://pair?"),
            PairingError::MissingField(field) => write!(f, "missing required pairing field: {field}"),
            PairingError::InvalidPort => write!(f, "pairing port must be between 1 and 65535"),
            PairingError::InvalidCode => write!(f, "pairing code must be exactly 6 ASCII digits"),
            PairingError::InvalidRole(role) => write!(f, "invalid device role: {role}"),
        }
    }
}

impl std::error::Error for PairingError {}

/// Pairing bundle exchanged via QR code or copy-paste link (`omnisim://pair?...`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PairingBundle {
    pub host: String,
    pub port: u16,
    pub code: String,
    pub role: DeviceRole,
    pub device_id: String,
    pub pubkey_b64: String,
    pub token: String,
    pub expires_at_ms: u64,
    pub sip_listen: Option<String>,
}

const PAIRING_PREFIX: &str = "omnisim://pair?";

fn is_valid_code(code: &str) -> bool {
    code.len() == 6 && code.bytes().all(|b| b.is_ascii_digit())
}

fn percent_encode(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for &b in input.as_bytes() {
        let is_unreserved = b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_' | b'~');
        if is_unreserved {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(10 + b - b'a'),
        b'A'..=b'F' => Some(10 + b - b'A'),
        _ => None,
    }
}

fn percent_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let (Some(hi), Some(lo)) = (hex_val(bytes[i + 1]), hex_val(bytes[i + 2])) {
                out.push((hi << 4) | lo);
                i += 3;
                continue;
            }
        } else if bytes[i] == b'+' {
            out.push(b' ');
            i += 1;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

impl PairingBundle {
    /// Returns true when the pairing bundle has expired at `now_ms`.
    pub fn is_expired(&self, now_ms: u64) -> bool {
        now_ms >= self.expires_at_ms
    }

    /// Serializes this bundle into an `omnisim://pair?...` URI with percent-encoding.
    pub fn to_uri(&self) -> String {
        let mut parts = vec![
            format!("host={}", percent_encode(&self.host)),
            format!("port={}", self.port),
            format!("code={}", percent_encode(&self.code)),
            format!("role={}", self.role.as_wire()),
            format!("device_id={}", percent_encode(&self.device_id)),
            format!("pubkey_b64={}", percent_encode(&self.pubkey_b64)),
            format!("token={}", percent_encode(&self.token)),
            format!("expires_at_ms={}", self.expires_at_ms),
        ];
        if let Some(ref sip) = self.sip_listen {
            if !sip.trim().is_empty() {
                parts.push(format!("sip_listen={}", percent_encode(sip)));
            }
        }
        format!("{PAIRING_PREFIX}{}", parts.join("&"))
    }

    /// Parses and validates an `omnisim://pair?...` URI into a [`PairingBundle`].
    pub fn from_uri(uri: &str) -> Result<Self, PairingError> {
        let trimmed = uri.trim();
        let query = trimmed
            .strip_prefix(PAIRING_PREFIX)
            .ok_or(PairingError::InvalidScheme)?;

        let mut map = HashMap::new();
        for pair in query.split('&') {
            if pair.is_empty() {
                continue;
            }
            if let Some((k, v)) = pair.split_once('=') {
                map.insert(percent_decode(k), percent_decode(v));
            }
        }

        let get_req = |key: &str| -> Result<String, PairingError> {
            map.get(key)
                .filter(|v| !v.is_empty())
                .cloned()
                .ok_or_else(|| PairingError::MissingField(key.to_string()))
        };

        let host = get_req("host")?;
        let port_str = get_req("port")?;
        let port: u16 = port_str.parse().map_err(|_| PairingError::InvalidPort)?;
        if port == 0 {
            return Err(PairingError::InvalidPort);
        }

        let code = get_req("code")?;
        if !is_valid_code(&code) {
            return Err(PairingError::InvalidCode);
        }

        let role = DeviceRole::from_wire(&get_req("role")?)?;
        let device_id = get_req("device_id")?;
        let pubkey_b64 = get_req("pubkey_b64")?;
        let token = get_req("token")?;
        let expires_str = get_req("expires_at_ms")?;
        let expires_at_ms: u64 = expires_str
            .parse()
            .map_err(|_| PairingError::MissingField("expires_at_ms".to_string()))?;

        let sip_listen = map.get("sip_listen").filter(|v| !v.is_empty()).cloned();

        Ok(Self {
            host,
            port,
            code,
            role,
            device_id,
            pubkey_b64,
            token,
            expires_at_ms,
            sip_listen,
        })
    }
}

/// Permission rule: only a `Primary` device may push Wi-Fi credentials to a `SimHolder`.
pub fn can_sync_wifi(sender: DeviceRole, target: DeviceRole) -> bool {
    sender == DeviceRole::Primary && target == DeviceRole::SimHolder
}

/// Permission rule: remote hotspot password updates are allowed only on a `SimHolder`
/// that advertises hotspot capability.
pub fn can_update_hotspot_password(target: DeviceRole, has_hotspot_cap: bool) -> bool {
    target == DeviceRole::SimHolder && has_hotspot_cap
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_bundle() -> PairingBundle {
        PairingBundle {
            host: "100.64.0.12".to_string(),
            port: 8443,
            code: "042918".to_string(),
            role: DeviceRole::SimHolder,
            device_id: "pixel-sim-1".to_string(),
            pubkey_b64: "BAb+/==abc+123/xyz=".to_string(),
            token: "tok_9f8e+7d/6c=".to_string(),
            expires_at_ms: 1_800_000_000_000,
            sip_listen: Some("0.0.0.0:5060".to_string()),
        }
    }

    #[test]
    fn pairing_uri_round_trips_special_chars() {
        let orig = sample_bundle();
        let uri = orig.to_uri();
        assert!(uri.starts_with("omnisim://pair?"));
        let decoded = PairingBundle::from_uri(&uri).unwrap();
        assert_eq!(decoded, orig);

        let mut without_sip = orig.clone();
        without_sip.sip_listen = None;
        assert_eq!(
            PairingBundle::from_uri(&without_sip.to_uri()).unwrap(),
            without_sip
        );
    }

    #[test]
    fn pairing_uri_rejects_invalid_scheme_port_code_and_role() {
        assert_eq!(
            PairingBundle::from_uri("https://example.com?host=a"),
            Err(PairingError::InvalidScheme)
        );

        let base = "omnisim://pair?host=10.0.0.1&port=0&code=123456&role=primary&device_id=d1&pubkey_b64=abc&token=t1&expires_at_ms=10";
        assert_eq!(PairingBundle::from_uri(base), Err(PairingError::InvalidPort));

        let bad_code = "omnisim://pair?host=10.0.0.1&port=8443&code=1234a6&role=primary&device_id=d1&pubkey_b64=abc&token=t1&expires_at_ms=10";
        assert_eq!(
            PairingBundle::from_uri(bad_code),
            Err(PairingError::InvalidCode)
        );

        let bad_role = "omnisim://pair?host=10.0.0.1&port=8443&code=123456&role=admin&device_id=d1&pubkey_b64=abc&token=t1&expires_at_ms=10";
        assert_eq!(
            PairingBundle::from_uri(bad_role),
            Err(PairingError::InvalidRole("admin".to_string()))
        );

        let missing = "omnisim://pair?host=10.0.0.1&port=8443&code=123456&role=client&device_id=d1&pubkey_b64=abc&expires_at_ms=10";
        assert_eq!(
            PairingBundle::from_uri(missing),
            Err(PairingError::MissingField("token".to_string()))
        );
    }

    #[test]
    fn expiry_and_role_permission_matrix() {
        let bundle = sample_bundle();
        assert!(!bundle.is_expired(bundle.expires_at_ms - 1));
        assert!(bundle.is_expired(bundle.expires_at_ms));
        assert!(bundle.is_expired(bundle.expires_at_ms + 500));

        // Only Primary -> SimHolder may sync Wi-Fi credentials.
        assert!(can_sync_wifi(DeviceRole::Primary, DeviceRole::SimHolder));
        assert!(!can_sync_wifi(DeviceRole::Client, DeviceRole::SimHolder));
        assert!(!can_sync_wifi(DeviceRole::SimHolder, DeviceRole::Primary));
        assert!(!can_sync_wifi(DeviceRole::Primary, DeviceRole::Client));

        // Only SimHolder with hotspot capability may update hotspot password.
        assert!(can_update_hotspot_password(DeviceRole::SimHolder, true));
        assert!(!can_update_hotspot_password(DeviceRole::SimHolder, false));
        assert!(!can_update_hotspot_password(DeviceRole::Primary, true));
        assert!(!can_update_hotspot_password(DeviceRole::Client, true));
    }
}
