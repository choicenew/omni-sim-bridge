# OmniSIM Bridge

[![CI](https://github.com/choicenew/omni-sim-bridge/actions/workflows/ci.yml/badge.svg)](https://github.com/choicenew/omni-sim-bridge/actions/workflows/ci.yml)
[![Releases](https://img.shields.io/github/v/release/choicenew/omni-sim-bridge?include_prereleases&label=releases)](https://github.com/choicenew/omni-sim-bridge/releases)
![Platforms](https://img.shields.io/badge/platforms-iOS%20%7C%20Android%20%7C%20macOS%20%7C%20Linux%20%7C%20Windows%20%7C%20OpenWrt-blue)
[![License](https://img.shields.io/badge/license-Noncommercial%20All%20Rights%20Reserved-red)](LICENSE)

**English** · **[简体中文](docs/README.zh-CN.md)** · **[Quick Start](docs/QUICK_START.md)**

Use your SIM phone's calls, SMS/OTP, notifications, hotspot, and eSIM from your iPhone, desktop, or home router — over BLE, LAN/Hotspot, optional local SIP, or a self-hosted daemon.

---

## Download (Pick Your Role)

| Asset | Role |
| --- | --- |
| [`OmniSIM-Android-Host.apk`](https://github.com/choicenew/omni-sim-bridge/releases) | Android **SIM Holder (`sim_holder`)** — install on the phone holding the SIM |
| [`OmniSIM-Android-Client.apk`](https://github.com/choicenew/omni-sim-bridge/releases) | Android **Primary (`primary`) / Client** — install on your daily Android phone |
| [`OmniSIM-iOS-unsigned.ipa`](https://github.com/choicenew/omni-sim-bridge/releases) | iOS **Primary / Client** — sideload via SideStore / AltStore / Sideloadly |
| [`OmniSIM-Desktop-Windows-x64.zip`](https://github.com/choicenew/omni-sim-bridge/releases) | Windows desktop app |
| [`OmniSIM-Desktop-macOS.zip`](https://github.com/choicenew/omni-sim-bridge/releases) | macOS desktop app |
| [`OmniSIM-Desktop-Linux-x86_64.tar.gz`](https://github.com/choicenew/omni-sim-bridge/releases) | Linux desktop app |
| [`OmniSIM-openwrt-x86_64-musl.tar.gz`](https://github.com/choicenew/omni-sim-bridge/releases) | OpenWrt static `musl` daemon (`procd` + UCI) |
| [`OmniSIM-linux-x86_64.tar.gz`](https://github.com/choicenew/omni-sim-bridge/releases) | Debian / Linux `omnisim-daemon` + `libomnisim_ffi.so` |

---

## What Works Today vs. In Integration

| Area | Status | Notes |
| --- | --- | --- |
| **Android + iOS BLE Calling & SMS** | **Ready** | Native `android/` + `ios/` apps: CallKit, dual-SIM SMS/OTP, Shizuku call audio, contacts, USSD, hotspot/VPN switches |
| **Android Keep-Alive, Watchdog & Hangup Reset** | **Compiled in APK** | `OemKeepAlive`, `KeepAliveWatchdogJob` (15m), `ExitReasonDiagnostics`, `AudioModeGuard.resetAfterCall()` |
| **Android Notification Quick Reply (`RemoteInput`)** | **Compiled in APK** | `OmniNotificationListenerService` + `OmniSimPairing` (`omnisim://pair?...`) |
| **Self-Hosted Daemon (Docker / Debian / OpenWrt)** | **Ready** | HTTP API (`:8787`), UDP SIP (`:5060`), persistent `state.json`, optional `coturn` (`--profile webrtc`) |
| **Desktop App (Windows / macOS / Linux)** | **Preview** | Connects to `omnisim-daemon` over HTTP; defaults to mock state when offline |
| **Shared Rust Core (12 Crates)** | **Ready** | `omnisim-core`, `omnisim-ffi`, `omnisim-esim` (`EsimPool` + `lpac`), `omnisim-media` (`xphone 0.6.0`), `omnisim-vowifi` (`ipsec-parser 0.7.0`), `omnisim-vpn`, `omnisim-notify`, `omnisim-clipboard` |

---

## Documentation

- **Quick Start (Roles, Sideload, Pairing)**: [`docs/QUICK_START.md`](docs/QUICK_START.md)
- **Android Mainline & Modules**: [`android/OMNISIM_MODULES.md`](android/OMNISIM_MODULES.md)
- **Server / Debian / OpenWrt / Docker / coturn**: [`adapters/README.md`](adapters/README.md)
- **Shared Rust Core (12 Crates)**: [`shared-core/README.md`](shared-core/README.md)
- **Desktop Flutter App**: [`app-flutter/README.md`](app-flutter/README.md)
- **Canonical Contract**: [`protocol/MODULAR_CONTRACT.md`](protocol/MODULAR_CONTRACT.md)
- **SIP / SDP Guide**: [`docs/SIP.md`](docs/SIP.md)
- **Local SIP & eSIM (`lpac`)**: [`docs/LOCAL_SIP_AND_ESIM.md`](docs/LOCAL_SIP_AND_ESIM.md)
- **Device Compatibility**: [`docs/COMPATIBILITY.md`](docs/COMPATIBILITY.md)
- **Reference Audit**: [`docs/REFERENCE_INTEGRATION_MATRIX.md`](docs/REFERENCE_INTEGRATION_MATRIX.md)
- **Next-Stage Repos**: [`docs/NEXT_STAGE_REPOS.md`](docs/NEXT_STAGE_REPOS.md)

---

## Sponsorship

Help bring official signed builds to the **Apple App Store** and **Google Play** via GitHub Issues or contacting `choicenew`.

## License

**Source-Available, Noncommercial — All Rights Reserved (`choicenew`)**. See [`LICENSE`](LICENSE). Third-party upstream components retain their original licenses; see [`NOTICE`](NOTICE).
