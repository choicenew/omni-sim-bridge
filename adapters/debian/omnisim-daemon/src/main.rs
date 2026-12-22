use std::env;
use std::process::ExitCode;
use std::time::{SystemTime, UNIX_EPOCH};

use omnisim_core::ble::{chunk_frame, BleChannel, BleReassembler, DEFAULT_ATT_MTU};
use omnisim_core::protocol::{CallTransportRouter, Envelope, TransportKind};
use omnisim_core::sip::{SipBridge, SipMessage};
use omnisim_core::transport::ReconnectBackoff;

const DAEMON_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Clone, PartialEq, Eq)]
enum Command {
    Version,
    Health { mode: TransportKind },
    SelfTest { mode: TransportKind },
    Run { mode: TransportKind },
    Help,
}

fn parse_args<I>(args: I) -> Result<Command, String>
where
    I: IntoIterator<Item = String>,
{
    let mut mode = TransportKind::VoWlan;
    let mut action: Option<&str> = None;

    let mut iter = args.into_iter();
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--version" | "-V" => action = Some("version"),
            "--health" => action = Some("health"),
            "--self-test" => action = Some("self-test"),
            "--help" | "-h" => action = Some("help"),
            "--mode" => {
                let value = iter
                    .next()
                    .ok_or_else(|| "Missing value for --mode (expected vowlan|relay|sip|ble)".to_string())?;
                mode = TransportKind::from_wire(&value.to_ascii_lowercase())?;
            }
            other if other.starts_with("--mode=") => {
                let value = &other["--mode=".len()..];
                mode = TransportKind::from_wire(&value.to_ascii_lowercase())?;
            }
            unknown => {
                return Err(format!("Unknown argument: {unknown}"));
            }
        }
    }

    Ok(match action {
        Some("version") => Command::Version,
        Some("health") => Command::Health { mode },
        Some("self-test") => Command::SelfTest { mode },
        Some("help") => Command::Help,
        _ => Command::Run { mode },
    })
}

fn unix_timestamp_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn format_health_json(mode: TransportKind, ts_secs: u64, self_test_ok: bool) -> String {
    let status = if self_test_ok { "ok" } else { "degraded" };
    format!(
        "{{\"status\":\"{status}\",\"service\":\"omnisim-daemon\",\"version\":\"{DAEMON_VERSION}\",\"mode\":\"{}\",\"timestamp\":{ts_secs},\"core_self_test\":{self_test_ok}}}",
        mode.wire_name()
    )
}

fn run_self_test(mode: TransportKind) -> Result<String, String> {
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
        "self-test OK (mode={}, router=pin/validate/release, ble_chunks={}, sip=INVITE+SDP, backoff={}..{}ms)",
        mode.wire_name(),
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
           --mode <vowlan|relay|sip|ble>   Active transport mode (default: vowlan)\n\
           --health                        Print JSON health status for systemd/procd\n\
           --self-test                     Verify omnisim-core router, BLE, SIP, and backoff\n\
           --version, -V                   Print daemon version\n\
           --help, -h                      Show this help message"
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
        Command::Health { mode } => {
            let ok = run_self_test(mode).is_ok();
            println!("{}", format_health_json(mode, unix_timestamp_secs(), ok));
            if ok {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        Command::SelfTest { mode } => match run_self_test(mode) {
            Ok(summary) => {
                println!("{summary}");
                ExitCode::SUCCESS
            }
            Err(err) => {
                eprintln!("self-test FAILED: {err}");
                ExitCode::FAILURE
            }
        },
        Command::Run { mode } => {
            match run_self_test(mode) {
                Ok(summary) => {
                    println!("omnisim-daemon {DAEMON_VERSION} starting in mode={}", mode.wire_name());
                    println!("{summary}");
                    println!(
                        "ready: listening loop stub active (configure systemd/procd with --mode {})",
                        mode.wire_name()
                    );
                    ExitCode::SUCCESS
                }
                Err(err) => {
                    eprintln!("startup check failed: {err}");
                    ExitCode::FAILURE
                }
            }
        }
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
            Command::Health { mode: TransportKind::Sip }
        );
        assert_eq!(
            parse_args(vec!["--self-test".into(), "--mode=ble".into()]).unwrap(),
            Command::SelfTest { mode: TransportKind::Ble }
        );
        assert_eq!(
            parse_args(vec!["--mode".into(), "relay".into()]).unwrap(),
            Command::Run { mode: TransportKind::Relay }
        );
        assert!(parse_args(vec!["--mode".into(), "invalid".into()]).is_err());
        assert!(parse_args(vec!["--bogus".into()]).is_err());
    }

    #[test]
    fn health_json_contains_expected_fields() {
        let json = format_health_json(TransportKind::VoWlan, 1700000000, true);
        assert!(json.contains("\"status\":\"ok\""));
        assert!(json.contains("\"mode\":\"vowlan\""));
        assert!(json.contains("\"core_self_test\":true"));
        assert!(json.contains("\"timestamp\":1700000000"));
    }

    #[test]
    fn self_test_passes_all_modes() {
        for mode in [
            TransportKind::VoWlan,
            TransportKind::Relay,
            TransportKind::Sip,
            TransportKind::Ble,
        ] {
            assert!(run_self_test(mode).is_ok(), "self-test failed for {mode:?}");
        }
    }
}
