// OmniSIM Bridge Source-Available Noncommercial License
// Copyright (c) 2026 choicenew. All rights reserved.
// Noncommercial use only. Commercial rights reserved exclusively to choicenew.
// See LICENSE in the repository root for full terms.

use std::fs;
use std::io;
use std::path::Path;

use omnisim_core::pairing::{DeviceRole, PairingBundle};
use omnisim_core::protocol::TransportKind;
use omnisim_notify::{AppNotification, NotificationHub};
use omnisim_vowlan::wifi_sync::HotspotUpstream;
use omnisim_vpn::VpnBackend;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NetworkMode {
    Auto,
    Wifi,
    Cellular,
    Hotspot,
}

impl NetworkMode {
    pub fn wire_name(&self) -> &'static str {
        match self {
            NetworkMode::Auto => "auto",
            NetworkMode::Wifi => "wifi",
            NetworkMode::Cellular => "cellular",
            NetworkMode::Hotspot => "hotspot",
        }
    }

    pub fn from_wire(value: &str) -> Result<Self, String> {
        match value.trim().to_ascii_lowercase().as_str() {
            "auto" => Ok(NetworkMode::Auto),
            "wifi" | "wifi_only" => Ok(NetworkMode::Wifi),
            "cellular" | "cellular_only" => Ok(NetworkMode::Cellular),
            "hotspot" | "hotspot_lan" => Ok(NetworkMode::Hotspot),
            other => Err(format!(
                "Unknown network mode: {other} (expected auto|wifi|cellular|hotspot)"
            )),
        }
    }

    pub fn hotspot_ready(&self) -> bool {
        matches!(self, NetworkMode::Auto | NetworkMode::Hotspot)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PairedDevice {
    pub device_id: String,
    pub host: String,
    pub port: u16,
    pub role: DeviceRole,
    pub pubkey_b64: String,
    pub token: String,
    pub expires_at_ms: u64,
    pub sip_listen: Option<String>,
}

impl From<PairingBundle> for PairedDevice {
    fn from(b: PairingBundle) -> Self {
        Self {
            device_id: b.device_id,
            host: b.host,
            port: b.port,
            role: b.role,
            pubkey_b64: b.pubkey_b64,
            token: b.token,
            expires_at_ms: b.expires_at_ms,
            sip_listen: b.sip_listen,
        }
    }
}

impl PairedDevice {
    pub fn to_full_json(&self) -> String {
        let sip = match &self.sip_listen {
            Some(s) => format!("\"{}\"", json_escape(s)),
            None => "null".to_string(),
        };
        format!(
            "{{\"device_id\":\"{}\",\"host\":\"{}\",\"port\":{},\"role\":\"{}\",\"pubkey_b64\":\"{}\",\"token\":\"{}\",\"expires_at_ms\":{},\"sip_listen\":{sip}}}",
            json_escape(&self.device_id),
            json_escape(&self.host),
            self.port,
            self.role.as_wire(),
            json_escape(&self.pubkey_b64),
            json_escape(&self.token),
            self.expires_at_ms
        )
    }

    pub fn to_redacted_json(&self) -> String {
        let sip = match &self.sip_listen {
            Some(s) => format!("\"{}\"", json_escape(s)),
            None => "null".to_string(),
        };
        format!(
            "{{\"device_id\":\"{}\",\"host\":\"{}\",\"port\":{},\"role\":\"{}\",\"expires_at_ms\":{},\"sip_listen\":{sip},\"token_set\":{}}}",
            json_escape(&self.device_id),
            json_escape(&self.host),
            self.port,
            self.role.as_wire(),
            self.expires_at_ms,
            !self.token.is_empty()
        )
    }

    fn from_json_obj(obj: &str) -> Option<Self> {
        let device_id = json_get_str(obj, "device_id")?;
        let host = json_get_str(obj, "host")?;
        let port = json_get_u64(obj, "port")? as u16;
        let role_str = json_get_str(obj, "role")?;
        let role = DeviceRole::from_wire(&role_str).ok()?;
        let pubkey_b64 = json_get_str(obj, "pubkey_b64").unwrap_or_default();
        let token = json_get_str(obj, "token").unwrap_or_default();
        let expires_at_ms = json_get_u64(obj, "expires_at_ms").unwrap_or(0);
        let sip_listen = json_get_str(obj, "sip_listen").filter(|s| !s.is_empty());
        Some(Self {
            device_id,
            host,
            port,
            role,
            pubkey_b64,
            token,
            expires_at_ms,
            sip_listen,
        })
    }
}

pub fn vpn_backend_from_wire(value: &str) -> Result<VpnBackend, String> {
    match value.trim().to_ascii_lowercase().as_str() {
        "clash_mihomo" | "clash" | "mihomo" => Ok(VpnBackend::ClashMihomo),
        "v2ray_xray" | "v2ray" | "xray" => Ok(VpnBackend::V2RayXray),
        "custom_webui" | "custom" | "webui" => Ok(VpnBackend::CustomWebUi),
        other => Err(format!(
            "Unknown vpn backend: {other} (expected clash_mihomo|v2ray_xray|custom_webui)"
        )),
    }
}

#[derive(Debug, Clone)]
pub struct DaemonState {
    pub mode: TransportKind,
    pub sip_enabled: bool,
    pub sip_listen: String,
    pub network_mode: NetworkMode,
    pub hotspot_ssid: String,
    pub hotspot_password: String,
    pub hotspot_upstream: HotspotUpstream,
    pub vpn_backend: VpnBackend,
    pub vpn_controller_url: String,
    pub vpn_webui_url: Option<String>,
    pub vpn_secret_token: Option<String>,
    pub vpn_enabled: bool,
    pub lpac_bin: String,
    pub paired_devices: Vec<PairedDevice>,
    pub notifications: NotificationHub,
}

impl Default for DaemonState {
    fn default() -> Self {
        Self {
            mode: TransportKind::VoWlan,
            sip_enabled: true,
            sip_listen: "0.0.0.0:5060".to_string(),
            network_mode: NetworkMode::Auto,
            hotspot_ssid: "OmniSIM-Hotspot".to_string(),
            hotspot_password: String::new(),
            hotspot_upstream: HotspotUpstream::Auto,
            vpn_backend: VpnBackend::ClashMihomo,
            vpn_controller_url: "http://127.0.0.1:9090".to_string(),
            vpn_webui_url: None,
            vpn_secret_token: None,
            vpn_enabled: false,
            lpac_bin: "lpac".to_string(),
            paired_devices: Vec::new(),
            notifications: NotificationHub::default(),
        }
    }
}

impl DaemonState {
    pub fn upsert_paired_device(&mut self, device: PairedDevice) {
        if let Some(existing) = self
            .paired_devices
            .iter_mut()
            .find(|d| d.device_id == device.device_id)
        {
            *existing = device;
        } else {
            self.paired_devices.push(device);
        }
    }

    pub fn notifications_json(&self) -> String {
        let items: Vec<String> = self
            .notifications
            .list()
            .iter()
            .map(notification_to_json)
            .collect();
        format!("[{}]", items.join(","))
    }

    /// Redacted JSON safe for HTTP responses and logs (never leaks passwords or tokens).
    pub fn to_redacted_json(&self) -> String {
        let devices: Vec<String> = self
            .paired_devices
            .iter()
            .map(|d| d.to_redacted_json())
            .collect();
        let webui = match &self.vpn_webui_url {
            Some(u) => format!("\"{}\"", json_escape(u)),
            None => "null".to_string(),
        };
        let hotspot_password_set = !self.hotspot_password.is_empty();
        let vpn_secret_set = self
            .vpn_secret_token
            .as_ref()
            .map(|s| !s.is_empty())
            .unwrap_or(false);

        format!(
            "{{\"mode\":\"{}\",\"sip_enabled\":{},\"sip_listen\":\"{}\",\"network_mode\":\"{}\",\"hotspot_ready\":{},\"hotspot_ssid\":\"{}\",\"hotspot_password_set\":{hotspot_password_set},\"hotspot_upstream\":\"{}\",\"vpn_backend\":\"{}\",\"vpn_controller_url\":\"{}\",\"vpn_webui_url\":{webui},\"vpn_secret_set\":{vpn_secret_set},\"vpn_enabled\":{},\"lpac_bin\":\"{}\",\"paired_devices\":[{}],\"notifications_count\":{}}}",
            self.mode.wire_name(),
            self.sip_enabled,
            json_escape(&self.sip_listen),
            self.network_mode.wire_name(),
            self.network_mode.hotspot_ready(),
            json_escape(&self.hotspot_ssid),
            self.hotspot_upstream.as_wire(),
            self.vpn_backend.as_wire(),
            json_escape(&self.vpn_controller_url),
            self.vpn_enabled,
            json_escape(&self.lpac_bin),
            devices.join(","),
            self.notifications.list().len()
        )
    }

    /// Full JSON written only to the local state file.
    pub fn to_persisted_json(&self) -> String {
        let devices: Vec<String> = self
            .paired_devices
            .iter()
            .map(|d| d.to_full_json())
            .collect();
        let notifs = self.notifications_json();
        let webui = match &self.vpn_webui_url {
            Some(u) => format!("\"{}\"", json_escape(u)),
            None => "null".to_string(),
        };
        let secret = match &self.vpn_secret_token {
            Some(s) => format!("\"{}\"", json_escape(s)),
            None => "null".to_string(),
        };
        format!(
            "{{\"mode\":\"{}\",\"sip_enabled\":{},\"sip_listen\":\"{}\",\"network_mode\":\"{}\",\"hotspot_ssid\":\"{}\",\"hotspot_password\":\"{}\",\"hotspot_upstream\":\"{}\",\"vpn_backend\":\"{}\",\"vpn_controller_url\":\"{}\",\"vpn_webui_url\":{webui},\"vpn_secret_token\":{secret},\"vpn_enabled\":{},\"lpac_bin\":\"{}\",\"paired_devices\":[{}],\"notifications\":{notifs}}}",
            self.mode.wire_name(),
            self.sip_enabled,
            json_escape(&self.sip_listen),
            self.network_mode.wire_name(),
            json_escape(&self.hotspot_ssid),
            json_escape(&self.hotspot_password),
            self.hotspot_upstream.as_wire(),
            self.vpn_backend.as_wire(),
            json_escape(&self.vpn_controller_url),
            self.vpn_enabled,
            json_escape(&self.lpac_bin),
            devices.join(",")
        )
    }

    pub fn from_persisted_json(raw: &str) -> Result<Self, String> {
        let mut state = DaemonState::default();
        if let Some(m) = json_get_str(raw, "mode") {
            if let Ok(kind) = TransportKind::from_wire(&m) {
                state.mode = kind;
            }
        }
        if let Some(b) = json_get_bool(raw, "sip_enabled") {
            state.sip_enabled = b;
        }
        if let Some(s) = json_get_str(raw, "sip_listen") {
            if !s.is_empty() {
                state.sip_listen = s;
            }
        }
        if let Some(nm) = json_get_str(raw, "network_mode") {
            if let Ok(parsed) = NetworkMode::from_wire(&nm) {
                state.network_mode = parsed;
            }
        }
        if let Some(s) = json_get_str(raw, "hotspot_ssid") {
            state.hotspot_ssid = s;
        }
        if let Some(s) = json_get_str(raw, "hotspot_password") {
            state.hotspot_password = s;
        }
        if let Some(u) = json_get_str(raw, "hotspot_upstream") {
            if let Ok(parsed) = HotspotUpstream::from_wire(&u) {
                state.hotspot_upstream = parsed;
            }
        }
        if let Some(b) = json_get_str(raw, "vpn_backend") {
            if let Ok(parsed) = vpn_backend_from_wire(&b) {
                state.vpn_backend = parsed;
            }
        }
        if let Some(u) = json_get_str(raw, "vpn_controller_url") {
            if !u.is_empty() {
                state.vpn_controller_url = u;
            }
        }
        state.vpn_webui_url = json_get_str(raw, "vpn_webui_url").filter(|s| !s.is_empty());
        state.vpn_secret_token = json_get_str(raw, "vpn_secret_token").filter(|s| !s.is_empty());
        if let Some(b) = json_get_bool(raw, "vpn_enabled") {
            state.vpn_enabled = b;
        }
        if let Some(l) = json_get_str(raw, "lpac_bin") {
            if !l.is_empty() {
                state.lpac_bin = l;
            }
        }
        if let Some(arr) = json_get_array_raw(raw, "paired_devices") {
            for obj in json_split_array_objects(arr) {
                if let Some(dev) = PairedDevice::from_json_obj(obj) {
                    state.upsert_paired_device(dev);
                }
            }
        }
        if let Some(arr) = json_get_array_raw(raw, "notifications") {
            for obj in json_split_array_objects(arr) {
                if let Some(n) = notification_from_json_obj(obj) {
                    state.notifications.ingest(n, 0);
                }
            }
        }
        Ok(state)
    }

    /// Atomic save: writes to a temporary sibling file and renames over `path`.
    pub fn save_to_file(&self, path: &Path) -> io::Result<()> {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent)?;
            }
        }
        let tmp_path = path.with_extension("json.tmp");
        let payload = self.to_persisted_json();
        fs::write(&tmp_path, payload.as_bytes())?;
        fs::rename(&tmp_path, path)?;
        Ok(())
    }

    pub fn load_from_file(path: &Path) -> io::Result<Option<Self>> {
        match fs::read_to_string(path) {
            Ok(raw) => {
                let parsed = Self::from_persisted_json(&raw)
                    .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
                Ok(Some(parsed))
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(e),
        }
    }
}

pub fn notification_to_json(n: &AppNotification) -> String {
    let reply_key = match &n.reply_key {
        Some(k) => format!("\"{}\"", json_escape(k)),
        None => "null".to_string(),
    };
    format!(
        "{{\"id\":\"{}\",\"package_name\":\"{}\",\"app_label\":\"{}\",\"title\":\"{}\",\"text\":\"{}\",\"ts_ms\":{},\"source_device_id\":\"{}\",\"can_reply\":{},\"reply_key\":{reply_key}}}",
        json_escape(&n.id),
        json_escape(&n.package_name),
        json_escape(&n.app_label),
        json_escape(&n.title),
        json_escape(&n.text),
        n.ts_ms,
        json_escape(&n.source_device_id),
        n.can_reply
    )
}

pub fn notification_from_json_obj(obj: &str) -> Option<AppNotification> {
    let id = json_get_str(obj, "id")?;
    let package_name = json_get_str(obj, "package_name").unwrap_or_default();
    let app_label = json_get_str(obj, "app_label").unwrap_or_else(|| package_name.clone());
    let title = json_get_str(obj, "title").unwrap_or_default();
    let text = json_get_str(obj, "text").unwrap_or_default();
    let ts_ms = json_get_u64(obj, "ts_ms").unwrap_or(0);
    let source_device_id = json_get_str(obj, "source_device_id").unwrap_or_default();
    let can_reply = json_get_bool(obj, "can_reply").unwrap_or(false);
    let reply_key = json_get_str(obj, "reply_key").filter(|s| !s.is_empty());

    let mut notif = AppNotification::new(
        id,
        package_name,
        app_label,
        title,
        text,
        ts_ms,
        source_device_id,
    );
    if can_reply {
        if let Some(k) = reply_key {
            notif = notif.with_reply(k);
        } else {
            notif.can_reply = true;
        }
    }
    Some(notif)
}

pub fn json_escape(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out
}

fn find_json_value_start(json: &str, key: &str) -> Option<usize> {
    let needle = format!("\"{key}\"");
    let mut pos = 0;
    let bytes = json.as_bytes();
    while let Some(rel) = json[pos..].find(&needle) {
        let key_start = pos + rel;
        let after_key = key_start + needle.len();
        let rest = &json[after_key..];
        let trimmed = rest.trim_start();
        if let Some(after_colon) = trimmed.strip_prefix(':') {
            let ws_len = rest.len() - trimmed.len() + 1;
            let val_trimmed = after_colon.trim_start();
            let val_ws = after_colon.len() - val_trimmed.len();
            // Ensure we matched a key at object scope or separated by whitespace/brace/comma.
            let prev_ok = key_start == 0
                || matches!(
                    bytes[key_start - 1],
                    b'{' | b',' | b' ' | b'\n' | b'\r' | b'\t'
                );
            if prev_ok {
                return Some(after_key + ws_len + val_ws);
            }
        }
        pos = after_key;
    }
    None
}

fn parse_json_string_at(json: &str, start: usize) -> Option<String> {
    let rest = &json[start..];
    if !rest.starts_with('"') {
        return None;
    }
    let mut out = String::new();
    let mut chars = rest[1..].chars();
    while let Some(ch) = chars.next() {
        match ch {
            '"' => return Some(out),
            '\\' => match chars.next()? {
                '"' => out.push('"'),
                '\\' => out.push('\\'),
                '/' => out.push('/'),
                'n' => out.push('\n'),
                'r' => out.push('\r'),
                't' => out.push('\t'),
                other => out.push(other),
            },
            c => out.push(c),
        }
    }
    None
}

pub fn json_get_str(json: &str, key: &str) -> Option<String> {
    let start = find_json_value_start(json, key)?;
    let rest = &json[start..];
    if rest.starts_with("null") {
        return None;
    }
    parse_json_string_at(json, start)
}

pub fn json_get_bool(json: &str, key: &str) -> Option<bool> {
    let start = find_json_value_start(json, key)?;
    let rest = &json[start..];
    if rest.starts_with("true") {
        Some(true)
    } else if rest.starts_with("false") {
        Some(false)
    } else {
        None
    }
}

pub fn json_get_u64(json: &str, key: &str) -> Option<u64> {
    let start = find_json_value_start(json, key)?;
    let rest = &json[start..];
    let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
    if digits.is_empty() {
        return None;
    }
    digits.parse().ok()
}

pub fn json_get_array_raw<'a>(json: &'a str, key: &str) -> Option<&'a str> {
    let start = find_json_value_start(json, key)?;
    let rest = &json[start..];
    if !rest.starts_with('[') {
        return None;
    }
    let mut depth = 0usize;
    let mut in_str = false;
    let mut escape = false;
    for (idx, ch) in rest.char_indices() {
        if in_str {
            if escape {
                escape = false;
            } else if ch == '\\' {
                escape = true;
            } else if ch == '"' {
                in_str = false;
            }
            continue;
        }
        match ch {
            '"' => in_str = true,
            '[' => depth += 1,
            ']' => {
                depth -= 1;
                if depth == 0 {
                    return Some(&rest[1..idx]);
                }
            }
            _ => {}
        }
    }
    None
}

pub fn json_split_array_objects(array_inner: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut depth = 0usize;
    let mut start = 0usize;
    let mut in_str = false;
    let mut escape = false;
    for (idx, ch) in array_inner.char_indices() {
        if in_str {
            if escape {
                escape = false;
            } else if ch == '\\' {
                escape = true;
            } else if ch == '"' {
                in_str = false;
            }
            continue;
        }
        match ch {
            '"' => in_str = true,
            '{' => {
                if depth == 0 {
                    start = idx;
                }
                depth += 1;
            }
            '}' => {
                if depth > 0 {
                    depth -= 1;
                    if depth == 0 {
                        out.push(&array_inner[start..=idx]);
                    }
                }
            }
            _ => {}
        }
    }
    out
}
