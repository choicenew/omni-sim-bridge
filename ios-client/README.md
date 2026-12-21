# OmniSimKit (iOS Client)

Swift 5.9+ Swift Package providing the OmniSIM protocol, E2E encryption, CallKit UI integration, PushKit VoIP relay registration, and SIP message mapping.

## Modules

- `Protocol.swift`: `TransportKind`, `Envelope`, `PinnedCall`, and `CallTransportRouter` for strict single-transport pinning per call generation.
- `Crypto.swift`: CryptoKit P-256 ECDH + HKDF-SHA256 + AES-256-GCM session channel matching `core-kotlin/Crypto.kt` (`12-byte nonce = 4-byte salt + 8-byte BE counter`, followed by ciphertext + 16-byte tag).
- `CallKitManager.swift`: Native `CXProvider` / `CXCallController` wrapper (`reportIncomingCall`, `startCall`, `endCall`, `mute`, `sendDTMF`, `setAudioRoute`). Guarded with `#if canImport(CallKit)` so the package compiles on Linux/macOS too.
- `PushKitRelay.swift`: `PushRegistrationRequest`, `PushWakePayload`, and `PushKitRelayClient` targeting `POST /v1/push/register` on `relay-worker`.
- `SipAdapter.swift`: Bidirectional mapping between OmniSIM `Envelope`s and SIP messages (`INVITE`, `BYE`, `CANCEL`, `INFO`, `MESSAGE`) matching `core-kotlin/SipBridge.kt`.

## Integration Guide

### 1. CallKit

Initialize a single `CallKitManager` instance at app launch and assign its `delegate` to forward user actions (`answer`, `end`, `mute`, `DTMF`) over the pinned `CallTransportRouter` transport:

```swift
let callKit = CallKitManager(localizedName: "OmniSIM")
callKit.delegate = self
```

### 2. PushKit (VoIP Push)

1. Register a `PKPushRegistry` with `desiredPushTypes = [.voIP]`.
2. In `pushRegistry(_:didUpdate:for:)`, convert `pushCredentials.token` with `PushKitRelayClient.hexToken(from:)` and POST it to `relay-worker` via `PushKitRelayClient.register(request:)`.
3. In `pushRegistry(_:didReceiveIncomingPushWith:for:completion:)`, decode `PushWakePayload.decode(from: payload.dictionaryPayload)` and **synchronously** call `callKit.reportIncomingCall(...)` before invoking `completion()`.

### 3. Live Activities (ActivityKit)

Use `Envelope` updates (`call.incoming`, `call.connected`, `call.hangup`, `simSlot`) to drive an `Activity<OmniSimCallAttributes>` showing the active SIM slot, active transport (`ble`, `vowlan`, `relay`, `sip`), and mute state on the Lock Screen / Dynamic Island.

### 4. Apple Watch Mirroring

CallKit incoming/active calls mirror automatically to paired Apple Watch devices when reported through `CXProvider`. For quick actions (mute, end, transport status) outside an active call, sync lightweight `Envelope` state over `WatchConnectivity` (`WCSession.transferUserInfo` / `updateApplicationContext`).

## Running Tests

On macOS/Xcode:

```bash
swift test
```

## License

MIT — see the repository root `LICENSE`.
