# OmniSIM Bridge Integration Guide

This document explains how **OmniSIM Bridge** unifies concepts from open-source SIM-bridging projects into a single **source-available, noncommercial** architecture (all original rights reserved to `choicenew`).

## 1. License Hygiene

OmniSIM Bridge original code is distributed under the [OmniSIM Bridge Source-Available Noncommercial License](../LICENSE) (all commercial rights reserved to `choicenew`). Third-party components retain their original licenses as listed in `NOTICE`.

- **Tether (MIT)** — Inspiration for BLE GATT direct-link patterns, QR-code pairing flows, E2EE session establishment (P-256 ECDH + HKDF-SHA256 + AES-256-GCM), and iOS CallKit / Live Activities ergonomics.
- **Madoka / `gsm2sip-client-android` (MIT)** — Inspiration for Android Telecom integration, dual-SIM slot handling, Shizuku `UserService` call-audio interception (`TYPE_TELEPHONY`), and SIP/SDP gateway semantics.
- **Clean-room VoWLAN / Remote Relay designs** — Independently specified wire protocol (`protocol/PROTOCOL.md`), length-prefixed TCP/TLS framing with HMAC-SHA256 authentication, and a zero-dependency Cloudflare Workers relay (`relay-worker/`) for signaling and PushKit/APNs wake notifications.

> **Important:** No noncommercial or restrictively licensed code (including any noncommercial AirSIM code) is copied or vendored anywhere in this repository. All source files, schemas, and specifications are original implementations authored under the OmniSIM Bridge Source-Available Noncommercial License.

## 2. Architecture Overview

All transports share one logical control envelope (`protocol/schema/envelope.json`) and a single per-call transport pinning state machine (`CallTransportRouter`).

| Layer | Repository Path | Responsibility |
| --- | --- | --- |
| Wire Protocol | `protocol/` | Envelope schema v1, nonce layout, codec table, SIP mapping |
| Shared Core | `core-kotlin/` | `SessionCrypto`, `CallTransportRouter`, `BleFraming`, `VowlanFraming`, `SipBridge` |
| Android Holder | `android-agent/` | `OmniTelecomService`, `ShizukuAudioBridge`, `SmsForwarder`, `SipGatewayAdapter` |
| iOS Client | `ios-client/` | `OmniSimKit` (CryptoKit E2EE, `CallKitManager`, `PushKitRelay`, `SipAdapter`) |
| Remote Relay | `relay-worker/` | Cloudflare Workers signaling, device registry, call pinning, PushKit payload builder |

## 3. Integrating the Four Transports

### 3.1 BLE Direct (`ble`)
- **Best for:** Close-range phone-to-phone pairing without Wi-Fi or servers.
- **Framing:** `BleFraming` chunks and reassembles envelopes and Opus/G.711 audio frames to fit the negotiated ATT MTU.
- **Security:** Session keys are derived from the QR-exchanged P-256 public keys via ECDH + HKDF-SHA256, protecting every frame with AES-256-GCM (`senderSalt[4] || counter[8]` nonce).

### 3.2 VoWLAN / Tailscale Direct (`vowlan`)
- **Best for:** LAN, mobile hotspot, or WireGuard/Tailscale mesh with low-latency audio.
- **Framing:** `VowlanFraming` wraps payloads in length-prefixed TCP/TLS frames authenticated with HMAC-SHA256.
- **Audio:** PCM16 or Opus (20 ms frames, 16 kHz default).

### 3.3 Cloudflare Relay + PushKit (`relay`)
- **Best for:** Remote access over cellular networks and waking iOS apps suspended or terminated in the background.
- **Flow:**
  1. iOS registers its VoIP push token via `POST /v1/push/register`.
  2. Incoming call events sent to `POST /v1/envelope` verify `callId` + `generation` transport pinning.
  3. Android triggers `POST /v1/relay/push` to build a PushKit/APNs wake payload for the target `deviceId`.
  4. On iOS wake, `CallKitManager.reportIncomingCall` presents the native call UI immediately before the media session finishes establishing.

### 3.4 Standard SIP / SDP (`sip`)
- **Best for:** Integrating OmniSIM with Asterisk, FreeSWITCH, IP-PBXs, and standard VoIP softphones.
- **Bridge:** `core-kotlin` (`SipBridge`) and `ios-client` (`SipAdapter`) translate OmniSIM control envelopes to and from SIP `REGISTER`, `INVITE`, `200 OK`, `BYE`, `CANCEL`, `INFO` (DTMF), and `MESSAGE` (SMS).
- See [`SIP.md`](SIP.md) for configuration examples and custom dual-SIM headers.

## 4. Per-Call Transport Pinning

To prevent mid-call audio glitches and split-brain signaling:
1. When a call begins (`call.dial` or `call.incoming`), `CallTransportRouter` pins `(callId, generation)` to one transport (`ble` | `vowlan` | `relay` | `sip`).
2. Subsequent frames for that `callId` from a different transport or stale `generation` are rejected.
3. Transient drops (≤ 3 s) may reconnect only on the same `(callId, generation)` tuple.
