# OmniSIM Bridge Compatibility Matrix & Platform Notes

Because Android OEMs differ significantly in telephony audio routing and background policies, OmniSIM Bridge isolates hardware-specific behavior behind `ShizukuAudioBridge` and `SmsForwarder`.

## 1. Android Call-Audio Interception (`TYPE_TELEPHONY`)

Direct downlink/uplink call-audio capture and injection on unrooted Android relies on **Shizuku** (`UserService` running with `shell` / ADB privileges) using audio routing APIs targeting `AudioDeviceInfo.TYPE_TELEPHONY`.

| Vendor / ROM | SoC Family | Capture / Inject Status | Notes & Caveats |
| --- | --- | --- | --- |
| Google Pixel (Stock AOSP) | Tensor / Qualcomm | Recommended baseline | Most consistent `AudioPolicy` / `TYPE_TELEPHONY` behavior across Android 13–15. |
| Samsung One UI | Qualcomm Snapdragon | Generally supported | Keep *Auto Blocker* / aggressive battery optimization disabled for Shizuku and OmniSIM Agent. |
| Samsung One UI | Exynos | Mixed | Some builds restrict concurrent telephony injection; test local mic mute + earpiece silencing per firmware. |
| Xiaomi HyperOS / MIUI | Qualcomm Snapdragon | Supported with quirks | Requires granting *USB debugging (Security settings)* in Developer Options for Shizuku input/audio ops. |
| Xiaomi HyperOS / MIUI | MediaTek Dimensity | Mixed / device-dependent | Certain MTK HALs mute or echo injected uplink audio; fallback to 8 kHz PCMU if Opus exhibits drift. |
| OnePlus / OPPO / Realme (ColorOS/OxygenOS) | Qualcomm / MediaTek | Supported with quirks | Disable *Deep Sleep* / app auto-freeze; Shizuku may need re-authorization after reboot. |

### Shizuku Requirements
- Android 11+ (Wireless Debugging supported for on-device Shizuku activation without a PC).
- Shizuku service must be running before starting `ShizukuAudioBridge`.
- Always mute the local microphone and silence the earpiece while bridging remote audio to avoid acoustic echo feedback.
- On reboot, Shizuku must be restarted (unless rooted) before call-audio interception is active again.

## 2. Dual-SIM SMS & OTP Sync Notes

- **Standard Android:** `SmsForwarder` listens to `SMS_RECEIVED` broadcasts and tags each message with its `subscriptionId` / SIM slot (`0` or `1`).
- **Xiaomi HyperOS / MIUI:** System security rules may delay or suppress `SMS_RECEIVED` for third-party apps (especially verification/OTP SMS). Grant *Service SMS* / *Receive SMS* in MIUI permissions and enable the **notification-listener fallback** built into `SmsForwarder` for reliable OTP extraction.
- **Battery Optimization:** Exempt the Android Agent from Doze / OEM background killers so Telecom and SIP/Relay heartbeats remain responsive.

## 3. iOS Background, PushKit & CallKit Notes

- **PushKit VoIP Pushes:** iOS suspends or terminates background apps aggressively. When using the `relay` transport, `PushKitRelay` registers a VoIP token with `relay-worker` (`POST /v1/push/register`).
- **Mandatory CallKit Reporting:** Apple requires every incoming PushKit VoIP push to immediately report a call via `CXProvider.reportNewIncomingCall(...)` (`CallKitManager.reportIncomingCall`). Failing to report a call synchronously can cause iOS to throttle or terminate future VoIP pushes for the app.
- **Local Networks (VoWLAN / BLE):** When operating without PushKit, keep the app active or use BLE background modes (`bluetooth-central`) for proximity wakeups.
- **Cross-Platform Builds:** `OmniSimKit` guards `CallKit` and `PushKit` imports with `#if canImport(...)` so protocol models, crypto, and unit tests compile cleanly on Linux and macOS CI runners.
