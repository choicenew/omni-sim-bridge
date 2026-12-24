# OmniSIM Bridge — Desktop Flutter Client (`app-flutter/`)

> **License:** OmniSIM Bridge Source-Available Noncommercial License (All Rights Reserved — `choicenew`). Zero external Dart/Flutter package dependencies — pure Flutter SDK + `dart:io` + `dart:convert`.

`app-flutter/` is the cross-platform desktop UI for OmniSIM Bridge with generated runner scaffolding for:

- **Windows** (`windows/`)
- **macOS** (`macos/`)
- **Linux** (`linux/`)

## Honest Runtime Status

- **Live Daemon Mode:** `HttpOmniSimPlatform` (`lib/services/http_omnisim_platform.dart`) connects directly to a running [`omnisim-daemon`](../adapters/debian/omnisim-daemon/) HTTP/1.1 API (default `http://127.0.0.1:8787`) via the **Link → Daemon Server Connection** card (**Connect / Sync**).
- **Offline / Demo Default:** On launch before connecting to a live daemon, the UI defaults to `MockOmniSimPlatform` with realistic demo state (`OmniSimBridgeState.demo()`) so every tab and guard can be inspected immediately without hardware.
- **Native Call/Audio Bridge:** Native mobile features (CallKit, Shizuku audio, BLE E2EE) ship in the native Android/iOS apps under `android/` and `ios/`. When `HttpOmniSimPlatform` invokes call/SMS routes (`POST /v1/calls/*`, `POST /v1/sms/send`) against a control-only daemon build that returns `404`, it degrades gracefully while keeping platform events emitted.

## Tab → Daemon Endpoint Map

| Tab | UI Capabilities | Mapped `omnisim-daemon` Endpoint(s) |
| :--- | :--- | :--- |
| **Keypad** | SIM 1 / SIM 2 selector, transport picker, dialpad, **inactive-SIM outbound hard-block** (`SIM 2` inactive by default in demo) | `POST /v1/calls/dial` (graceful `404` fallback on control-only daemon builds) |
| **Messages** | SMS inbox, dynamic EN/ZH/FA OTP extraction & copy chip, multi-node dedup badge, **Cross-Device Notifications** with inline **Quick Reply** | `GET /v1/notifications`, `POST /v1/notifications/reply`, `POST /v1/sms/send` |
| **Recents** | Call history with missed-call badges, SIM slot & transport labels, one-tap callback | Local state + `POST /v1/calls/dial` |
| **Contacts** | Searchable directory with preferred SIM slot & one-tap call | Local state + `POST /v1/calls/dial` |
| **Link** | **Daemon Server Connection**, **Network Routing Control** (`Auto` / `Wi-Fi` / `Cellular` / `Hotspot`), **Local SIP & Multi-Device Ring** (optional SIP, listen address `0.0.0.0:5060`, **Hotspot Upstream** `Cellular` / `Wi-Fi Bridge` / `Auto`, **SIP Server Location**), **VPN Controller** (`Clash / mihomo`, `V2Ray / Xray`, `Custom WebUI`), **Notification Forwarding**, **VoWLAN / Tailscale Pairing** (`DeviceRole`, paste/import/copy `omnisim://pair?...`), **Multi-node Mesh / Relay**, **eSIM / Debian / OpenWrt (`lpac`)**, **SIP Trunk Summary**, **Keep-Alive & Diagnostics (PhoneLink Parity)** (4-item OEM checklist, inactive-SIM toggle, **Test Lock-Screen Call (5s)**) | `GET /healthz`, `GET /v1/state`, `POST /v1/pair/import`, `POST /v1/network/mode`, `POST /v1/sip/config`, `POST /v1/hotspot/config`, `POST /v1/vpn/config` |

## Test & Build Commands

```bash
cd app-flutter

# Run all widget, model, OTP, pairing URI, and live loopback HTTP server tests
flutter test

# Build release desktop apps (run on the matching host OS)
flutter build linux --release
flutter build macos --release
flutter build windows --release
```

> **Note:** On Flutter 3.47+, `flutter analyze` may emit informational deprecation notices for `package:flutter/material.dart` (kept intentionally to stay zero-external-dependency). Running `flutter test` is the primary verification gate.
