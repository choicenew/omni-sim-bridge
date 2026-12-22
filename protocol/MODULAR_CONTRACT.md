# OmniSIM Bridge — Modular Integration Contract

This document defines the single canonical integration contract shared across all decoupled layers of OmniSIM Bridge.

## 1. Shared Core C-ABI (`shared-core/crates/omnisim-ffi/include/omnisim.h`)

The Rust core (`omnisim-core`) is exposed as a zero-dependency C-ABI via `omnisim-ffi` (`cdylib`, `rlib`, `staticlib`).

| Function | Signature | Return Codes / Semantics |
| --- | --- | --- |
| `omnisim_version` | `const char *omnisim_version(void)` | Null-terminated static version string. |
| `omnisim_backoff_ms` | `uint64_t omnisim_backoff_ms(uint32_t attempt)` | Exponential reconnect backoff in milliseconds (1s..16s). |
| `omnisim_router_new` | `RouterHandle *omnisim_router_new(void)` | Allocates a new `CallTransportRouter` handle. Free with `omnisim_router_free`. |
| `omnisim_router_pin` | `int32_t omnisim_router_pin(RouterHandle *handle, const char *call_id, uint32_t generation, const char *transport_wire, uint8_t sim_slot)` | `0` = pinned/ok, `-1` = conflict or invalid argument. |
| `omnisim_router_validate` | `int32_t omnisim_router_validate(const RouterHandle *handle, const char *call_id, uint32_t generation, const char *transport_wire)` | `1` = valid, `0` = rejected. |
| `omnisim_router_release` | `int32_t omnisim_router_release(RouterHandle *handle, const char *call_id)` | Releases the pin for `call_id`. |
| `omnisim_router_free` | `void omnisim_router_free(RouterHandle *handle)` | Frees the router handle (safe on null). |

Valid `transport_wire` values: `"ble"`, `"vowlan"`, `"relay"`, `"sip"`.

---

## 2. Flutter Platform Contract (`app-flutter/` — `MethodChannel('io.omnisim/bridge')`)

The Flutter UI talks exclusively to `OmniSimPlatform` (defaulting to `MockOmniSimPlatform` in dev/tests, or `MethodChannelOmniSimPlatform` in production).

### Methods

| Method | Arguments | Result |
| --- | --- | --- |
| `dial` | `{ "number": String, "simSlot": int, "transport": String }` | `bool` / `void` |
| `answer` | `{ "callId": String }` | `bool` / `void` |
| `hangup` | `{ "callId": String }` | `bool` / `void` |
| `setMuted` | `{ "callId": String, "muted": bool }` | `bool` / `void` |
| `sendDtmf` | `{ "callId": String, "digits": String }` | `bool` / `void` |
| `sendSms` | `{ "to": String, "body": String, "simSlot": int }` | `bool` / `void` |
| `setTransport` | `{ "transport": String }` | `bool` / `void` |
| `getCapabilities` | `{}` | Map of capability flags (below) |

### Capability Flags (`OmniSimCapabilities`)

- `supportsNativeCallKit`: `bool`
- `supportsShizukuAudio`: `bool`
- `supportsBle`: `bool`
- `supportsVoWlan`: `bool`
- `supportsRelay`: `bool`
- `supportsSip`: `bool`

### Transport Values

Canonical wire names: `"ble"`, `"vowlan"`, `"relay"`, `"sip"`.

---

## 3. Native Platform Adapters

### Android (`android/omni-bridge/OmniSimMethodChannel.kt`)

Thin Kotlin handler implementing `io.omnisim/bridge` and delegating to the real Tether Android modules:
- `android/core` — call signaling & transport state
- `android/core-android` — platform bindings
- `android/helper` — Shizuku `TYPE_TELEPHONY` audio bridge

### iOS (`ios/OmniSimBridge/OmniSimMethodChannel.swift`)

Thin Swift handler implementing `io.omnisim/bridge` via protocol `OmniSimCallKitHost`, delegating to the real native iOS CallKit integration:
- `ios/Tether/Calls/CallController.swift`
- `ios/Tether/Audio/CallAudio.swift`
- `ios/Tether/App/CallIntents.swift`

---

## 4. Relay Worker HTTP Contract (`relay-worker/src/index.js`)

Stateless Cloudflare Workers signaling & PushKit/APNs wake relay (zero runtime dependencies, KV optional with in-memory `Map` fallback).

| Route | Method | Request / Notes | Response |
| --- | --- | --- | --- |
| `/healthz` | `GET` | — | `200` `{ ok, service, version, transports, kvBound }` |
| `/v1/push/register` | `POST` | `{ deviceId, platform, pushToken?, bundleId? }` | `200` `{ ok, deviceId, platform, stored, storage }` or `400` |
| `/v1/call/pin` | `POST` | `{ callId, transport }` | `200` `{ ok, callId, transport, pinnedTransport, storage }`, `400`, or `409` on conflict |
| `/v1/call/pin/:callId` | `DELETE` | URL-encoded `callId` | `200` `{ ok, callId, unpinned: true }`, `400`, or `404` |
| `/v1/envelope` | `POST` | OmniSIM v1 envelope (`protocol/schema/envelope.json`) | `200` `{ accepted, id, callId, transport, pinnedTransport }`, `400`, or `409` on pin mismatch |
| `/v1/relay/push` | `POST` | `{ deviceId, callId?, type? }` | `200` PushKit/APNs `wakePayload` (no secrets or full tokens leaked), `400`, or `404` |
