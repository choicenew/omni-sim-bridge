# OmniSIM Bridge Modular Architecture

OmniSIM Bridge uses a cleanly decoupled, layered architecture so that protocol rules, cross-platform UI, native OS telephony/CallKit integrations, and remote relay signaling evolve independently.

## Layer Diagram

```mermaid
flowchart TD
    Protocol["protocol/ (envelope.json, MODULAR_CONTRACT.md)"]
    SharedCore["shared-core/ (Rust: omnisim-core + omnisim-ffi C-ABI)"]
    FlutterUI["app-flutter/ (OmniSimPlatform + MethodChannel 'io.omnisim/bridge')"]
    IosAdapter["ios/OmniSimBridge/ (OmniSimMethodChannel.swift)"]
    AndroidAdapter["android/omni-bridge/ (OmniSimMethodChannel.kt)"]
    IosNative["ios/Tether/ (CallController.swift, CallAudio.swift, CallIntents.swift)"]
    AndroidNative["android/ (app, core, core-android, helper Shizuku)"]
    Relay["relay-worker/ (Cloudflare Workers: PushKit & signaling)"]

    Protocol --> SharedCore
    Protocol --> Relay
    SharedCore --> FlutterUI
    FlutterUI --> IosAdapter
    FlutterUI --> AndroidAdapter
    IosAdapter --> IosNative
    AndroidAdapter --> AndroidNative
    IosNative -. "VoIP Push / Signaling" .-> Relay
    AndroidNative -. "Envelope / Wake" .-> Relay
```

## Module Responsibilities

| Layer | Path | Responsibility |
| --- | --- | --- |
| Canonical Contract | `protocol/` | Single source of truth for wire envelope v1 (`schema/envelope.json`) and cross-layer integration contract (`MODULAR_CONTRACT.md`). |
| Shared Core & FFI | `shared-core/` | Zero-dependency Rust workspace (`omnisim-core` for protocol/pinning/BLE/SIP/backoff and `omnisim-ffi` exposing the C-ABI `omnisim.h`). |
| Cross-Platform UI | `app-flutter/` | Unified Flutter UI (`Keypad`, `Messages`, `Recents`, `Contacts`, `Link`) decoupled via `OmniSimPlatform` and `MethodChannel('io.omnisim/bridge')`. |
| iOS Native Adapter | `ios/OmniSimBridge/` | Thin Swift adapter bridging `io.omnisim/bridge` to real Tether CallKit integration (`ios/Tether/Calls/CallController.swift`, `ios/Tether/Audio/CallAudio.swift`, `ios/Tether/App/CallIntents.swift`). |
| Android Native Adapter | `android/omni-bridge/` | Thin Kotlin adapter bridging `io.omnisim/bridge` to Tether Android modules (`android/core` and `android/helper` Shizuku audio bridge). |
| Remote Relay | `relay-worker/` | Pure ES-module Cloudflare Workers relay handling `/healthz`, `/v1/push/register`, `/v1/call/pin`, `/v1/envelope`, and `/v1/relay/push`. |

## Migration Note (Legacy Parallel Prototypes)

The earlier parallel prototype directories (`core-kotlin/`, `android-agent/`, and `ios-client/`) are kept intact for CI compatibility during migration. They will be deprecated in favor of the unified `shared-core/` + `android/omni-bridge/` + `ios/OmniSimBridge/` stack.
