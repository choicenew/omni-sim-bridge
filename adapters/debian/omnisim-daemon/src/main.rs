// OmniSIM Bridge Source-Available Noncommercial License
// Copyright (c) 2026 choicenew. All rights reserved.
// Noncommercial use only. Commercial rights reserved exclusively to choicenew.
// See LICENSE in the repository root for full terms.

mod api;
mod state;

use std::env;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;

use omnisim_core::ble::{chunk_frame, BleChannel, BleReassembler, DEFAULT_ATT_MTU};
use omnisim_core::protocol::{CallTransportRouter, Envelope, TransportKind};
use omnisim_core::sip::{SipBridge, SipMessage};
use omnisim_core::transport::ReconnectBackoff;
use omnisim_sip_server::UdpSipServer;

use crate::api::{unix_timestamp_ms, unix_timestamp_secs, AppContext, HttpServer, DAEMON_VERSION};
use crate::state::{json_escape, DaemonState, NetworkMode};

#[derive(Debug, Clone, PartialEq, Eq)]
struct DaemonConfig {
    mode: TransportKind,
    sip_enabled: bool,
    sip_listen: String,
    network_mode: NetworkMode,
    lpac_bin: String,
    api_listen: String,
    state_file: PathBuf,
}

impl Default for DaemonConfig {
    fn default() -> Self {
        Self {
            mode: TransportKind::VoWlan,
            sip_enabled: true,
            sip_listen: "0.0.0.0:5060".to_string(),
            network_mode: NetworkMode::Auto,
            lpac_bin: "lpac".to_string(),
            api_listen: "127.0.0.1:8787".to_string(),
            state_file: PathBuf::from("./omnisim-state.json"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Command {
    Version,
    Health(DaemonConfig),
    SelfTest(DaemonConfig),
    Run(DaemonConfig),
    Help,
}

fn parse_bool(value: &str) -> Result<bool, String> {
    match value.to_ascii_lowercase().as_str() {
        "true" | "1" | "yes" | "on" => Ok(true),
        "false" | "0" | "no" | "off" => Ok(false),
        other => Err(format!(
            "Invalid boolean for --sip-enabled: {other} (expected true|false)"
        )),
    }
}

fn parse_args<I>(args: I) -> Result<Command, String>
where
    I: IntoIterator<Item = String>,
{
    let mut cfg = DaemonConfig::default();
    let mut action: Option<&str> = None;

    let mut iter = args.into_iter();
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--version" | "-V" => action = Some("version"),
            "--health" => action = Some("health"),
            "--self-test" => action = Some("self-test"),
            "--help" | "-h" => action = Some("help"),
            "--mode" => {
                let value = iter.next().ok_or_else(|| {
                    "Missing value for --mode (expected vowlan|relay|sip|ble)".to_string()
                })?;
                cfg.mode = TransportKind::from_wire(&value.to_ascii_lowercase())?;
            }
            other if other.starts_with("--mode=") => {
                let value = &other["--mode=".len()..];
                cfg.mode = TransportKind::from_wire(&value.to_ascii_lowercase())?;
            }
            "--sip-enabled" => {
                let value = iter.next().ok_or_else(|| {
                    "Missing value for --sip-enabled (expected true|false)".to_string()
                })?;
                cfg.sip_enabled = parse_bool(&value)?;
            }
            other if other.starts_with("--sip-enabled=") => {
                let value = &other["--sip-enabled=".len()..];
                cfg.sip_enabled = parse_bool(value)?;
            }
            "--sip-listen" => {
                let value = iter.next().ok_or_else(|| {
                    "Missing value for --sip-listen (expected <addr:port>)".to_string()
                })?;
                if value.is_empty() {
                    return Err("Value for --sip-listen cannot be empty".to_string());
                }
                cfg.sip_listen = value;
            }
            other if other.starts_with("--sip-listen=") => {
                let value = &other["--sip-listen=".len()..];
                if value.is_empty() {
                    return Err("Value for --sip-listen cannot be empty".to_string());
                }
                cfg.sip_listen = value.to_string();
            }
            "--network-mode" => {
                let value = iter.next().ok_or_else(|| {
                    "Missing value for --network-mode (expected auto|wifi|cellular|hotspot)"
                        .to_string()
                })?;
                cfg.network_mode = NetworkMode::from_wire(&value.to_ascii_lowercase())?;
            }
            other if other.starts_with("--network-mode=") => {
                let value = &other["--network-mode=".len()..];
                cfg.network_mode = NetworkMode::from_wire(&value.to_ascii_lowercase())?;
            }
            "--lpac-bin" => {
                let value = iter
                    .next()
                    .ok_or_else(|| "Missing value for --lpac-bin <path>".to_string())?;
                if value.is_empty() {
                    return Err("Value for --lpac-bin cannot be empty".to_string());
                }
                cfg.lpac_bin = value;
            }
            other if other.starts_with("--lpac-bin=") => {
                let value = &other["--lpac-bin=".len()..];
                if value.is_empty() {
                    return Err("Value for --lpac-bin cannot be empty".to_string());
                }
                cfg.lpac_bin = value.to_string();
            }
            "--api-listen" => {
                let value = iter.next().ok_or_else(|| {
                    "Missing value for --api-listen (expected <addr:port>)".to_string()
                })?;
                if value.is_empty() {
                    return Err("Value for --api-listen cannot be empty".to_string());
                }
                cfg.api_listen = value;
            }
            other if other.starts_with("--api-listen=") => {
                let value = &other["--api-listen=".len()..];
                if value.is_empty() {
                    return Err("Value for --api-listen cannot be empty".to_string());
                }
                cfg.api_listen = value.to_string();
            }
            "--state-file" => {
                let value = iter
                    .next()
                    .ok_or_else(|| "Missing value for --state-file <path>".to_string())?;
                if value.is_empty() {
                    return Err("Value for --state-file cannot be empty".to_string());
                }
                cfg.state_file = PathBuf::from(value);
            }
            other if other.starts_with("--state-file=") => {
                let value = &other["--state-file=".len()..];
                if value.is_empty() {
                    return Err("Value for --state-file cannot be empty".to_string());
                }
                cfg.state_file = PathBuf::from(value);
            }
            unknown => {
                return Err(format!("Unknown argument: {unknown}"));
            }
        }
    }

    Ok(match action {
        Some("version") => Command::Version,
        Some("health") => Command::Health(cfg),
        Some("self-test") => Command::SelfTest(cfg),
        Some("help") => Command::Help,
        _ => Command::Run(cfg),
    })
}

fn format_health_json(cfg: &DaemonConfig, ts_secs: u64, self_test_ok: bool) -> String {
    let status = if self_test_ok { "ok" } else { "degraded" };
    let hotspot_ready = cfg.network_mode.hotspot_ready();
    let sip_listen = json_escape(&cfg.sip_listen);
    let api_listen = json_escape(&cfg.api_listen);
    let lpac_bin = json_escape(&cfg.lpac_bin);
    format!(
        "{{\"status\":\"{status}\",\"service\":\"omnisim-daemon\",\"version\":\"{DAEMON_VERSION}\",\"mode\":\"{}\",\"sip_enabled\":{},\"sip_listen\":\"{sip_listen}\",\"api_listen\":\"{api_listen}\",\"network_mode\":\"{}\",\"hotspot_ready\":{hotspot_ready},\"lpac_bin\":\"{lpac_bin}\",\"timestamp\":{ts_secs},\"core_self_test\":{self_test_ok}}}",
        cfg.mode.wire_name(),
        cfg.sip_enabled,
        cfg.network_mode.wire_name()
    )
}

fn run_self_test(cfg: &DaemonConfig) -> Result<String, String> {
    let mode = cfg.mode;

    // 1. Router pinning & drift rejection
    let mut router = CallTransportRouter::new();
    let pinned = router.pin("selftest-call-1", 1, mode, 0)?;
    if pinned.transport != mode {
        return Err(format!("Router pinned wrong transport: {:?}", pinned.transport));
    }

    let mut valid_env = Envelope::new("env-1", "call.dtmf", 1_000, mode);
    valid_env.call_id = Some("selftest-call-1".to_string());
    valid_env.generation = Some(1);
    if !router.validate(&valid_env) {
        return Err("Router rejected valid pinned envelope".to_string());
    }

    let drifted_transport = if mode == TransportKind::Ble {
        TransportKind::Relay
    } else {
        TransportKind::Ble
    };
    let mut drifted_env = valid_env.clone();
    drifted_env.transport = drifted_transport;
    if router.validate(&drifted_env) {
        return Err("Router failed to reject drifted transport".to_string());
    }
    router
        .release("selftest-call-1")
        .ok_or_else(|| "Router failed to release pinned call".to_string())?;

    // 2. BLE chunking & out-of-order reassembly
    let payload: Vec<u8> = (0..48u8).map(|i| i.wrapping_mul(5)).collect();
    let chunks = chunk_frame(BleChannel::Control, 42, &payload, DEFAULT_ATT_MTU)?;
    if chunks.len() < 2 {
        return Err("Expected multi-chunk BLE split for 48-byte payload".to_string());
    }
    let mut reassembler = BleReassembler::new();
    let mut assembled = None;
    for chunk in chunks.iter().rev() {
        if let Some(frame) = reassembler.push(chunk)? {
            assembled = Some(frame);
        }
    }
    let assembled = assembled.ok_or_else(|| "BLE reassembler did not emit frame".to_string())?;
    if assembled.payload != payload
        || assembled.channel != BleChannel::Control
        || assembled.message_id != 42
    {
        return Err("BLE reassembled payload mismatch".to_string());
    }

    // 3. SIP INVITE formatting & parse round-trip
    let bridge = SipBridge::new("omnisim.local", "sim0");
    let mut dial = Envelope::new("sip-1", "call.dial", 2_000, TransportKind::Sip);
    dial.call_id = Some("selftest-sip-1".to_string());
    dial.generation = Some(3);
    dial.sim_slot = Some(1);
    dial.payload.insert("number".to_string(), "+15550199".to_string());
    dial.payload.insert("ip".to_string(), "127.0.0.1".to_string());
    dial.payload.insert("rtpPort".to_string(), "5004".to_string());

    let invite = bridge
        .to_sip(&dial)
        .ok_or_else(|| "SipBridge failed to build INVITE".to_string())?;
    let wire_invite = invite.format();
    let parsed = SipMessage::parse(&wire_invite)?;
    if parsed.method != "INVITE" {
        return Err(format!("Expected INVITE, got {}", parsed.method));
    }
    if parsed.header("X-OmniSIM-Slot") != Some("1") || parsed.header("X-OmniSIM-Gen") != Some("3") {
        return Err("SIP INVITE missing expected OmniSIM headers".to_string());
    }
    let incoming = bridge
        .from_sip(&parsed, 2_001)
        .ok_or_else(|| "SipBridge failed to parse INVITE back to Envelope".to_string())?;
    if incoming.msg_type != "call.incoming" || incoming.call_id.as_deref() != Some("selftest-sip-1")
    {
        return Err("SIP round-trip Envelope mismatch".to_string());
    }

    // 4. Reconnect backoff schedule (1s .. 16s cap)
    let b0 = ReconnectBackoff::delay_ms(0);
    let b1 = ReconnectBackoff::delay_ms(1);
    let b4 = ReconnectBackoff::delay_ms(4);
    let b99 = ReconnectBackoff::delay_ms(99);
    if (b0, b1, b4, b99) != (1_000, 2_000, 16_000, 16_000) {
        return Err(format!("Unexpected backoff schedule: ({b0}, {b1}, {b4}, {b99})"));
    }

    Ok(format!(
        "self-test OK (mode={}, sip_enabled={}, sip_listen={}, network_mode={}, lpac_bin={}, router=pin/validate/release, ble_chunks={}, sip=INVITE+SDP, backoff={}..{}ms)",
        mode.wire_name(),
        cfg.sip_enabled,
        cfg.sip_listen,
        cfg.network_mode.wire_name(),
        cfg.lpac_bin,
        chunks.len(),
        b0,
        b99
    ))
}

fn print_help() {
    println!(
        "omnisim-daemon {DAEMON_VERSION}\n\
         Usage: omnisim-daemon [OPTIONS]\n\n\
         Options:\n\
           --mode <vowlan|relay|sip|ble>                Active transport mode (default: vowlan)\n\
           --sip-enabled <true|false>                   Enable optional local SIP server (default: true)\n\
           --sip-listen <addr:port>                     Local SIP registrar listen address (default: 0.0.0.0:5060)\n\
           --api-listen <addr:port>                     HTTP/1.1 control API bind address (default: 127.0.0.1:8787)\n\
           --state-file <path>                          Persistent JSON state file (default: ./omnisim-state.json)\n\
           --network-mode <auto|wifi|cellular|hotspot>  Preferred routing policy (default: auto)\n\
           --lpac-bin <path>                            Path to external lpac binary (default: lpac)\n\
           --health                                     Print JSON health status for systemd/procd\n\
           --self-test                                  Verify omnisim-core router, BLE, SIP, and backoff\n\
           --version, -V                                Print daemon version\n\
           --help, -h                                   Show this help message"
    );
}

fn run_server(cfg: DaemonConfig) -> Result<(), String> {
    let summary = run_self_test(&cfg)?;
    let mut state = match DaemonState::load_from_file(&cfg.state_file) {
        Ok(Some(loaded)) => loaded,
        Ok(None) => {
            let mut initial = DaemonState::default();
            initial.mode = cfg.mode;
            initial.sip_enabled = cfg.sip_enabled;
            initial.network_mode = cfg.network_mode;
            initial.lpac_bin = cfg.lpac_bin.clone();
            initial
        }
        Err(e) => return Err(format!("failed to load {}: {e}", cfg.state_file.display())),
    };
    state.sip_listen = cfg.sip_listen.clone();

    let ctx = AppContext::new(state, cfg.state_file.clone());
    let server =
        HttpServer::bind(&cfg.api_listen, ctx).map_err(|e| format!("bind API failed: {e}"))?;
    let api_addr = server
        .local_addr()
        .map_err(|e| format!("read API addr failed: {e}"))?;

    let shutdown = Arc::new(AtomicBool::new(false));
    let sip_handle = if cfg.sip_enabled {
        let mut sip = UdpSipServer::bind(&cfg.sip_listen, true)
            .map_err(|e| format!("bind UDP SIP {} failed: {e}", cfg.sip_listen))?;
        let sip_addr = sip
            .local_addr()
            .map_err(|e| format!("read SIP addr failed: {e}"))?;
        let stop = Arc::clone(&shutdown);
        println!("omnisim-daemon UDP SIP registrar listening on {sip_addr}");
        Some(thread::spawn(move || {
            while !stop.load(Ordering::Relaxed) {
                let _ = sip.serve_one(unix_timestamp_ms());
            }
        }))
    } else {
        None
    };

    println!(
        "omnisim-daemon {DAEMON_VERSION} ready: api=http://{api_addr} mode={} sip_enabled={} state_file={}",
        cfg.mode.wire_name(),
        cfg.sip_enabled,
        cfg.state_file.display()
    );
    println!("{summary}");

    let res = server
        .serve(Arc::clone(&shutdown))
        .map_err(|e| format!("HTTP server error: {e}"));
    shutdown.store(true, Ordering::Relaxed);
    if let Some(h) = sip_handle {
        let _ = h.join();
    }
    res
}

fn main() -> ExitCode {
    let command = match parse_args(env::args().skip(1)) {
        Ok(cmd) => cmd,
        Err(err) => {
            eprintln!("error: {err}");
            return ExitCode::from(2);
        }
    };

    match command {
        Command::Version => {
            println!("omnisim-daemon {DAEMON_VERSION}");
            ExitCode::SUCCESS
        }
        Command::Help => {
            print_help();
            ExitCode::SUCCESS
        }
        Command::Health(cfg) => {
            let ok = run_self_test(&cfg).is_ok();
            println!("{}", format_health_json(&cfg, unix_timestamp_secs(), ok));
            if ok {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        Command::SelfTest(cfg) => match run_self_test(&cfg) {
            Ok(summary) => {
                println!("{summary}");
                ExitCode::SUCCESS
            }
            Err(err) => {
                eprintln!("self-test FAILED: {err}");
                ExitCode::FAILURE
            }
        },
        Command::Run(cfg) => match run_server(cfg) {
            Ok(()) => ExitCode::SUCCESS,
            Err(err) => {
                eprintln!("daemon error: {err}");
                ExitCode::FAILURE
            }
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::{TcpStream, UdpSocket};
    use std::time::Duration;

    fn http_request(addr: &str, method: &str, path: &str, body: &str) -> (u16, String) {
        let mut stream = TcpStream::connect(addr).expect("connect API");
        stream
            .set_read_timeout(Some(Duration::from_secs(3)))
            .unwrap();
        let req = format!(
            "{method} {path} HTTP/1.1\r\nHost: {addr}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        stream.write_all(req.as_bytes()).unwrap();
        let mut resp = String::new();
        stream.read_to_string(&mut resp).unwrap();
        let (head, resp_body) = resp.split_once("\r\n\r\n").unwrap_or((&resp, ""));
        let code: u16 = head
            .lines()
            .next()
            .unwrap_or("")
            .split_whitespace()
            .nth(1)
            .unwrap_or("0")
            .parse()
            .unwrap_or(0);
        (code, resp_body.to_string())
    }

    fn temp_state_path(name: &str) -> PathBuf {
        let mut p = env::temp_dir();
        p.push(format!(
            "omnisim-daemon-test-{name}-{}.json",
            unix_timestamp_ms()
        ));
        p
    }

    #[test]
    fn parses_cli_flags() {
        assert_eq!(parse_args(vec!["--version".into()]).unwrap(), Command::Version);
        assert_eq!(
            parse_args(vec![
                "--health".into(),
                "--sip-enabled".into(),
                "false".into(),
                "--sip-listen".into(),
                "192.168.43.1:5060".into(),
                "--api-listen".into(),
                "127.0.0.1:9001".into(),
                "--state-file".into(),
                "/tmp/test-state.json".into(),
                "--network-mode".into(),
                "wifi".into(),
                "--lpac-bin".into(),
                "/usr/local/bin/lpac".into(),
            ])
            .unwrap(),
            Command::Health(DaemonConfig {
                mode: TransportKind::VoWlan,
                sip_enabled: false,
                sip_listen: "192.168.43.1:5060".to_string(),
                network_mode: NetworkMode::Wifi,
                lpac_bin: "/usr/local/bin/lpac".to_string(),
                api_listen: "127.0.0.1:9001".to_string(),
                state_file: PathBuf::from("/tmp/test-state.json"),
            })
        );
        assert!(parse_args(vec!["--api-listen".into(), "".into()]).is_err());
        assert!(parse_args(vec!["--state-file".into(), "".into()]).is_err());
        assert!(parse_args(vec!["--sip-listen".into(), "".into()]).is_err());
        assert!(parse_args(vec!["--mode".into(), "invalid".into()]).is_err());
    }

    #[test]
    fn health_json_and_self_test() {
        let cfg = DaemonConfig::default();
        let json = format_health_json(&cfg, 1700000000, true);
        assert!(json.contains("\"status\":\"ok\""));
        assert!(json.contains("\"sip_listen\":\"0.0.0.0:5060\""));
        assert!(json.contains("\"api_listen\":\"127.0.0.1:8787\""));

        let summary = run_self_test(&cfg).expect("self-test should pass");
        assert!(summary.contains("sip_listen=0.0.0.0:5060"));
    }

    #[test]
    fn e2e_http_api_persistence_notifications_and_validation() {
        let state_path = temp_state_path("e2e-api");
        let _ = std::fs::remove_file(&state_path);

        let mut initial = DaemonState::default();
        initial.hotspot_password = "superSecretHotspotPass".to_string();
        initial.vpn_secret_token = Some("topSecretVpnToken".to_string());
        let ctx = AppContext::new(initial, state_path.clone());
        let server = HttpServer::bind("127.0.0.1:0", ctx).unwrap();
        let addr = server.local_addr().unwrap().to_string();
        let shutdown = Arc::new(AtomicBool::new(false));
        let stop = Arc::clone(&shutdown);
        let handle = thread::spawn(move || {
            let _ = server.serve(stop);
        });

        // 1. GET /healthz & GET /v1/state (must redact secrets)
        let (code, health) = http_request(&addr, "GET", "/healthz", "");
        assert_eq!(code, 200);
        assert!(health.contains("\"status\":\"ok\""));

        let (code, state_json) = http_request(&addr, "GET", "/v1/state", "");
        assert_eq!(code, 200);
        assert!(!state_json.contains("superSecretHotspotPass"));
        assert!(!state_json.contains("topSecretVpnToken"));
        assert!(state_json.contains("\"hotspot_password_set\":true"));
        assert!(state_json.contains("\"vpn_secret_set\":true"));

        // 2. POST /v1/pair/import persists to disk and reloads cleanly
        let uri = "omnisim://pair?host=100.64.0.9&port=8443&code=123456&role=sim_holder&device_id=ec20-home&pubkey_b64=abc%2B123%3D&token=secret_tok_99&expires_at_ms=1900000000000&sip_listen=0.0.0.0%3A5060";
        let (code, pair_resp) = http_request(
            &addr,
            "POST",
            "/v1/pair/import",
            &format!(r#"{{"uri":"{uri}"}}"#),
        );
        assert_eq!(code, 200, "pair import failed: {pair_resp}");
        assert!(pair_resp.contains("\"paired\":true"));
        assert!(!pair_resp.contains("secret_tok_99"));

        let reloaded = DaemonState::load_from_file(&state_path).unwrap().unwrap();
        assert_eq!(reloaded.paired_devices.len(), 1);
        assert_eq!(reloaded.paired_devices[0].device_id, "ec20-home");
        assert_eq!(reloaded.paired_devices[0].token, "secret_tok_99");

        // 3. Notifications: ingest -> reply routes back to source_device_id -> DELETE
        let ingest_body = r#"{"id":"n1","package_name":"com.tencent.mm","app_label":"WeChat","title":"Alice","text":"Ping","source_device_id":"pixel-9","can_reply":true,"reply_key":"rk-1"}"#;
        let (code, ingest_resp) = http_request(&addr, "POST", "/v1/notifications/ingest", ingest_body);
        assert_eq!(code, 200);
        assert!(ingest_resp.contains("\"accepted\":true"));

        let (code, reply_resp) = http_request(
            &addr,
            "POST",
            "/v1/notifications/reply",
            r#"{"id":"n1","text":"On my way","replier_device_id":"laptop-1"}"#,
        );
        assert_eq!(code, 200, "reply failed: {reply_resp}");
        assert!(reply_resp.contains("\"source_device_id\":\"pixel-9\""));
        assert!(reply_resp.contains("\"reply_key\":\"rk-1\""));

        let (code, del_resp) = http_request(&addr, "DELETE", "/v1/notifications/n1", "");
        assert_eq!(code, 200);
        assert!(del_resp.contains("\"dismissed\":true"));

        let (code, list_resp) = http_request(&addr, "GET", "/v1/notifications", "");
        assert_eq!(code, 200);
        assert!(list_resp.contains("\"notifications\":[]"));

        // 4. Network mode & hotspot config validation (rejects bad password)
        let (code, net_resp) =
            http_request(&addr, "POST", "/v1/network/mode", r#"{"mode":"hotspot"}"#);
        assert_eq!(code, 200);
        assert!(net_resp.contains("\"hotspot_ready\":true"));

        let (code, bad_hs) = http_request(
            &addr,
            "POST",
            "/v1/hotspot/config",
            r#"{"ssid":"TestAP","password":"short","upstream":"wifi_bridge"}"#,
        );
        assert_eq!(code, 400, "expected bad password rejection: {bad_hs}");

        let (code, ok_hs) = http_request(
            &addr,
            "POST",
            "/v1/hotspot/config",
            r#"{"ssid":"TestAP","password":"strongPassword123","upstream":"wifi_bridge"}"#,
        );
        assert_eq!(code, 200, "valid hotspot config failed: {ok_hs}");
        assert!(ok_hs.contains("\"hotspot_upstream\":\"wifi_bridge\""));

        shutdown.store(true, Ordering::Relaxed);
        let _ = handle.join();
        let _ = std::fs::remove_file(&state_path);
    }

    #[test]
    fn e2e_udp_sip_server_responds_200_ok_to_register() {
        let mut sip = UdpSipServer::bind("127.0.0.1:0", true).unwrap();
        let sip_addr = sip.local_addr().unwrap();
        let shutdown = Arc::new(AtomicBool::new(false));
        let stop = Arc::clone(&shutdown);
        let handle = thread::spawn(move || {
            while !stop.load(Ordering::Relaxed) {
                if let Ok(Some(_)) = sip.serve_one(10_000) {
                    break;
                }
            }
        });

        let client = UdpSocket::bind("127.0.0.1:0").unwrap();
        client
            .set_read_timeout(Some(Duration::from_secs(2)))
            .unwrap();
        let register = "REGISTER sip:omnisim.local SIP/2.0\r\n\
                        Via: SIP/2.0/UDP 127.0.0.1:5061;branch=z9hG4bK-test1\r\n\
                        From: <sip:phone1@omnisim.local>\r\n\
                        To: <sip:sim0@omnisim.local>\r\n\
                        Call-ID: reg-test-1\r\n\
                        CSeq: 1 REGISTER\r\n\
                        Contact: <sip:phone1@127.0.0.1:5061>\r\n\
                        Expires: 300\r\n\
                        Content-Length: 0\r\n\r\n";
        client.send_to(register.as_bytes(), sip_addr).unwrap();
        let mut buf = [0u8; 2048];
        let (n, _) = client.recv_from(&mut buf).unwrap();
        let resp = String::from_utf8_lossy(&buf[..n]);
        assert!(resp.starts_with("SIP/2.0 200 OK"), "unexpected SIP response: {resp}");

        shutdown.store(true, Ordering::Relaxed);
        let _ = handle.join();
    }
}
