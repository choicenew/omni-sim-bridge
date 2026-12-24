# OmniSIM Bridge

[![CI](https://github.com/choicenew/omni-sim-bridge/actions/workflows/ci.yml/badge.svg)](https://github.com/choicenew/omni-sim-bridge/actions/workflows/ci.yml)
[![Releases](https://img.shields.io/github/v/release/choicenew/omni-sim-bridge?include_prereleases&label=releases)](https://github.com/choicenew/omni-sim-bridge/releases)
![Platforms](https://img.shields.io/badge/platforms-iOS%20%7C%20Android%20%7C%20macOS%20%7C%20Linux%20%7C%20Windows%20%7C%20OpenWrt-blue)
[![License](https://img.shields.io/badge/license-Noncommercial%20All%20Rights%20Reserved-red)](LICENSE)

**Use your SIM phone's calls, SMS/OTP, notifications, hotspot, and eSIM from your iPhone, desktop, or home server — over BLE, LAN/Hotspot, optional local SIP, or a self-hosted daemon.**

**把闲置手机或 4G 设备的通话、短信/验证码、通知、热点与 eSIM 桥接到 iPhone、桌面端和自建服务器（支持 BLE、局域网/热点、可选本地 SIP 与自托管守护进程）。**

[中文说明](#-中文说明) · **[快速上手 (QUICK START)](docs/QUICK_START.md)** · [Choose Your Mainline](#-choose-your-mainline) · [3-Step Quick Start](#-3-step-quick-start) · [Known Limits](#-exact-known-limits) · [Docs](#-documentation-index)

> **新手请先看 [`docs/QUICK_START.md`](docs/QUICK_START.md)** — 3 分钟分清主端/副端/从端、选对安装包并完成配对。

---

## Choose Your Mainline

Pick the track that matches your setup today:

| Mainline | Directory / Artifact | Status | What You Get |
| --- | --- | --- | --- |
| **Android + iOS Native Apps** *(Install & Use Today)* | `android/` + `ios/`<br>`OmniSIM-Android-Host.apk`（副端/卡机）<br>`OmniSIM-Android-Client.apk`（安卓主端）<br>`OmniSIM-iOS-unsigned.ipa`（iOS 主端/从端） | **Ready** | BLE E2EE (P-256 + AES-256-GCM), iOS CallKit, SMS/OTP, Shizuku call audio, contacts, USSD, hotspot/VPN switches, OEM keep-alive watchdog. Built on upstream Tether v1.3.8. |
| **Self-Hosted Daemon** *(Debian / OpenWrt / Docker)* | `adapters/debian/omnisim-daemon` (`OmniSIM-linux-x86_64.tar.gz`)<br>`adapters/openwrt/` (`OmniSIM-openwrt-x86_64-musl.tar.gz`)<br>`deploy/docker-compose.yml` | **Ready** | Live HTTP/1.1 API (`:8787`), UDP SIP (`:5060`), persistent `state.json`, `systemd` & OpenWrt `procd`/UCI integration. |
| **Desktop App** *(Windows / macOS / Linux)* | `app-flutter/`<br>`OmniSIM-Desktop-Windows-x64.zip`<br>`OmniSIM-Desktop-macOS.zip`<br>`OmniSIM-Desktop-Linux-x86_64.tar.gz` | **Preview** | Unified 5-tab UI (`Keypad`, `Messages`, `Recents`, `Contacts`, `Link`) that connects to `omnisim-daemon` over HTTP. **Honest note:** offline default falls back to demo mock state until connected to a running daemon. |
| **Shared Rust Core Libraries** | `shared-core/` | **Ready** | 12 modular crates (core/FFI, VoWLAN, SMS/OTP, modem, SIP server, eSIM/`lpac`, VPN, VoWiFi, `xphone` media, notifications, clipboard) — see [`shared-core/README.md`](shared-core/README.md). |
| **Optional Cloud Relay** | `relay-worker/` | **MVP** | Zero-dependency Cloudflare Workers relay for signaling, per-call transport pinning, and PushKit/APNs wake payloads. |

Prebuilt downloads are published on [GitHub Releases](https://github.com/choicenew/omni-sim-bridge/releases):

| Release Asset | Role / Target |
| --- | --- |
| `OmniSIM-Android-Host.apk` | Android **副端 / 卡机 (`sim_holder`)** — install on the phone holding the SIM |
| `OmniSIM-Android-Client.apk` | Android **主端 (`primary`) / 从端 (`client`)** — install on your daily Android phone |
| `OmniSIM-iOS-unsigned.ipa` | iOS **主端 / 从端** — sideload via AltStore / SideStore / Sideloadly |
| `OmniSIM-Desktop-Windows-x64.zip` | Windows desktop client |
| `OmniSIM-Desktop-macOS.zip` | macOS desktop client |
| `OmniSIM-Desktop-Linux-x86_64.tar.gz` | Linux desktop client |
| `OmniSIM-openwrt-x86_64-musl.tar.gz` | OpenWrt static `musl` daemon package (`procd` + UCI) |
| `OmniSIM-linux-x86_64.tar.gz` | Debian / Linux `omnisim-daemon` + `libomnisim_ffi.so` |

---

## 3-Step Quick Start

### Mobile (Android Holder + iPhone or Android Primary)

1. **Download**: Grab `OmniSIM-Android-Host.apk` (for SIM holder) and `OmniSIM-iOS-unsigned.ipa` or `OmniSIM-Android-Client.apk` (for primary phone) from [Releases](https://github.com/choicenew/omni-sim-bridge/releases).
2. **Install**: Sideload `OmniSIM-Android-Host.apk` on your Android SIM holder (enable Shizuku for call-audio capture/injection, or run `scripts/activate-host.sh`). On iOS, sideload `OmniSIM-iOS-unsigned.ipa` using **AltStore**, **SideStore**, or **Sideloadly**.
3. **Pair**: Open both apps and scan the QR code (or paste `omnisim://pair?...`) to establish an encrypted BLE link.

### Server / Home Node (Docker Compose)

1. **Start the daemon**:
   ```bash
   docker compose -f deploy/docker-compose.yml up -d
   ```
2. **Verify health**:
   ```bash
   curl http://127.0.0.1:8787/healthz
   ```
3. **Connect**: Point `app-flutter/` (or your LAN client) to `http://<server-ip>:8787` and UDP SIP port `5060` if you enable optional local SIP.

---

## Exact Known Limits

- **Free iOS sideloading** (AltStore / SideStore / Sideloadly): background wake works over **BLE** only — **PushKit VoIP wake does not work when the app is force-killed** without a paid Apple Developer account and PushKit entitlement.
- **CarPlay messaging**: requires a paid Apple CarPlay entitlement not included in unsigned builds.
- **External binaries / services required for hardware features**: eSIM management requires the external `lpac` CLI; Linux cellular modem control requires `mmcli` / `qmicli`; device VPN control requires an external **Clash / mihomo**, **V2Ray / Xray**, or compatible WebUI REST API.
- **Desktop Flutter app (`app-flutter/`)**: defaults to local demo mock state when no `omnisim-daemon` endpoint is connected.

---

## Documentation Index

- **Android Mainline & Wired Modules**: [`android/OMNISIM_MODULES.md`](android/OMNISIM_MODULES.md)
- **Server / Debian / OpenWrt / Docker**: [`adapters/README.md`](adapters/README.md)
- **Shared Rust Core (12 Crates)**: [`shared-core/README.md`](shared-core/README.md)
- **Desktop Flutter App**: [`app-flutter/README.md`](app-flutter/README.md)
- **Modular Contract (FFI / MethodChannel / HTTP)**: [`protocol/MODULAR_CONTRACT.md`](protocol/MODULAR_CONTRACT.md)
- **Build & Install Guide**: [`docs/BUILD_AND_INSTALL.md`](docs/BUILD_AND_INSTALL.md)
- **Device & OS Compatibility**: [`docs/COMPATIBILITY.md`](docs/COMPATIBILITY.md)
- **SIP / SDP Gateway Guide**: [`docs/SIP.md`](docs/SIP.md)
- **Local SIP Registrar & eSIM (`lpac`)**: [`docs/LOCAL_SIP_AND_ESIM.md`](docs/LOCAL_SIP_AND_ESIM.md)
- **Reference Integration Matrix**: [`docs/REFERENCE_INTEGRATION_MATRIX.md`](docs/REFERENCE_INTEGRATION_MATRIX.md)
- **Next-Stage Cloneable Repos**: [`docs/NEXT_STAGE_REPOS.md`](docs/NEXT_STAGE_REPOS.md)

---

## 中文说明

- **Android + iOS 原生应用（立即可用）**：从 [Releases](https://github.com/choicenew/omni-sim-bridge/releases) 下载 `OmniSIM-Android-debug.apk` 与 `OmniSIM-iOS-unsigned.ipa`（AltStore / SideStore / Sideloadly 侧载）。Android 端配合 Shizuku 或 `scripts/activate-host.sh` 启用通话音频、通知转发与保活守护。
- **自托管守护进程（Debian / OpenWrt / Docker）**：运行 `docker compose -f deploy/docker-compose.yml up -d`，默认提供 HTTP/1.1 API（`:8787`）、UDP SIP（`:5060`）与 `state.json` 持久化。
- **桌面端（Windows / macOS / Linux）**：`app-flutter/` 默认处于离线演示 Mock 状态，连接运行中的 `omnisim-daemon` 后切换为真实数据。
- **共享 Rust 核心（12 个 Crate）**：详见 [`shared-core/README.md`](shared-core/README.md)。
- **已知限制**：免费侧载 iOS 仅支持 BLE 后台唤醒（强杀进程后无 PushKit 推送）；CarPlay 消息需付费苹果权限；eSIM / 蜂窝模块 / VPN 控制需外部 `lpac`、`mmcli`/`qmicli` 与 Clash/V2Ray 服务。

---

## Sponsorship / 赞助上架

If you find OmniSIM Bridge useful and would like to help bring official signed builds to the **Apple App Store** and **Google Play**, sponsorship for developer account fees and store publishing is warmly welcomed via GitHub Issues or contacting the author (`choicenew`).

如果你觉得这个项目有用，欢迎赞助支持 **Apple Developer / Google Play 开发者账号及官方上架费用**（可通过 GitHub Issue 联系作者 `choicenew`）。

---

## License

**Source-Available, Noncommercial — All Rights Reserved (`choicenew`)**. See [`LICENSE`](LICENSE) for full terms. Commercial use, redistribution, and app store publishing are reserved exclusively for the author unless written permission is granted.

**保留所有权 · 仅限非商用**：详见 [`LICENSE`](LICENSE)。商业使用、商业分发及应用商店上架权利仅保留给作者本人（`choicenew`）。

Third-party open-source components (such as upstream `amirwmr/tether`) remain under their respective original licenses; see [`NOTICE`](NOTICE).
