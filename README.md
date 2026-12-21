# OmniSIM Bridge

**Unified, MIT-licensed cross-device SIM bridge for Android and iOS — supporting Bluetooth LE (E2EE), VoWLAN/Tailscale, Cloudflare Relay + PushKit, and standard SIP gateways.**

[中文说明](#-中文说明) · [Protocol](protocol/PROTOCOL.md) · [Kotlin Core](core-kotlin/) · [Android Agent](android-agent/) · [iOS Kit](ios-client/) · [Relay Worker](relay-worker/)

---

## Architecture

One unified Android SIM holder core with pluggable, per-call-pinned transports:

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
     Android Agent (Telecom + Dual-SIM SMS + Shizuku Audio Bridge)
```

### Key Design Principles
1. **100% MIT License** — Clean-room implementation inspired by open patterns across Tether (MIT), MahoGSM/Madoka (MIT), and modern cross-device relay designs.
2. **Per-call transport pinning** — Each call selects a transport (`BLE`, `VOWLAN`, `RELAY`, or `SIP`) at setup and stays pinned for the lifetime of that `callId` + `generation` to prevent mid-call drift.
3. **End-to-end encryption** — QR-code pairing exchanges P-256 public keys and a short-lived token; sessions derive AES-256-GCM keys via ECDH + HKDF-SHA256.
4. **Standard SIP interoperability** — Built-in `SipBridge` maps OmniSIM call/SMS events directly to SIP `INVITE`, `BYE`, `CANCEL`, `INFO` (DTMF), and `MESSAGE` (SMS).

---

## Repository Layout

| Path | Description |
| --- | --- |
| `protocol/` | Wire protocol spec (`PROTOCOL.md`) and JSON schema (`envelope.json`) |
| `core-kotlin/` | Pure Kotlin/JVM 17 SDK: protocol models, E2EE crypto, transport router, SIP bridge |
| `android-agent/` | Android SIM holder scaffold: Telecom, dual-SIM SMS forwarder, Shizuku audio bridge |
| `ios-client/` | Swift 5.9+ SPM package (`OmniSimKit`): CryptoKit E2EE, CallKit, PushKit relay |
| `relay-worker/` | Cloudflare Workers Relay (TypeScript) for signaling, device registry & APNs push |

---

## 中文说明

**OmniSIM Bridge** 是一个完全 **MIT 开源** 的跨设备 SIM 卡桥接方案，整合了以下全部能力：

- **近场直连（BLE）**：端到端加密（P-256 + AES-256-GCM），无需服务器、无需蓝牙配对。
- **局域网 / 热点 / Tailscale 直连（VoWLAN / TLS）**：低延迟高清音频传输。
- **远程与后台唤醒（Cloudflare Relay + PushKit）**：解决 iOS 后台被杀导致漏接来电的问题。
- **标准 SIP 支持**：内置 `SipBridge` 适配层，可直接对接 PBX、软电话和标准 SIP 客户端。
- **Android 统一音频桥**：基于 Shizuku `UserService` 与 `TYPE_TELEPHONY` 的双向通话音频抽象。

### 快速验证
```bash
# Relay Worker TypeScript type-check (if dependencies installed)
cd relay-worker && npm run check

# Initialize Kotlin/Gradle build on a machine with Gradle + JDK 17+
cd core-kotlin && gradle test
```

---

## License

[MIT](LICENSE)
