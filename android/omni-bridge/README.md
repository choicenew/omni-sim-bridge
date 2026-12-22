# Android OmniSIM MethodChannel Adapter

Thin, decoupled Kotlin adapter implementing the `io.omnisim/bridge` contract used by
`app-flutter/` (`MethodChannel('io.omnisim/bridge')`).

## Purpose

Connects the unified Flutter UI to Tether's existing Android modules without modifying
`android/app`, `android/build.gradle.kts`, or `android/settings.gradle.kts`, so the
existing `:app:assembleDebug` CI build remains completely untouched.

## Integration Mapping

| MethodChannel Call | Android Host Target |
|---|---|
| `dial`, `answer`, `hangup`, `setMuted`, `sendDtmf` | `android/core` + `android/app` telecom call controller |
| In-call `TYPE_TELEPHONY` audio | `android/helper` Shizuku UserService bridge |
| `sendSms` | `android/core-android` / multi-SIM `SmsManager` |
| `setTransport` | `android/core` / `io.omnisim.core.CallTransportRouter` |
| `getCapabilities` | Reports Shizuku, BLE, VoWLAN, Relay, and SIP support |

## Wiring in a Flutter Host Activity

Implement `OmniSimAndroidHost` against your Tether service bindings, then forward calls
from `MethodChannel(flutterEngine.dartExecutor.binaryMessenger, OmniSimMethodChannel.CHANNEL_NAME)`
into `OmniSimMethodChannel(host).handle(call.method, call.arguments as? Map<String, Any?>, resultAdapter)`.
