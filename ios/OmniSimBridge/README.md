# iOS OmniSIM MethodChannel Adapter

Thin, decoupled Swift adapter implementing the `io.omnisim/bridge` contract used by
`app-flutter/` (`MethodChannel('io.omnisim/bridge')`).

## Purpose

Bridges the unified Flutter UI to Tether's existing native iOS CallKit and audio stack
without modifying `Tether.xcodeproj` or breaking the existing unsigned Xcode build.

## Integration Mapping

| MethodChannel Call | iOS Native Target |
|---|---|
| `dial`, `answer`, `hangup`, `setMuted`, `sendDtmf` | `ios/Tether/Calls/CallController.swift` & `ios/Tether/App/CallIntents.swift` |
| Audio routing & session activation | `ios/Tether/Audio/CallAudio.swift` |
| `getCapabilities` | Reports `supportsNativeCallKit: true`, BLE, VoWLAN, Relay, and SIP |

## Wiring in a Flutter Runner or `Tether.xcodeproj`

1. Conform a coordinator class to `OmniSimCallKitHost`, delegating call actions to
   `CallController` and audio actions to `CallAudio`.
2. In your `AppDelegate` (Flutter Runner), register a `FlutterMethodChannel` named
   `OmniSimMethodChannel.channelName` (`"io.omnisim/bridge"`) and forward invocations
   to `OmniSimMethodChannel(host: coordinator).handle(method:arguments:)`.
3. Map `.success(value)` to `result(value)`, `.capabilities(caps)` to
   `result(caps.dictionary)`, `.error(code, message)` to `FlutterError(...)`, and
   `.notImplemented` to `FlutterMethodNotImplemented`.
