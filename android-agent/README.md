# Android Agent (SIM Holder)

source-available noncommercial Kotlin scaffold for the OmniSIM Bridge Android SIM holder. It aligns with `core-kotlin` (`io.omnisim.core`) and can run alongside existing `gsm2sip-client-android` (Madoka, MIT) deployments.

## Architecture

```text
GSM/VoLTE (SIM 0 / SIM 1)
   ├── OmniTelecomService   (dual-SIM call state + CallTransportRouter pinning)
   ├── ShizukuAudioBridge   (in-memory TYPE_TELEPHONY capture/injection outline)
   ├── SmsForwarder         (multi-SIM SMS sync, OTP extraction, MIUI/HyperOS fallback)
   └── SipGatewayAdapter    (bridges events <-> io.omnisim.core.SipBridge)
            │
            ▼
   BLE / VoWLAN / Relay / SIP
```

## Source Files

- `app/src/main/kotlin/io/omnisim/android/OmniTelecomService.kt` — Dual-SIM call state manager with `CallTransportRouter` pinning across BLE, VoWLAN, Relay, and SIP. Rejects mid-call transport/generation drift.
- `app/src/main/kotlin/io/omnisim/android/ShizukuAudioBridge.kt` — UserService-ready `CallAudioBridge` outline for `TYPE_TELEPHONY` bidirectional audio (in-memory only, never written to disk), local mic mute, earpiece silencing, and OEM compatibility notes.
- `app/src/main/kotlin/io/omnisim/android/SmsForwarder.kt` — Multi-SIM SMS sync, OTP code extraction (keyword-proximity + 6-digit fallback), and `NotificationListenerService` fallback for MIUI/HyperOS.
- `app/src/main/kotlin/io/omnisim/android/SipGatewayAdapter.kt` — Connects `OmniTelecomService` and `SmsForwarder` to `io.omnisim.core.SipBridge` for PBX/softphone/Madoka interoperability.

## Setup Notes

1. **Default Dialer / Telecom Role**: Grant the host app the default dialer role so `InCallService` can surface dual-SIM call events into `OmniTelecomService`.
2. **Shizuku**: Start Shizuku via ADB or Wireless Debugging and grant permission to the host app so the `ShizukuAudioBridge` UserService can access `TYPE_TELEPHONY` audio streams.
3. **MIUI / HyperOS SMS Fallback**: Enable notification access and autostart for the host app, then route `NotificationListenerService` callbacks into `SmsForwarder.fromNotification(...)`.
4. **SIP Integration**: Instantiate `SipGatewayAdapter` with your `io.omnisim.core.SipBridge(domain, localUser)` instance and a `SipMessageSink` backed by your SIP transport (such as `gsm2sip-client-android` / Madoka).
