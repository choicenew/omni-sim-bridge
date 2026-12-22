# OmniSIM Bridge

**Unified, MIT-licensed cross-device SIM bridge for Android and iOS — combining the real runnable Tether (v1.3.8) Android/iOS apps with VoWLAN/Tailscale, Cloudflare Relay + PushKit, and standard SIP gateways.**

[中文说明](#-中文说明) · [Architecture](docs/ARCHITECTURE.md) · [Modular Contract](protocol/MODULAR_CONTRACT.md) · [Build & Install](docs/BUILD_AND_INSTALL.md) · [Integration](docs/INTEGRATION.md) · [SIP Guide](docs/SIP.md) · [Compatibility](docs/COMPATIBILITY.md) · [Protocol](protocol/PROTOCOL.md)

---

## Architecture

One unified Android SIM holder with pluggable, per-call-pinned transports:

```text
iPhone / iPad / Apple Watch / SIP Phone / PBX
   ├── BLE GATT (E2EE: P-256 ECDH + AES-256-GCM, Opus)   ← close range, no server
   ├── VoWLAN / Tailscale / TLS Direct (PCM / Opus)       ← LAN & hotspot
   ├── Cloudflare Workers Relay + PushKit / APNs          ← remote & background wake
   └── SIP / SDP Gateway (REGISTER / INVITE / MESSAGE)    ← standard PBX & VoIP apps
                     │
                     ▼
        OmniSIM Core (unified envelope + CallTransportPinning)
                     │
                     ▼
   Android Holder (Tether Android App + Shizuku Helper / OmniSIM Agent)
```

### Key Features
- **Runnable apps included** — Full Tether (`1.3.8`, MIT) Android (`android/`) and iOS (`ios/`) projects ready to build and install.
- **100% MIT License** — Clean-room extensions inspired by Tether (MIT), Madoka/`gsm2sip-client-android` (MIT), and open relay/VoWLAN designs (see [`NOTICE`](NOTICE)).
- **Per-call transport pinning** — Each call selects a transport (`BLE`, `VOWLAN`, `RELAY`, or `SIP`) at setup and stays pinned for that `callId` + `generation`.
- **End-to-end encryption** — QR-code pairing exchanges P-256 public keys; sessions derive AES-256-GCM keys via ECDH + HKDF-SHA256.
- **Standard SIP interoperability** — Built-in `SipBridge` / `SipAdapter` maps calls, DTMF, and dual-SIM SMS to SIP `INVITE`, `BYE`, `CANCEL`, `INFO`, and `MESSAGE`.

---

## Repository Layout

| Path | Description |
| --- | --- |
| `android/` | Runnable Tether Android Gradle project (`app`, `client`, `core`, `core-android`, `helper`) |
| `ios/` | Runnable Tether iOS Xcode project (`Tether.xcodeproj`, native CallKit in `Tether/Calls/CallController.swift`, `Tether/Audio/CallAudio.swift`, `Tether/App/CallIntents.swift`, `TetherCore`, tests) |
| `tools/` | Upstream helper scripts & utilities |
| `Package.swift` | Root Swift Package manifest |
| `TETHER_VERSION` | Integrated Tether version (`1.3.8`) |
| `shared-core/` | Modular Rust workspace (`omnisim-core`): protocol, BLE framing, SIP bridge, reconnect backoff |
| `app-flutter/` | Unified cross-platform Flutter UI (Keypad, Messages, Recents, Contacts, Link) |
| `protocol/` | Wire protocol spec (`PROTOCOL.md`) and JSON schema (`envelope.json`) |
| `core-kotlin/` | Pure Kotlin/JVM 17 SDK: `SessionCrypto`, `CallTransportRouter`, `BleFraming`, `VowlanFraming`, `SipBridge` |
| `android-agent/` | OmniSIM Android agent extensions: `OmniTelecomService`, `ShizukuAudioBridge`, `SmsForwarder`, `SipGatewayAdapter` |
| `ios-client/` | Swift 5.9+ SPM package (`OmniSimKit`): CryptoKit E2EE, `CallKitManager`, `PushKitRelay`, `SipAdapter` |
| `relay-worker/` | Cloudflare Workers Relay (ES modules, zero runtime deps) for signaling, pinning & PushKit wake |
| `docs/` | Integration, SIP/SDP, compatibility, and build/install guides |

---

## Quick Start (One-Command Builds)

```bash
# 1. Validate protocol schema & run Relay Worker checks/tests
jq empty protocol/schema/envelope.json && (cd relay-worker && npm run check && npm test)

# 2. Build Android Debug APK (requires JDK 17 + Android SDK)
cd android && ./gradlew :app:assembleDebug

# 3. Build / test iOS app (macOS + Xcode required)
cd ios && xcodebuild -project Tether.xcodeproj -scheme Tether -destination 'generic/platform=iOS' build
```

See [`docs/BUILD_AND_INSTALL.md`](docs/BUILD_AND_INSTALL.md) for full APK, Shizuku helper, iOS IPA (Xcode / AltStore / SideStore), Cloudflare Relay, and SIP gateway instructions.

---

## 中文说明

**OmniSIM Bridge** 是一个完全 **MIT 开源** 的跨设备 SIM 卡桥接方案，已整合可运行的 **Tether（v1.3.8）Android / iOS 应用**，并扩展了 VoWLAN/Tailscale、Cloudflare Relay + PushKit 后台唤醒与标准 SIP 网关模块。

- **开箱即用的客户端**：`android/` 与 `ios/` 包含完整的 Android Gradle 工程与 iOS Xcode 工程。
- **近场直连（BLE）**：端到端加密（P-256 + AES-256-GCM），无需服务器、无需蓝牙配对。
- **局域网 / 热点 / Tailscale 直连（VoWLAN / TLS）**：低延迟高清音频传输。
- **远程与后台唤醒（Cloudflare Relay + PushKit）**：解决 iOS 后台被杀导致漏接来电的问题。
- **标准 SIP 支持**：内置 `SipBridge` / `SipAdapter` 适配层，可直接对接 Asterisk / FreeSWITCH / 软电话。

### 快速构建命令
```bash
# 校验协议 Schema 并运行 Relay Worker 测试
jq empty protocol/schema/envelope.json && (cd relay-worker && npm run check && npm test)

# 构建 Android Debug APK（需要 JDK 17 + Android SDK）
cd android && ./gradlew :app:assembleDebug

# 构建 iOS 应用（需要 macOS + Xcode）
cd ios && xcodebuild -project Tether.xcodeproj -scheme Tether -destination 'generic/platform=iOS' build
```

详细安装步骤（含 Shizuku Helper、AltStore / SideStore 侧载、Cloudflare 部署与 SIP 配置）请查看 [`docs/BUILD_AND_INSTALL.md`](docs/BUILD_AND_INSTALL.md)。

---

## Sponsorship / 赞助上架

If you find OmniSIM Bridge useful and would like to help bring official signed builds to the **Apple App Store** and **Google Play**, sponsorship for developer account fees and store publishing is warmly welcomed via GitHub Issues or contacting the author (`choicenew`).

如果你觉得这个项目有用，欢迎赞助支持 **Apple Developer / Google Play 开发者账号及官方上架费用**（可通过 GitHub Issue 联系作者 `choicenew`）。

---

## License

**Source-Available, Noncommercial — All Rights Reserved (`choicenew`)**. See [`LICENSE`](LICENSE) for full terms. Commercial use, redistribution, and app store publishing are reserved exclusively for the author unless written permission is granted.

**保留所有权 · 仅限非商用**：详见 [`LICENSE`](LICENSE)。商业使用、商业分发及应用商店上架权利仅保留给作者本人（`choicenew`）。

Third-party open-source components (such as MIT-licensed upstream code) remain under their own original licenses; see [`NOTICE`](NOTICE).
