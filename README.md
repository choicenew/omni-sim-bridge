# OmniSIM Bridge

[![CI](https://github.com/choicenew/omni-sim-bridge/actions/workflows/ci.yml/badge.svg)](https://github.com/choicenew/omni-sim-bridge/actions/workflows/ci.yml)
[![Releases](https://img.shields.io/github/v/release/choicenew/omni-sim-bridge?include_prereleases&label=releases)](https://github.com/choicenew/omni-sim-bridge/releases)
![Platforms](https://img.shields.io/badge/platforms-iOS%20%7C%20Android%20%7C%20macOS%20%7C%20Linux%20%7C%20Windows-blue)
[![License](https://img.shields.io/badge/license-Noncommercial%20All%20Rights%20Reserved-red)](LICENSE)

**Source-available cross-device SIM bridge across iOS, Android, macOS, Linux/Debian/OpenWrt, and Windows — unifying runnable Tether (v1.3.8) apps with VoWLAN/Tailscale, Cloudflare Relay + PushKit, optional local SIP parallel ringing, eSIM (`lpac`), and VoWiFi/modem adapters.**

[中文说明](#-中文说明) · [Downloads](#-downloads--安装包下载) · [Feature Matrix](#-feature-matrix) · [Architecture](docs/ARCHITECTURE.md) · [Local SIP & eSIM](docs/LOCAL_SIP_AND_ESIM.md) · [Reference Matrix](docs/REFERENCE_INTEGRATION_MATRIX.md) · [Build & Install](docs/BUILD_AND_INSTALL.md)

---

## Downloads / 安装包下载

Prebuilt artifacts are published automatically on [GitHub Releases](https://github.com/choicenew/omni-sim-bridge/releases) via `.github/workflows/release.yml`:

| Platform | Artifact | Install Notes |
| --- | --- | --- |
| **Android** | `OmniSIM-Android-debug.apk` | Sideload directly; pair Shizuku for call-audio capture/injection. |
| **iOS** | `OmniSIM-iOS-unsigned.ipa` | Sideload with **AltStore**, **SideStore**, or **Sideloadly** (unsigned). |
| **Linux / Debian / OpenWrt (x86_64)** | `OmniSIM-linux-x86_64.tar.gz` | Contains `omnisim-daemon` CLI binary + `libomnisim_ffi.so` C-ABI library. |
| **macOS** | `OmniSIM-macos-libomnisim_ffi.dylib` | Rust C-ABI library (`shared-core/crates/omnisim-ffi`) for desktop/Swift linking. |
| **Windows** | `OmniSIM-windows-omnisim_ffi.dll` | Rust C-ABI library (`shared-core/crates/omnisim-ffi`) for desktop linking. |

---

## Architecture

One unified SIM holder (Android phone or Linux/Debian/OpenWrt modem node) with pluggable, per-call-pinned transports:

```text
iPhone / iPad / Apple Watch / Android / Desktop / SIP Phone / PBX
   ├── BLE GATT (E2EE: P-256 ECDH + AES-256-GCM, Opus)   ← close range, no server
   ├── VoWLAN / Tailscale / TLS Direct (PCM / Opus)       ← LAN & secondary Wi-Fi hotspot
   ├── Cloudflare Workers Relay + PushKit / APNs          ← remote & background wake
   └── Optional Local SIP / Trunk (xphone 0.6.0 / SDP)    ← multi-device parallel ring & PBX
                     │
                     ▼
   OmniSIM Shared Core (Rust workspace + C-ABI FFI + Flutter UI)
                     │
                     ▼
   SIM Holder (Android Tether + Shizuku  |  Debian EC20 / OpenStick / OpenWrt + lpac)
```

---

## Feature Matrix

Status key: **Ready** (implemented & unit-tested), **In-Progress** (core/UI/adapter implemented; live native/OS wiring pending).

| Capability | Status | Where It Lives |
| --- | --- | --- |
| **Cross-device Calls** (CallKit + Shizuku audio bridge + BLE E2EE) | **Ready** (Tether v1.3.8 base) | `android/`, `ios/Tether/Calls/`, `core-kotlin/Crypto.kt` |
| **Optional Local SIP + Multi-Device Parallel Ringing** (cancel-on-first-answer) | **Ready** (Core & UI) / **In-Progress** (live socket wiring) | `shared-core/crates/omnisim-sip-server/`, `shared-core/crates/omnisim-media/` (`xphone 0.6.0`), `app-flutter/` |
| **Network Routing & Secondary Wi-Fi Hotspot Sharing** (`auto` / `wifi_only` / `cellular_only` / `hotspot_lan`, `HotspotUpstream`, primary Wi-Fi credential sync & remote hotspot password update) | **Ready** (Core & UI) / **In-Progress** (OS Wi-Fi API hooks) | `shared-core/crates/omnisim-vowlan/src/wifi_sync.rs`, `shared-core/crates/omnisim-sip-server/`, `app-flutter/` |
| **SMS / OTP Extraction (EN/ZH/FA) & Notification Forwarding** | **Ready** (Core, UI & Android Listener) | `shared-core/crates/omnisim-sms/`, `shared-core/crates/omnisim-notify/`, `android/omni-bridge/OmniNotificationListenerService.kt`, `app-flutter/` |
| **eSIM / `lpac` CLI & ModemManager** (`SystemLpacRunner`, `SystemModemRunner`) | **Ready** (Command/Parser/Runners) / **In-Progress** (end-to-end daemon API) | `shared-core/crates/omnisim-esim/`, `shared-core/crates/omnisim-modem/`, `adapters/debian/` |
| **VoWiFi & VoHive Node Model** (`ipsec-parser 0.7.0`, 3GPP ePDG FQDN, IKEv2/EAP-AKA state machine) | **In-Progress** (Parser & state machine ready) | `shared-core/crates/omnisim-vowifi/`, `docs/LOCAL_SIP_AND_ESIM.md` |
| **Device VPN WebUI / REST Controller** (`Clash / mihomo`, `V2Ray / Xray / v2rayA`, custom WebUI) | **Ready** (Model & UI) / **In-Progress** (live controller calls) | `shared-core/crates/omnisim-vpn/`, `app-flutter/` |
| **Cloud Relay & Background Wake** (Cloudflare Workers, call pinning, PushKit payload) | **Ready** (MVP, 11/11 tests) | `relay-worker/src/index.js`, `ios-client/Sources/OmniSimKit/PushKitRelay.swift` |

---

## Repository Layout

| Path | Description |
| --- | --- |
| `android/` | Runnable Tether Android Gradle project (`app`, `client`, `core`, `core-android`, `helper`) + `omni-bridge/` (`OmniSimMethodChannel.kt`, `OmniNotificationListenerService.kt`) |
| `ios/` | Runnable Tether iOS Xcode project (`Tether.xcodeproj`, CallKit, `TetherCore`) + `OmniSimBridge/` |
| `shared-core/` | Rust workspace: `omnisim-core`, `omnisim-ffi`, `omnisim-vowlan`, `omnisim-sms`, `omnisim-modem`, `omnisim-sip-server`, `omnisim-esim`, `omnisim-vowifi` (`ipsec-parser 0.7.0`), `omnisim-media` (`xphone 0.6.0`), `omnisim-vpn`, `omnisim-notify` |
| `adapters/debian/` | Headless Linux/Debian/OpenStick/OpenWrt `omnisim-daemon`, `systemd` unit, OpenWrt `procd` init script, DDNS hook |
| `app-flutter/` | Unified cross-platform Flutter UI (`Keypad`, `Messages`, `Recents`, `Contacts`, `Link`) |
| `relay-worker/` | Cloudflare Workers Relay (ES modules, zero runtime deps) |
| `core-kotlin/` | Pure Kotlin/JVM 17 protocol/crypto/framing/SIP SDK |
| `android-agent/` | Android agent service outlines (`OmniTelecomService`, `ShizukuAudioBridge`, `SmsForwarder`, `SipGatewayAdapter`) |
| `ios-client/` | Swift 5.9+ SPM package (`OmniSimKit`) |
| `protocol/` | Wire protocol spec (`PROTOCOL.md`), `MODULAR_CONTRACT.md`, and JSON schema (`envelope.json`) |
| `docs/` | Architecture, local SIP & eSIM, reference integration matrix, SIP/SDP, compatibility, and build/install guides |

---

## Quick Verification

```bash
# 1. Rust workspace (core, FFI, VoWLAN, SMS, SIP, eSIM, VoWiFi, xphone media, VPN, notify)
cd shared-core && cargo test --workspace

# 2. Relay worker + protocol JSON schema
jq empty protocol/schema/envelope.json && (cd relay-worker && npm run check && npm test)

# 3. Flutter UI tests
cd app-flutter && flutter test

# 4. Android Debug APK (requires JDK 17 + Android SDK)
cd android && ./gradlew :app:assembleDebug
```

See [`docs/BUILD_AND_INSTALL.md`](docs/BUILD_AND_INSTALL.md) for full Shizuku, AltStore/SideStore, Debian/OpenWrt, Cloudflare Relay, and SIP setup instructions.

---

## 中文说明

**OmniSIM Bridge** 是一款**保留所有权 · 仅限非商用**的跨设备 SIM 卡桥接方案，覆盖 **iOS / Android / macOS / Linux (Debian/OpenWrt) / Windows**，整合可运行的 **Tether (v1.3.8)** 客户端与 VoWLAN/Tailscale、Cloudflare Relay + PushKit、可选本地 SIP 多设备并行振铃、eSIM (`lpac`)、热点 Wi-Fi 二次分享、通知转发及 VoWiFi/VPN 适配层。

### 快速下载
前往 [GitHub Releases](https://github.com/choicenew/omni-sim-bridge/releases) 下载对应平台安装包：
- **Android**：`OmniSIM-Android-debug.apk`（配合 Shizuku 启用通话音频采集/注入）
- **iOS**：`OmniSIM-iOS-unsigned.ipa`（通过 AltStore / SideStore / Sideloadly 侧载）
- **Linux / Debian / OpenWrt**：`OmniSIM-linux-x86_64.tar.gz`（含 `omnisim-daemon` 与 `libomnisim_ffi.so`）
- **macOS / Windows**：`OmniSIM-macos-libomnisim_ffi.dylib` / `OmniSIM-windows-omnisim_ffi.dll`

### 核心能力与状态
- **跨设备通话（Ready）**：CallKit + Shizuku 音频桥接 + BLE 端到端加密（P-256 + AES-256-GCM）。
- **可选本地 SIP 与多设备并行振铃（核心与 UI Ready）**：`omnisim-sip-server` 支持开关控制、先接听取消其他设备，并已集成真实 `xphone 0.6.0` 媒体库（`omnisim-media`）。
- **网络路由与热点 Wi-Fi 二次分享（核心与 UI Ready）**：支持 `Auto / Wi-Fi / Cellular / Hotspot` 切换、`HotspotUpstream`（蜂窝/Wi-Fi 桥接/自动）、主 Wi-Fi 凭证同步与远程修改热点密码。
- **短信验证码与通知转发（Ready）**：支持中/英/波斯语 OTP 提取，以及原生 Android `NotificationListenerService` 通知转发与跨设备清除同步。
- **eSIM / `lpac` 与 ModemManager（Runner Ready）**：外部 `lpac` CLI（`SystemLpacRunner`）与 `mmcli`/`qmicli`（`SystemModemRunner`）子进程封装。
- **VoWiFi 与 VoHive（In-Progress）**：已集成真实 `ipsec-parser 0.7.0`，支持 3GPP ePDG FQDN 与 IKEv2/EAP-AKA 状态机。
- **设备 VPN 控制器（模型与 UI Ready）**：支持 `Clash / mihomo`、`V2Ray / Xray / v2rayA` 与自定义 WebUI。
- **云端中继（Ready MVP）**：Cloudflare Workers（`relay-worker/`）提供信令校验、通话路径锁定与 PushKit 唤醒载荷。

---

## Sponsorship / 赞助上架

If you find OmniSIM Bridge useful and would like to help bring official signed builds to the **Apple App Store** and **Google Play**, sponsorship for developer account fees and store publishing is warmly welcomed via GitHub Issues or contacting the author (`choicenew`).

如果你觉得这个项目有用，欢迎赞助支持 **Apple Developer / Google Play 开发者账号及官方上架费用**（可通过 GitHub Issue 联系作者 `choicenew`）。

---

## License

**Source-Available, Noncommercial — All Rights Reserved (`choicenew`)**. See [`LICENSE`](LICENSE) for full terms. Commercial use, redistribution, and app store publishing are reserved exclusively for the author unless written permission is granted.

**保留所有权 · 仅限非商用**：详见 [`LICENSE`](LICENSE)。商业使用、商业分发及应用商店上架权利仅保留给作者本人（`choicenew`）。

Third-party open-source components (such as MIT-licensed upstream code listed in [`NOTICE`](NOTICE)) remain under their own original licenses.
