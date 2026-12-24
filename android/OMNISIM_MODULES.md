# Android Structure & Module Map

This guide documents the shipping Android APK (`android/app`, package `app.tether`, application ID `app.tether.android`), the OmniSIM modules compiled into it, and the standalone reference directories that are **not** compiled into the APK.

> **License Note:** Original OmniSIM files under `app/tether/{notify,omnisim,keepalive,esim}/` are licensed under the **OmniSIM Bridge Source-Available Noncommercial License** (Copyright (c) 2026 `choicenew`, All Rights Reserved). Upstream Tether core modules and adapted reference patterns are attributed in [`NOTICE`](../NOTICE).

---

## 1. Shipping APK (`android/app` → `OmniSIM-Android-debug.apk`)

Built with Gradle (`compileSdk = 36`, `targetSdk = 36`, `minSdk = 26`, Java/Kotlin 17).

### Upstream Tether Core (active)

| Package (`android/app/src/main/java/app/tether/`) | Responsibility |
| --- | --- |
| `adb/` | In-app Wireless debugging pairing & ADB helper (`AdbPairingReceiver`, `AdbPairingService`) |
| `audio/` | Call audio capture and playback routing |
| `core/` | Shared protocol, codecs, and helpers (depends on `:core` and `:helper`) |
| `data/` | SMS receive/send/schedule receivers (`SmsReceiver`, `SmsStatusReceiver`, `ScheduledSmsReceiver`) and contacts/call log |
| `ext/` | Kotlin extension utilities |
| `link/` | Foreground BLE link service (`LinkService`), `BootReceiver`, `DebugReceiver` |
| `report/` | Diagnostic report provider (`ReportProvider`) |
| `telecom/` | Default phone app services (`TetherInCallService`, `TetherScreeningService`, `MissedCallReceiver`, `CallActionReceiver`) |
| `ui/` | Main, Dialer, Call, Pair, Settings, and Help activities |
| `update/` | In-app update installer receiver (`InstallReceiver`) |

### OmniSIM Wired Modules (active & compiled)

| File | Package | What It Does |
| --- | --- | --- |
| [`notify/OmniNotificationListenerService.kt`](app/src/main/java/app/tether/notify/OmniNotificationListenerService.kt) | `app.tether.notify` | Android `NotificationListenerService` capturing `packageName`, `EXTRA_TITLE`, `EXTRA_TEXT`, `postTime`, `key`, and `RemoteInput` actions in a `ConcurrentHashMap`. Provides `sendQuickReply(replyKey, replyText)` and `companion object` singleton hooks (`instance`, `sink`). Registered with `BIND_NOTIFICATION_LISTENER_SERVICE` in `AndroidManifest.xml`. |
| [`omnisim/OmniSimPairing.kt`](app/src/main/java/app/tether/omnisim/OmniSimPairing.kt) | `app.tether.omnisim` | Zero-dependency Kotlin port of `shared-core/crates/omnisim-core/src/pairing.rs`: `DeviceRole`, `PairingError`, `PairingException`, `PairingBundle` (`toUri()`, `fromUri()`, `isExpired()`), `canSyncWifi()`, and `canUpdateHotspotPassword()`. |
| [`keepalive/OemKeepAlive.kt`](app/src/main/java/app/tether/keepalive/OemKeepAlive.kt) | `app.tether.keepalive` | `OemBrand` detection (Xiaomi/HyperOS/MIUI, Honor/MagicOS, Huawei/HarmonyOS/EMUI, OPPO/OnePlus/realme/ColorOS, vivo/iQOO/OriginOS, Samsung/One UI, Meizu/Flyme, AOSP), deep-link `Intent` builders for battery/autostart/overlay/full-screen call settings, API 30+ guarded `ExitReasonDiagnostics`, and `AudioModeGuard.resetAfterCall(...)`. |
| [`keepalive/KeepAliveWatchdogJob.kt`](app/src/main/java/app/tether/keepalive/KeepAliveWatchdogJob.kt) | `app.tether.keepalive` | 15-minute `JobService` watchdog (`JOB_ID = 1003`) with `schedule`/`cancel` and `healthCheck`/`onRecover` hooks. Registered with `BIND_JOB_SERVICE` (`exported="false"`) in `AndroidManifest.xml`. |
| [`esim/StkProfileSwitchPlan.kt`](app/src/main/java/app/tether/esim/StkProfileSwitchPlan.kt) | `app.tether.esim` | Pure Kotlin state machine and guarded shell command plan for remote STK eSIM switching (`WAKE_SCREEN` → `OPEN_SIM_INFO` → `OPEN_STK` → `SELECT_PROFILE` → `SLEEP_SCREEN` → `VERIFY_ICCID`), rejecting active calls, locked devices, invalid ICCIDs, destructive labels, and timeouts. |

### `AndroidManifest.xml` OmniSIM Service Entries

- `.notify.OmniNotificationListenerService` (`android:exported="true"`, `android:permission="android.permission.BIND_NOTIFICATION_LISTENER_SERVICE"`, intent action `android.service.notification.NotificationListenerService`)
- `.keepalive.KeepAliveWatchdogJob` (`android:exported="false"`, `android:permission="android.permission.BIND_JOB_SERVICE"`)

---

## 2. Legacy / Standalone Reference Directories (NOT compiled into APK)

These directories remain in the repository as reference templates and are **not** included in `android/app/build.gradle.kts` or `android/settings.gradle.kts`:

| Directory | Contents | Status |
| --- | --- | --- |
| `android/omni-bridge/` | `OmniSimMethodChannel.kt`, standalone `OmniNotificationListenerService.kt`, `README.md` | Flutter `MethodChannel` adapter templates — not wired into `app.tether` APK |
| `android-agent/` | Early Android prototype (`app/`, `README.md`) | Superseded by `android/app` |

---

## 3. Activation & Maintenance Commands

### Automated host setup script

```sh
./scripts/activate-host.sh
```

Checks connected `adb` devices, grants `POST_NOTIFICATIONS`, prints Doze battery-optimization whitelist commands, and shows how to enable notification listener access.

### Manual `adb` permission & inspection commands

```sh
# Grant runtime notification permission (Android 13+)
adb shell pm grant app.tether.android android.permission.POST_NOTIFICATIONS

# Allow notification listener access for OmniSIM forwarding & quick reply
adb shell cmd notification allow_listener \
  app.tether.android/app.tether.notify.OmniNotificationListenerService

# Exempt from Doze battery optimizations
adb shell dumpsys deviceidle whitelist +app.tether.android

# Check registered JobScheduler watchdog (JOB_ID = 1003)
adb shell dumpsys jobscheduler | grep -A 5 "app.tether.android"
```

### Shizuku / Wireless Debugging

- Wireless debugging pairing is handled directly by Tether's in-app `adb/` module (`AdbPairingService`).
- For devices using Shizuku-based audio routing or privileged helper operations, ensure Shizuku is running and granted to `app.tether.android` after each reboot (unless Wireless debugging persistence is configured).
- After upgrading or rebooting on aggressive OEM ROMs (Xiaomi/Huawei/Honor/OPPO/vivo/Samsung/Meizu), use the deep-links provided by `OemKeepAliveHelper` to confirm all 4 keep-alive items remain enabled.
