// OmniSIM Bridge Source-Available Noncommercial License
// Copyright (c) 2026 choicenew. All rights reserved.
// Noncommercial use only. Commercial rights reserved exclusively to choicenew.
// See LICENSE in the repository root for full terms.

use std::env;
use std::process::ExitCode;
use std::time::{SystemTime, UNIX_EPOCH};

use omnisim_core::ble::{chunk_frame, BleChannel, BleReassembler, DEFAULT_ATT_MTU};
use omnisim_core::protocol::{CallTransportRouter, Envelope, TransportKind};
use omnisim_core::sip::{SipBridge, SipMessage};
use omnisim_core::transport::ReconnectBackoff;

const DAEMON_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum NetworkMode {
    Auto,
    Wifi,
    Cellular,
    Hotspot,
}

impl NetworkMode {
    fn wire_name(&self) -> &'static str {
        match self {
            NetworkMode::Auto => "auto",
            NetworkMode::Wifi => "wifi",
            NetworkMode::Cellular => "cellular",
            NetworkMode::Hotspot => "hotspot",
        }
    }

    fn from_wire(value: &str) -> Result<Self, String> {
        match value {
            "auto" => Ok(NetworkMode::Auto),
            "wifi" => Ok(NetworkMode::Wifi),
            "cellular" => Ok(NetworkMode::Cellular),
            "hotspot" => Ok(NetworkMode::Hotspot),
            other => Err(format!(
                "Unknown --network-mode: {other} (expected auto|wifi|cellular|hotspot)"
            )),
        }
    }

    fn hotspot_ready(&self) -> bool {
        matches!(self, NetworkMode::Auto | NetworkMode::Hotspot)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct DaemonConfig {
    mode: TransportKind,
    sip_enabled: bool,
    sip_listen: String,
    network_mode: NetworkMode,
    lpac_bin: String,
}

impl Default for DaemonConfig {
    fn default() -> Self {
        Self {
            mode: TransportKind::VoWlan,
            sip_enabled: true,
            sip_listen: "0.0.0.0:5060".to_string(),
            network_mode: NetworkMode::Auto,
            lpac_bin: "lpac".to_string(),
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

fn unix_timestamp_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn json_escape(input: &str) -> String {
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

fn format_health_json(cfg: &DaemonConfig, ts_secs: u64, self_test_ok: bool) -> String {
    let status = if self_test_ok { "ok" } else { "degraded" };
    let hotspot_ready = cfg.network_mode.hotspot_ready();
    let sip_listen = json_escape(&cfg.sip_listen);
    let lpac_bin = json_escape(&cfg.lpac_bin);
    format!(
        "{{\"status\":\"{status}\",\"service\":\"omnisim-daemon\",\"version\":\"{DAEMON_VERSION}\",\"mode\":\"{}\",\"sip_enabled\":{},\"sip_listen\":\"{sip_listen}\",\"network_mode\":\"{}\",\"hotspot_ready\":{hotspot_ready},\"lpac_bin\":\"{lpac_bin}\",\"timestamp\":{ts_secs},\"core_self_test\":{self_test_ok}}}",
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
    if assembled.payload != payload || assembled.channel != BleChannel::Control || assembled.message_id != 42 {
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
    if incoming.msg_type != "call.incoming" || incoming.call_id.as_deref() != Some("selftest-sip-1") {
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
           --network-mode <auto|wifi|cellular|hotspot>  Preferred routing policy (default: auto)\n\
           --lpac-bin <path>                            Path to external lpac binary (default: lpac)\n\
           --health                                     Print JSON health status for systemd/procd\n\
           --self-test                                  Verify omnisim-core router, BLE, SIP, and backoff\n\
           --version, -V                                Print daemon version\n\
           --help, -h                                   Show this help message"
    );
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
        Command::Run(cfg) => match run_self_test(&cfg) {
            Ok(summary) => {
                println!(
                    "omnisim-daemon {DAEMON_VERSION} starting in mode={} sip_enabled={} sip_listen={} network_mode={} lpac_bin={}",
                    cfg.mode.wire_name(),
                    cfg.sip_enabled,
                    cfg.sip_listen,
                    cfg.network_mode.wire_name(),
                    cfg.lpac_bin
                );
                println!("{summary}");
                println!(
                    "ready: listening loop stub active (configure systemd/procd with --mode {})",
                    cfg.mode.wire_name()
                );
                ExitCode::SUCCESS
            }
            Err(err) => {
                eprintln!("startup check failed: {err}");
                ExitCode::FAILURE
            }
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_cli_flags() {
        assert_eq!(parse_args(vec!["--version".into()]).unwrap(), Command::Version);
        assert_eq!(
            parse_args(vec!["--health".into(), "--mode".into(), "sip".into()]).unwrap(),
            Command::Health(DaemonConfig {
                mode: TransportKind::Sip,
                ..DaemonConfig::default()
            })
        );
        assert_eq!(
            parse_args(vec![
                "--health".into(),
                "--sip-enabled".into(),
                "false".into(),
                "--sip-listen".into(),
                "192.168.43.1:5060".into(),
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
            })
        );
        assert_eq!(
            parse_args(vec![
                "--self-test".into(),
                "--mode=ble".into(),
                "--sip-enabled=false".into(),
                "--sip-listen=127.0.0.1:5060".into(),
                "--network-mode=hotspot".into(),
                "--lpac-bin=/opt/lpac".into(),
            ])
            .unwrap(),
            Command::SelfTest(DaemonConfig {
                mode: TransportKind::Ble,
                sip_enabled: false,
                sip_listen: "127.0.0.1:5060".to_string(),
                network_mode: NetworkMode::Hotspot,
                lpac_bin: "/opt/lpac".to_string(),
            })
        );
        assert_eq!(
            parse_args(vec!["--mode".into(), "relay".into(), "--network-mode".into(), "cellular".into()]).unwrap(),
            Command::Run(DaemonConfig {
                mode: TransportKind::Relay,
                network_mode: NetworkMode::Cellular,
                ..DaemonConfig::default()
            })
        );
        assert!(parse_args(vec!["--mode".into(), "invalid".into()]).is_err());
        assert!(parse_args(vec!["--sip-enabled".into(), "maybe".into()]).is_err());
        assert!(parse_args(vec!["--sip-listen".into(), "".into()]).is_err());
        assert!(parse_args(vec!["--network-mode".into(), "bluetooth".into()]).is_err());
        assert!(parse_args(vec!["--lpac-bin".into(), "".into()]).is_err());
        assert!(parse_args(vec!["--bogus".into()]).is_err());
    }

    #[test]
    fn health_json_contains_expected_fields() {
        let cfg = DaemonConfig::default();
        let json = format_health_json(&cfg, 1700000000, true);
        assert!(json.contains("\"status\":\"ok\""));
        assert!(json.contains("\"mode\":\"vowlan\""));
        assert!(json.contains("\"sip_enabled\":true"));
        assert!(json.contains("\"sip_listen\":\"0.0.0.0:5060\""));
        assert!(json.contains("\"network_mode\":\"auto\""));
        assert!(json.contains("\"hotspot_ready\":true"));
        assert!(json.contains("\"lpac_bin\":\"lpac\""));
        assert!(json.contains("\"core_self_test\":true"));
        assert!(json.contains("\"timestamp\":1700000000"));

        let wifi_cfg = DaemonConfig {
            mode: TransportKind::VoWlan,
            sip_enabled: false,
            sip_listen: "192.168.43.1:5060".to_string(),
            network_mode: NetworkMode::Wifi,
            lpac_bin: "/usr/local/bin/lpac".to_string(),
        };
        let wifi_json = format_health_json(&wifi_cfg, 1700000001, true);
        assert!(wifi_json.contains("\"sip_enabled\":false"));
        assert!(wifi_json.contains("\"sip_listen\":\"192.168.43.1:5060\""));
        assert!(wifi_json.contains("\"network_mode\":\"wifi\""));
        assert!(wifi_json.contains("\"hotspot_ready\":false"));
        assert!(wifi_json.contains("\"lpac_bin\":\"/usr/local/bin/lpac\""));

        let cell_cfg = DaemonConfig {
            mode: TransportKind::Relay,
            sip_enabled: false,
            sip_listen: "0.0.0.0:5060".to_string(),
            network_mode: NetworkMode::Cellular,
            lpac_bin: "lpac".to_string(),
        };
        let cell_json = format_health_json(&cell_cfg, 1700000002, true);
        assert!(cell_json.contains("\"network_mode\":\"cellular\""));
        assert!(cell_json.contains("\"hotspot_ready\":false"));

        let hotspot_cfg = DaemonConfig {
            mode: TransportKind::VoWlan,
            sip_enabled: true,
            sip_listen: "192.168.43.1:5060".to_string(),
            network_mode: NetworkMode::Hotspot,
            lpac_bin: "/opt/lpac".to_string(),
        };
        let hotspot_json = format_health_json(&hotspot_cfg, 1700000003, true);
        assert!(hotspot_json.contains("\"sip_listen\":\"192.168.43.1:5060\""));
        assert!(hotspot_json.contains("\"network_mode\":\"hotspot\""));
        assert!(hotspot_json.contains("\"hotspot_ready\":true"));
        assert!(hotspot_json.contains("\"lpac_bin\":\"/opt/lpac\""));
    }

    #[test]
    fn self_test_passes_all_modes() {
        for mode in [
            TransportKind::VoWlan,
            TransportKind::Relay,
            TransportKind::Sip,
            TransportKind::Ble,
        ] {
            let cfg = DaemonConfig {
                mode,
                ..DaemonConfig::default()
            };
            let summary = run_self_test(&cfg).expect("self-test should pass");
            assert!(summary.contains("sip_listen=0.0.0.0:5060"));
        }
    }
}
