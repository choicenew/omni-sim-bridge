//! Device VPN WebUI & controller adapter for OmniSIM Bridge.
//!
//! Supports controlling on-device proxies/VPNs that expose a local REST API or
//! WebUI (such as Clash/mihomo External Controller, V2Ray/Xray/v2rayA, or any
//! custom WebUI endpoint) without hardcoding third-party binaries or leaking
//! bearer secrets in logs.

pub mod http;

pub use http::{execute_vpn_request, parse_http_target, VpnHttpResponse};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VpnBackend {
    ClashMihomo,
    V2RayXray,
    CustomWebUi,
}

impl VpnBackend {
    pub fn as_wire(&self) -> &'static str {
        match self {
            VpnBackend::ClashMihomo => "clash_mihomo",
            VpnBackend::V2RayXray => "v2ray_xray",
            VpnBackend::CustomWebUi => "custom_webui",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VpnMode {
    Rule,
    Global,
    Direct,
}

impl VpnMode {
    pub fn as_wire(&self) -> &'static str {
        match self {
            VpnMode::Rule => "rule",
            VpnMode::Global => "global",
            VpnMode::Direct => "direct",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VpnError {
    InvalidUrl(String),
    EmptyGroupOrNode,
    UnsupportedForBackend,
}

impl core::fmt::Display for VpnError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            VpnError::InvalidUrl(u) => write!(f, "invalid http/https URL: {u}"),
            VpnError::EmptyGroupOrNode => write!(f, "proxy group and node name must not be empty"),
            VpnError::UnsupportedForBackend => {
                write!(f, "operation is not supported for this VPN backend")
            }
        }
    }
}

impl std::error::Error for VpnError {}

fn validate_http_url(url: &str) -> Result<String, VpnError> {
    let trimmed = url.trim().trim_end_matches('/');
    let rest = trimmed
        .strip_prefix("http://")
        .or_else(|| trimmed.strip_prefix("https://"))
        .ok_or_else(|| VpnError::InvalidUrl(url.to_string()))?;
    if rest.is_empty() || rest.starts_with('/') {
        return Err(VpnError::InvalidUrl(url.to_string()));
    }
    Ok(trimmed.to_string())
}

/// Configuration for a VPN controller / WebUI running on the SIM holder or home router.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VpnEndpoint {
    pub backend: VpnBackend,
    pub controller_url: String,
    pub webui_url: Option<String>,
    pub secret_token: Option<String>,
    pub enabled: bool,
}

impl VpnEndpoint {
    pub fn new(
        backend: VpnBackend,
        controller_url: impl Into<String>,
        webui_url: Option<String>,
        secret_token: Option<String>,
        enabled: bool,
    ) -> Result<Self, VpnError> {
        let controller_url = validate_http_url(&controller_url.into())?;
        let webui_url = match webui_url {
            Some(u) if !u.trim().is_empty() => Some(validate_http_url(&u)?),
            _ => None,
        };
        Ok(Self {
            backend,
            controller_url,
            webui_url,
            secret_token: secret_token.filter(|s| !s.is_empty()),
            enabled,
        })
    }

    /// Returns the URL to open in an embedded WebView or browser (falls back to controller URL).
    pub fn open_webui_url(&self) -> &str {
        self.webui_url.as_deref().unwrap_or(&self.controller_url)
    }

    /// Redacted summary safe for UI display or logs (never exposes `secret_token`).
    pub fn redacted_summary(&self) -> String {
        let auth = if self.secret_token.is_some() {
            "auth=set"
        } else {
            "auth=none"
        };
        format!(
            "backend={} controller={} webui={} enabled={} {}",
            self.backend.as_wire(),
            self.controller_url,
            self.open_webui_url(),
            self.enabled,
            auth
        )
    }
}

/// A transport-agnostic HTTP request specification produced for platform HTTP clients.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VpnHttpRequest {
    pub method: String,
    pub url: String,
    pub authorization: Option<String>,
    pub body_json: Option<String>,
}

fn auth_header(endpoint: &VpnEndpoint) -> Option<String> {
    endpoint
        .secret_token
        .as_ref()
        .map(|s| format!("Bearer {s}"))
}

fn json_escape(input: &str) -> String {
    input
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
}

/// Builds a health/version probe request for Clash/mihomo or V2Ray/Xray APIs.
pub fn build_version_request(endpoint: &VpnEndpoint) -> VpnHttpRequest {
    let path = match endpoint.backend {
        VpnBackend::ClashMihomo => "/version",
        VpnBackend::V2RayXray => "/api/version",
        VpnBackend::CustomWebUi => "/",
    };
    VpnHttpRequest {
        method: "GET".to_string(),
        url: format!("{}{}", endpoint.controller_url, path),
        authorization: auth_header(endpoint),
        body_json: None,
    }
}

/// Builds a Clash/mihomo proxy-selection request (`PUT /proxies/{group}`).
pub fn build_select_proxy_request(
    endpoint: &VpnEndpoint,
    group: &str,
    node: &str,
) -> Result<VpnHttpRequest, VpnError> {
    if endpoint.backend != VpnBackend::ClashMihomo {
        return Err(VpnError::UnsupportedForBackend);
    }
    if group.trim().is_empty() || node.trim().is_empty() {
        return Err(VpnError::EmptyGroupOrNode);
    }
    Ok(VpnHttpRequest {
        method: "PUT".to_string(),
        url: format!("{}/proxies/{}", endpoint.controller_url, group.trim()),
        authorization: auth_header(endpoint),
        body_json: Some(format!(r#"{{"name":"{}"}}"#, json_escape(node.trim()))),
    })
}

/// Builds a Clash/mihomo mode switch request (`PATCH /configs`).
pub fn build_set_mode_request(
    endpoint: &VpnEndpoint,
    mode: VpnMode,
) -> Result<VpnHttpRequest, VpnError> {
    if endpoint.backend != VpnBackend::ClashMihomo {
        return Err(VpnError::UnsupportedForBackend);
    }
    Ok(VpnHttpRequest {
        method: "PATCH".to_string(),
        url: format!("{}/configs", endpoint.controller_url),
        authorization: auth_header(endpoint),
        body_json: Some(format!(r#"{{"mode":"{}"}}"#, mode.as_wire())),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn endpoint_validates_urls_and_redacts_secret() {
        let ep = VpnEndpoint::new(
            VpnBackend::ClashMihomo,
            "http://127.0.0.1:9090/",
            Some("http://127.0.0.1:9090/ui/".to_string()),
            Some("top-secret-token".to_string()),
            true,
        )
        .unwrap();
        assert_eq!(ep.controller_url, "http://127.0.0.1:9090");
        assert_eq!(ep.open_webui_url(), "http://127.0.0.1:9090/ui");
        let summary = ep.redacted_summary();
        assert!(!summary.contains("top-secret-token"));
        assert!(summary.contains("auth=set"));

        assert!(VpnEndpoint::new(VpnBackend::V2RayXray, "ftp://bad", None, None, true).is_err());
        assert!(VpnEndpoint::new(VpnBackend::CustomWebUi, "http://", None, None, true).is_err());
    }

    #[test]
    fn clash_mihomo_builds_version_select_and_mode_requests() {
        let ep = VpnEndpoint::new(
            VpnBackend::ClashMihomo,
            "http://192.168.43.1:9090",
            None,
            Some("mysecret".to_string()),
            true,
        )
        .unwrap();

        let ver = build_version_request(&ep);
        assert_eq!(ver.method, "GET");
        assert_eq!(ver.url, "http://192.168.43.1:9090/version");
        assert_eq!(ver.authorization.as_deref(), Some("Bearer mysecret"));

        let sel = build_select_proxy_request(&ep, "PROXY", "HK-01").unwrap();
        assert_eq!(sel.method, "PUT");
        assert_eq!(sel.url, "http://192.168.43.1:9090/proxies/PROXY");
        assert_eq!(sel.body_json.as_deref(), Some(r#"{"name":"HK-01"}"#));

        let mode = build_set_mode_request(&ep, VpnMode::Global).unwrap();
        assert_eq!(mode.method, "PATCH");
        assert_eq!(mode.body_json.as_deref(), Some(r#"{"mode":"global"}"#));

        assert!(build_select_proxy_request(&ep, "", "HK-01").is_err());
    }

    #[test]
    fn v2ray_and_custom_webui_endpoints_work() {
        let v2 = VpnEndpoint::new(
            VpnBackend::V2RayXray,
            "http://127.0.0.1:2017",
            Some("http://127.0.0.1:2017".to_string()),
            None,
            true,
        )
        .unwrap();
        let req = build_version_request(&v2);
        assert_eq!(req.url, "http://127.0.0.1:2017/api/version");
        assert!(build_select_proxy_request(&v2, "PROXY", "US-01").is_err());
        assert!(build_set_mode_request(&v2, VpnMode::Rule).is_err());
    }
}
