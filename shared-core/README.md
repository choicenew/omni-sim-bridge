# OmniSIM Bridge — Shared Rust Core (`shared-core/`)

> **License:** OmniSIM Bridge Source-Available Noncommercial License (All Rights Reserved — `choicenew`). Upstream crate dependencies retain their respective licenses (see [`../NOTICE`](../NOTICE)).

The `shared-core/` Cargo workspace contains 12 modular Rust crates that provide the protocol state machines, pairing/permission rules, SIM/call safety guards, local SIP registrar, notification hub, eSIM/modem command builders, VPN/VoWiFi helpers, and C FFI bindings used across OmniSIM Bridge.

## Workspace Crates

| Crate | Purpose | External Crates | Wired into `omnisim-daemon`? | Unit Tests |
| :--- | :--- | :--- | :---: | :---: |
| `omnisim-core` | Transport router pinning, BLE chunking/reassembly, SIP INVITE formatting, backoff, `pairing` URI (`omnisim://pair?...`) & `DeviceRole` rules, `sim_guard`, `call_audio_gate` | None | Yes | 16 |
| `omnisim-ffi` | C ABI dynamic/static library (`libomnisim_ffi.{so,dylib,dll}`) exposing `omnisim-core` to mobile/desktop hosts | None (path: `omnisim-core`) | No (FFI library) | 2 |
| `omnisim-vowlan` | Direct Wi-Fi / LAN / Tailscale discovery, Wi-Fi credential sync, and `HotspotUpstream` (`cellular` / `wifi_bridge` / `auto`) validation | None | Yes | 10 |
| `omnisim-sms` | SMS envelope helpers and multi-language OTP extraction utilities | None | No | 4 |
| `omnisim-modem` | `ModemManager` / `qmicli` abstraction and `SystemModemRunner` external CLI wrapper | None | No | 6 |
| `omnisim-sip-server` | Optional local SIP registrar, multi-device `REGISTER` table, parallel `INVITE` forking, cancel-on-first-answer, `NetworkMode` routing, and `UdpSipServer` | None (path: `omnisim-core`) | Yes | 5 |
| `omnisim-esim` | `lpac` CLI command builder, JSON profile parser, `EsimManager`, and `SystemLpacRunner` subprocess adapter | None | Yes | 5 |
| `omnisim-vpn` | Device VPN controller helpers (Clash/mihomo, V2Ray/Xray, custom WebUI) and `execute_vpn_request` | None | Yes | 4 |
| `omnisim-vowifi` | 3GPP ePDG FQDN derivation, IKEv2/EAP-AKA state machine, and real RFC 7296 packet parsing | `ipsec-parser = "0.7.0"` | No | 6 |
| `omnisim-media` | SIP/RTP media integration wrapper and audio codec mapping (`PCMU` / `PCMA` / `Opus`) | `xphone = "0.6.0"` (path: `omnisim-core`) | No | 3 |
| `omnisim-notify` | `AppNotification`, allow/block filter & redaction, `NotificationDeduplicator`, and `NotificationHub` inline reply routing | None | Yes | 4 |
| `omnisim-clipboard` | Cross-device clipboard payload sync and safety helpers | None | No | 2 |

**Total:** 12 crates · 67 unit tests · 2 external crates (`ipsec-parser 0.7.0`, `xphone 0.6.0`).

> The standalone server binary [`../adapters/debian/omnisim-daemon/`](../adapters/debian/omnisim-daemon/) directly imports the 6 crates marked **Yes** above as path dependencies with zero external crates.

## Build & Test Commands

```bash
cd shared-core

# Run all 12 workspace crate tests
cargo test --workspace

# Build all workspace crates
cargo build --workspace

# Build the release C FFI library (libomnisim_ffi.{so,dylib,dll})
cargo build --release -p omnisim-ffi
```

## Notes

- Crates marked with external binaries (`omnisim-esim` → `lpac`, `omnisim-modem` → `mmcli`/`qmicli`, `omnisim-vpn` → local Clash/V2Ray REST API) build and test cleanly offline using mockable runner traits; real hardware actions require those binaries/services on the host device.
- See [`../adapters/README.md`](../adapters/README.md) for how `omnisim-daemon` exposes these crates over HTTP/1.1 (`:8787`) and UDP SIP (`:5060`).
