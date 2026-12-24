// OmniSIM Bridge Source-Available Noncommercial License
// Copyright (c) 2026 choicenew. All rights reserved.
// Noncommercial use only. Commercial rights reserved exclusively to choicenew.
// See LICENSE in the repository root for full terms.

use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use omnisim_core::pairing::PairingBundle;
use omnisim_esim::{EsimManager, SystemLpacRunner};
use omnisim_notify::NotifyError;
use omnisim_vowlan::wifi_sync::{HotspotBand, HotspotConfig, HotspotUpstream, WifiSecurity};
use omnisim_vpn::{build_version_request, execute_vpn_request, VpnEndpoint};

use crate::state::{
    json_escape, json_get_bool, json_get_str, notification_from_json_obj, vpn_backend_from_wire,
    DaemonState, NetworkMode, PairedDevice,
};

pub const DAEMON_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Clone)]
pub struct AppContext {
    pub state: Arc<Mutex<DaemonState>>,
    pub state_file: PathBuf,
    pub started_at_secs: u64,
}

impl AppContext {
    pub fn new(state: DaemonState, state_file: PathBuf) -> Self {
        Self {
            state: Arc::new(Mutex::new(state)),
            state_file,
            started_at_secs: unix_timestamp_secs(),
        }
    }

    fn persist_locked(&self, state: &DaemonState) -> Result<(), String> {
        state
            .save_to_file(&self.state_file)
            .map_err(|e| format!("failed to persist state: {e}"))
    }
}

pub fn unix_timestamp_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub fn unix_timestamp_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

pub struct HttpServer {
    listener: TcpListener,
    ctx: AppContext,
}

impl HttpServer {
    pub fn bind(addr: &str, ctx: AppContext) -> io::Result<Self> {
        let listener = TcpListener::bind(addr)?;
        listener.set_nonblocking(true)?;
        Ok(Self { listener, ctx })
    }

    pub fn local_addr(&self) -> io::Result<SocketAddr> {
        self.listener.local_addr()
    }

    pub fn serve(&self, shutdown: Arc<AtomicBool>) -> io::Result<()> {
        while !shutdown.load(Ordering::Relaxed) {
            match self.listener.accept() {
                Ok((stream, _peer)) => {
                    let ctx = self.ctx.clone();
                    thread::spawn(move || {
                        let _ = handle_connection(stream, ctx);
                    });
                }
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                    thread::sleep(Duration::from_millis(25));
                }
                Err(e) => return Err(e),
            }
        }
        Ok(())
    }
}

fn handle_connection(mut stream: TcpStream, ctx: AppContext) -> io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(5)))?;
    stream.set_write_timeout(Some(Duration::from_secs(5)))?;

    let mut reader = BufReader::new(stream.try_clone()?);
    let mut request_line = String::new();
    if reader.read_line(&mut request_line)? == 0 {
        return Ok(());
    }
    let parts: Vec<&str> = request_line.trim_end().split_whitespace().collect();
    if parts.len() < 2 {
        return write_json(&mut stream, 400, "Bad Request", r#"{"error":"malformed request line"}"#);
    }
    let method = parts[0].to_ascii_uppercase();
    let full_path = parts[1];
    let path = full_path.split('?').next().unwrap_or(full_path);

    let mut content_length = 0usize;
    loop {
        let mut line = String::new();
        let n = reader.read_line(&mut line)?;
        if n == 0 || line == "\r\n" || line == "\n" {
            break;
        }
        if let Some((k, v)) = line.split_once(':') {
            if k.trim().eq_ignore_ascii_case("Content-Length") {
                content_length = v.trim().parse::<usize>().unwrap_or(0).min(1024 * 1024);
            }
        }
    }

    let mut body = vec![0u8; content_length];
    if content_length > 0 {
        reader.read_exact(&mut body)?;
    }
    let body_str = String::from_utf8_lossy(&body).to_string();

    let (status, reason, resp_body) = route_request(&ctx, &method, path, &body_str);
    write_json(&mut stream, status, reason, &resp_body)
}

fn write_json(stream: &mut TcpStream, status: u16, reason: &str, json: &str) -> io::Result<()> {
    let header = format!(
        "HTTP/1.1 {status} {reason}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\nAccess-Control-Allow-Origin: *\r\n\r\n",
        json.len()
    );
    stream.write_all(header.as_bytes())?;
    stream.write_all(json.as_bytes())?;
    stream.flush()
}

fn err_json(msg: &str) -> String {
    format!("{{\"error\":\"{}\"}}", json_escape(msg))
}

fn route_request(ctx: &AppContext, method: &str, path: &str, body: &str) -> (u16, &'static str, String) {
    match (method, path) {
        ("GET", "/healthz") => {
            let st = ctx.state.lock().unwrap();
            let now = unix_timestamp_secs();
            let json = format!(
                "{{\"status\":\"ok\",\"service\":\"omnisim-daemon\",\"version\":\"{DAEMON_VERSION}\",\"mode\":\"{}\",\"sip_enabled\":{},\"sip_listen\":\"{}\",\"network_mode\":\"{}\",\"hotspot_ready\":{},\"lpac_bin\":\"{}\",\"timestamp\":{now},\"uptime_secs\":{},\"core_self_test\":true}}",
                st.mode.wire_name(),
                st.sip_enabled,
                json_escape(&st.sip_listen),
                st.network_mode.wire_name(),
                st.network_mode.hotspot_ready(),
                json_escape(&st.lpac_bin),
                now.saturating_sub(ctx.started_at_secs)
            );
            (200, "OK", json)
        }
        ("GET", "/v1/state") => {
            let st = ctx.state.lock().unwrap();
            (200, "OK", st.to_redacted_json())
        }
        ("POST", "/v1/pair/import") => {
            let Some(uri) = json_get_str(body, "uri") else {
                return (400, "Bad Request", err_json("missing required field: uri"));
            };
            let bundle = match PairingBundle::from_uri(&uri) {
                Ok(b) => b,
                Err(e) => return (400, "Bad Request", err_json(&e.to_string())),
            };
            let device: PairedDevice = bundle.into();
            let redacted = device.to_redacted_json();
            let mut st = ctx.state.lock().unwrap();
            st.upsert_paired_device(device);
            if let Err(e) = ctx.persist_locked(&st) {
                return (500, "Internal Server Error", err_json(&e));
            }
            (200, "OK", format!("{{\"paired\":true,\"device\":{redacted}}}"))
        }
        ("GET", "/v1/notifications") => {
            let st = ctx.state.lock().unwrap();
            (
                200,
                "OK",
                format!("{{\"notifications\":{}}}", st.notifications_json()),
            )
        }
        ("POST", "/v1/notifications/ingest") => {
            let Some(mut notif) = notification_from_json_obj(body) else {
                return (400, "Bad Request", err_json("missing required notification field: id"));
            };
            if notif.ts_ms == 0 {
                notif.ts_ms = unix_timestamp_ms();
            }
            let notif_id = notif.id.clone();
            let mut st = ctx.state.lock().unwrap();
            let accepted = st.notifications.ingest(notif, 5_000);
            if accepted {
                if let Err(e) = ctx.persist_locked(&st) {
                    return (500, "Internal Server Error", err_json(&e));
                }
            }
            (
                200,
                "OK",
                format!(
                    "{{\"accepted\":{accepted},\"id\":\"{}\"}}",
                    json_escape(&notif_id)
                ),
            )
        }
        ("POST", "/v1/notifications/reply") => {
            let id = json_get_str(body, "id")
                .or_else(|| json_get_str(body, "notification_id"))
                .unwrap_or_default();
            let text = json_get_str(body, "text").unwrap_or_default();
            let replier = json_get_str(body, "replier_device_id")
                .unwrap_or_else(|| "daemon-api".to_string());
            if id.is_empty() {
                return (400, "Bad Request", err_json("missing required field: id"));
            }
            let st = ctx.state.lock().unwrap();
            match st
                .notifications
                .route_reply(&id, &text, &replier, unix_timestamp_ms())
            {
                Ok(reply) => (
                    200,
                    "OK",
                    format!(
                        "{{\"routed\":true,\"notification_id\":\"{}\",\"reply_key\":\"{}\",\"text\":\"{}\",\"source_device_id\":\"{}\",\"replier_device_id\":\"{}\",\"ts_ms\":{}}}",
                        json_escape(&reply.notification_id),
                        json_escape(&reply.reply_key),
                        json_escape(&reply.text),
                        json_escape(&reply.source_device_id),
                        json_escape(&reply.replier_device_id),
                        reply.ts_ms
                    ),
                ),
                Err(NotifyError::NotFound) => (404, "Not Found", err_json("notification not found")),
                Err(e) => (400, "Bad Request", err_json(&e.to_string())),
            }
        }
        ("DELETE", p) if p.starts_with("/v1/notifications/") => {
            let id = &p["/v1/notifications/".len()..];
            if id.is_empty() {
                return (400, "Bad Request", err_json("missing notification id"));
            }
            let mut st = ctx.state.lock().unwrap();
            let dismissed = st.notifications.dismiss(id);
            if dismissed {
                if let Err(e) = ctx.persist_locked(&st) {
                    return (500, "Internal Server Error", err_json(&e));
                }
                (
                    200,
                    "OK",
                    format!("{{\"dismissed\":true,\"id\":\"{}\"}}", json_escape(id)),
                )
            } else {
                (404, "Not Found", err_json("notification not found"))
            }
        }
        ("POST", "/v1/network/mode") => {
            let Some(mode_str) = json_get_str(body, "mode") else {
                return (400, "Bad Request", err_json("missing required field: mode"));
            };
            let mode = match NetworkMode::from_wire(&mode_str) {
                Ok(m) => m,
                Err(e) => return (400, "Bad Request", err_json(&e)),
            };
            let mut st = ctx.state.lock().unwrap();
            st.network_mode = mode;
            if let Err(e) = ctx.persist_locked(&st) {
                return (500, "Internal Server Error", err_json(&e));
            }
            (
                200,
                "OK",
                format!(
                    "{{\"network_mode\":\"{}\",\"hotspot_ready\":{}}}",
                    mode.wire_name(),
                    mode.hotspot_ready()
                ),
            )
        }
        ("POST", "/v1/sip/config") => {
            let mut st = ctx.state.lock().unwrap();
            if let Some(enabled) = json_get_bool(body, "enabled") {
                st.sip_enabled = enabled;
            }
            if let Some(listen) = json_get_str(body, "listen") {
                if listen.trim().is_empty() {
                    return (400, "Bad Request", err_json("listen address cannot be empty"));
                }
                st.sip_listen = listen;
            }
            if let Err(e) = ctx.persist_locked(&st) {
                return (500, "Internal Server Error", err_json(&e));
            }
            (
                200,
                "OK",
                format!(
                    "{{\"sip_enabled\":{},\"sip_listen\":\"{}\"}}",
                    st.sip_enabled,
                    json_escape(&st.sip_listen)
                ),
            )
        }
        ("POST", "/v1/hotspot/config") => {
            let mut st = ctx.state.lock().unwrap();
            let ssid = json_get_str(body, "ssid").unwrap_or_else(|| st.hotspot_ssid.clone());
            let supplied_password = json_get_str(body, "password");
            let password = supplied_password
                .clone()
                .unwrap_or_else(|| st.hotspot_password.clone());
            let upstream = match json_get_str(body, "upstream") {
                Some(u) => match HotspotUpstream::from_wire(&u) {
                    Ok(parsed) => parsed,
                    Err(e) => return (400, "Bad Request", err_json(&e.to_string())),
                },
                None => st.hotspot_upstream,
            };

            let security = if supplied_password.is_none() && password.is_empty() {
                WifiSecurity::Open
            } else {
                WifiSecurity::Wpa2Psk
            };
            let mut hs = match HotspotConfig::new(&ssid, &password, security, HotspotBand::Dual, true)
            {
                Ok(c) => c,
                Err(e) => return (400, "Bad Request", err_json(&e.to_string())),
            };
            hs.set_upstream(upstream);

            st.hotspot_ssid = hs.ssid;
            st.hotspot_password = hs.password;
            st.hotspot_upstream = hs.upstream;
            let pw_set = !st.hotspot_password.is_empty();
            if let Err(e) = ctx.persist_locked(&st) {
                return (500, "Internal Server Error", err_json(&e));
            }
            (
                200,
                "OK",
                format!(
                    "{{\"hotspot_ssid\":\"{}\",\"hotspot_password_set\":{},\"hotspot_upstream\":\"{}\"}}",
                    json_escape(&st.hotspot_ssid),
                    pw_set,
                    st.hotspot_upstream.as_wire()
                ),
            )
        }
        ("POST", "/v1/vpn/config") => {
            let mut st = ctx.state.lock().unwrap();
            let backend = match json_get_str(body, "backend") {
                Some(b) => match vpn_backend_from_wire(&b) {
                    Ok(parsed) => parsed,
                    Err(e) => return (400, "Bad Request", err_json(&e)),
                },
                None => st.vpn_backend.clone(),
            };
            let controller_url = json_get_str(body, "controller_url")
                .unwrap_or_else(|| st.vpn_controller_url.clone());
            let webui_url = json_get_str(body, "webui_url").or_else(|| st.vpn_webui_url.clone());
            let secret_token =
                json_get_str(body, "secret_token").or_else(|| st.vpn_secret_token.clone());
            let enabled = json_get_bool(body, "enabled").unwrap_or(st.vpn_enabled);

            let ep = match VpnEndpoint::new(backend, controller_url, webui_url, secret_token, enabled)
            {
                Ok(e) => e,
                Err(e) => return (400, "Bad Request", err_json(&e.to_string())),
            };
            st.vpn_backend = ep.backend;
            st.vpn_controller_url = ep.controller_url;
            st.vpn_webui_url = ep.webui_url;
            st.vpn_secret_token = ep.secret_token;
            st.vpn_enabled = ep.enabled;
            if let Err(e) = ctx.persist_locked(&st) {
                return (500, "Internal Server Error", err_json(&e));
            }
            (
                200,
                "OK",
                format!(
                    "{{\"vpn_backend\":\"{}\",\"vpn_controller_url\":\"{}\",\"vpn_enabled\":{},\"vpn_secret_set\":{}}}",
                    st.vpn_backend.as_wire(),
                    json_escape(&st.vpn_controller_url),
                    st.vpn_enabled,
                    st.vpn_secret_token.is_some()
                ),
            )
        }
        ("POST", "/v1/vpn/probe") => {
            let ep = {
                let st = ctx.state.lock().unwrap();
                match VpnEndpoint::new(
                    st.vpn_backend.clone(),
                    st.vpn_controller_url.clone(),
                    st.vpn_webui_url.clone(),
                    st.vpn_secret_token.clone(),
                    st.vpn_enabled,
                ) {
                    Ok(e) => e,
                    Err(e) => return (400, "Bad Request", err_json(&e.to_string())),
                }
            };
            let req = build_version_request(&ep);
            match execute_vpn_request(&req, Duration::from_secs(3)) {
                Ok(resp) => (
                    200,
                    "OK",
                    format!(
                        "{{\"ok\":true,\"status\":{},\"body\":\"{}\"}}",
                        resp.status_code,
                        json_escape(&resp.body)
                    ),
                ),
                Err(e) => (
                    502,
                    "Bad Gateway",
                    format!(
                        "{{\"ok\":false,\"error\":\"{}\"}}",
                        json_escape(&e.to_string())
                    ),
                ),
            }
        }
        ("GET", "/v1/esim/profiles") => {
            let lpac_bin = { ctx.state.lock().unwrap().lpac_bin.clone() };
            let mut mgr = EsimManager::new(SystemLpacRunner::new(&lpac_bin));
            match mgr.refresh_profiles() {
                Ok(profiles) => {
                    let items: Vec<String> = profiles
                        .iter()
                        .map(|p| {
                            let nick = p
                                .nickname
                                .as_deref()
                                .map(|s| format!("\"{}\"", json_escape(s)))
                                .unwrap_or_else(|| "null".to_string());
                            let prov = p
                                .provider
                                .as_deref()
                                .map(|s| format!("\"{}\"", json_escape(s)))
                                .unwrap_or_else(|| "null".to_string());
                            format!(
                                "{{\"iccid\":\"{}\",\"nickname\":{nick},\"provider\":{prov},\"enabled\":{}}}",
                                json_escape(&p.iccid),
                                p.enabled
                            )
                        })
                        .collect();
                    (
                        200,
                        "OK",
                        format!(
                            "{{\"lpac_bin\":\"{}\",\"profiles\":[{}]}}",
                            json_escape(&lpac_bin),
                            items.join(",")
                        ),
                    )
                }
                Err(e) => (
                    503,
                    "Service Unavailable",
                    format!(
                        "{{\"lpac_bin\":\"{}\",\"error\":\"{}\",\"profiles\":[]}}",
                        json_escape(&lpac_bin),
                        json_escape(&e.to_string())
                    ),
                ),
            }
        }
        _ => (404, "Not Found", err_json("route not found")),
    }
}
