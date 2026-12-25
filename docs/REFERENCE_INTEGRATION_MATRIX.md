# Reference Repository Integration Matrix

This document audits the 4 core reference repositories behind **OmniSIM Bridge** (`omni-sim-bridge`), tracks feature parity (**Done** / **In-Progress** / **Missing**) with real source paths, and enforces strict **license hygiene** for `omni-sim-bridge` (**`LicenseRef-OmniSIM-Noncommercial`**, Source-Available Noncommercial — All Rights Reserved, choicenew).

## License Hygiene Summary

| Reference Repository | Upstream License | Integration Policy |
| --- | --- | --- |
| `amirwmr/tether` (v1.3.8) | **MIT** | Directly integrated into `android/` and `ios/` (see `NOTICE` and `TETHER_VERSION`). |
| `choicenew/gsm2sip-client-android` (Madoka) | **MIT** | Architectural & clean-room protocol inspiration; compatible for direct porting with attribution. |
| `kai-wu-cortex/AirSIM` | **PolyForm Noncommercial 1.0.0** | **Clean-room concepts only.** Zero source code, assets, or binaries copied into `omni-sim-bridge`. |
| `lilith-rong/SimAdmin-Enhance` | **GNU GPL v3.0** | **Clean-room concepts only.** Zero source code copied; external binaries/services only if run out-of-process. |

---

## 1. `amirwmr/tether` (MIT — Core Runnable Foundation)

Tether provides the runnable Android holder/client apps and iOS CallKit client already vendored under `android/` and `ios/`.

| Feature / Capability | Reference Path(s) | `omni-sim-bridge` Path(s) | Status | Notes |
| --- | --- | --- | --- | --- |
| Android host app & Telecom integration | `android/app/src/main/java/app/tether/telecom/Calls.kt`, `CallProgress.kt`, `CallScreen.kt`, `MissedCalls.kt` | Same (`android/app/`) | **Done** | Runnable Gradle module (`:app`). |
| Android Shizuku / Root call-audio helper | `android/helper/src/main/java/app/tether/helper/CallAudio.kt`, `CallPath.kt`, `EchoGate.kt`, `LocalMutes.kt`, `HelperMain.kt`, `MagiskModule.kt`, `UplinkRoutes.kt` | Same (`android/helper/`) | **Done** | Supports Shizuku & Magisk incall-music module paths. |
| Android P-256 ECDH + AES-GCM crypto & Opus codec | `android/core/src/main/java/app/tether/core/Crypto.kt`, `Messages.kt`, `Records.kt`, `android/core/src/main/java/app/tether/audio/Codecs.kt` | Same + `core-kotlin/src/main/kotlin/io/omnisim/core/Crypto.kt` | **Done** | Concentus Opus codec on Android; HKDF-SHA256 + AES-256-GCM. |
| Android BLE companion client app | `android/client/src/main/java/app/tether/client/link/BleCentral.kt`, `L2capPipe.kt`, `CentralSession.kt`, `calls/CallAudio.kt`, `model/VerificationCode.kt` | Same (`android/client/`) | **Done** | Full Android-to-Android BLE L2CAP/GATT client. |
| iOS CallKit / Audio / App Intents | `ios/Tether/Calls/CallController.swift`, `ios/Tether/Audio/CallAudio.swift`, `ios/Tether/App/CallIntents.swift` | Same (`ios/Tether/`) + `ios-client/Sources/OmniSimKit/CallKitManager.swift` | **Done** | Native CallKit + `libopus` 1.5.2 via `TetherCore`. |
| iOS Core protocol, handshake & playout | `ios/TetherCore/Sources/TetherCore/Handshake.swift`, `SecureSession.swift`, `Playout.swift`, `DialLink.swift`, `TetherLink.swift`, `LibOpus.swift` | Same (`ios/TetherCore/`) | **Done** | Includes `TetherCoreTests` contract & fuzz tests. |
| Flutter unified MethodChannel bridge to Tether | N/A | `android/omni-bridge/OmniSimMethodChannel.kt`, `ios/OmniSimBridge/OmniSimMethodChannel.swift`, `app-flutter/lib/services/omnisim_platform.dart` | **In-Progress** | Adapter files exist and follow `protocol/MODULAR_CONTRACT.md`; not yet wired into `android/app` or `ios/Tether.xcodeproj`. |
| Shared Rust core replacing duplicated crypto/framing | N/A | `shared-core/crates/omnisim-core/src/lib.rs`, `shared-core/crates/omnisim-ffi/src/lib.rs` | **In-Progress** | C-ABI router pinning, BLE chunking, SIP INVITE, and backoff done; `SessionCrypto` & direct FFI linking in Flutter/native pending. |

---

## 2. `kai-wu-cortex/AirSIM` (PolyForm Noncommercial 1.0.0 — Clean-Room Concepts)

Audited at shallow clone `/tmp/ref-audit/airsim` (deleted after audit). Only architectural patterns and wire-design ideas are referenced; no code was copied.

| Feature / Capability | AirSIM Reference Path(s) | `omni-sim-bridge` Path(s) | Status | Notes |
| --- | --- | --- | --- | --- |
| VoWLAN / Tailscale / TLS direct framing | `iOS/AirSIM/VoWLANController.swift`, `iOS/AirSIM/VoWLANAuth.swift`, `docs/2026-09-11-vowlan-design.md`, `docs/self-hosted-tls-direct.md` | `core-kotlin/src/main/kotlin/io/omnisim/core/VowlanFraming.kt`, `protocol/PROTOCOL.md` | **In-Progress** | Length-prefixed + HMAC-SHA256 framing exists in Kotlin; Rust crate (`omnisim-vowlan`) and live TLS socket transport pending. |
| Manual IP / Tailscale pairing UI | `docs/manual-ip-pairing.md`, `docs/samsung-hotspot-pairing-protocol.md`, `iOS/AirSIM/SamsungPairingView.swift` | `app-flutter/lib/main.dart` (Link tab) | **In-Progress** | UI model/contract planned; live pairing handshake not yet connected. |
| Cloudflare Workers PushKit Relay | `push-relay-worker/src/index.mjs`, `command-routing.mjs`, `auth-crypto.mjs`, `status-store.mjs`, `battery-status.mjs` | `relay-worker/src/index.js`, `relay-worker/test/worker.test.js` | **Done** (MVP) | Clean-room ES module worker with `/healthz`, `/v1/push/register`, `/v1/call/pin`, `/v1/envelope`, `/v1/relay/push` (11/11 tests passing). Real APNs JWT signing & WebSocket fan-out still Missing. |
| Per-call transport pinning & watchdog | `iOS/AirSIM/DeviceCallActionRouter.swift`, `DeviceCallRegistry.swift`, `CallLifecycleStore.swift`, `android/phone-control-app/src/com/airsim/phonecontrol/CallEventDeduplicator.java`, `AgentWatchdogService.java` | `shared-core/crates/omnisim-core/src/lib.rs`, `core-kotlin/src/main/kotlin/io/omnisim/core/Transport.kt`, `relay-worker/src/index.js` | **Done** (Core) | Pinning enforced across `BLE`, `VOWLAN`, `RELAY`, `SIP` by `callId` + `generation`. Android watchdog service pending. |
| iOS PushKit VoIP wake controller | `iOS/AirSIM/VoIPPushController.swift`, `BackgroundStandbyController.swift` | `ios-client/Sources/OmniSimKit/PushKitRelay.swift` | **In-Progress** | Payload & registration model exists; live `PKPushRegistry` wiring into `ios/Tether/` pending. |
| iOS Live Activities & Home Screen Widgets | `iOS/AirSIM/LiveActivityController.swift`, `iOS/AirSIMLiveActivityExtension/AirSIMLiveActivityWidget.swift`, `AirSIMDeviceWidget.swift` | `ios-client/README.md` (documented) | **Missing** | No ActivityKit extension target in `ios/Tether.xcodeproj` yet. |
| Apple Watch companion app | `iOS/AirSIMWatchApp/AirSIMWatchApp.swift`, `WatchCallSession.swift`, `WatchCallView.swift`, `iOS/AirSIM/WatchCallCoordinator.swift` | `ios-client/README.md` (documented) | **Missing** | No watchOS target yet. |
| VoBLE dual-transport coordinator | `iOS/AirSIM/VoBLECallCoordinator.swift`, `VoBLEAudioEngine.swift`, `VoBLEMediaTransport.swift`, `VoBLEControlChannel.swift` | `core-kotlin/src/main/kotlin/io/omnisim/core/BleFraming.kt`, `android/` & `ios/` Tether BLE | **In-Progress** | Tether provides native BLE; unified VoBLE-to-VoWLAN automatic fallback controller not yet implemented. |
| Android OEM PCM compatibility profiles (MTK / Redmi 9 / Samsung mute) | `android/phone-audio-bridge/src/com/airsim/bridge/Redmi9PCMProfile.java`, `PCM8kTo48kStereo.java`, `AudioCapabilityProbe.java`, `android/phone-control-app/src/com/airsim/phonecontrol/CallOutputPolicyMute.java` | `docs/COMPATIBILITY.md`, `android-agent/app/src/main/kotlin/io/omnisim/android/ShizukuAudioBridge.kt` | **In-Progress** | Documented & outlined in `ShizukuAudioBridge.kt`; device-specific MediaTek/Samsung profiles not yet ported to Tether `android/helper/`. |
| Pure-local privacy mode & relay egress gate | `iOS/AirSIM/PureLocalModePolicy.swift`, `RelayEgressGate.swift`, `android/phone-control-app/src/com/airsim/phonecontrol/AndroidPureLocalModeStore.java` | None | **Missing** | Planned policy flag to hard-block relay egress when local-only mode is enabled. |
| Self-hosted AVF / module agent (Android Virtualization / Magisk) | `module/avf-installerd/`, `module/module-agent/`, `docs/AVF_INSTALL_GUIDE.md` | None | **Missing** | Out of scope until Debian/OpenWrt daemon (`adapters/debian/`) stabilizes. |

---

## 3. `choicenew/gsm2sip-client-android` / Madoka (MIT — Sibling Workspace)

Audited directly at `/home/antigravity/choicenew/gsm2sip-client-android`.

| Feature / Capability | Madoka Reference Path(s) | `omni-sim-bridge` Path(s) | Status | Notes |
| --- | --- | --- | --- | --- |
| Dual-SIM labels & Telecom call routing | `app/src/main/java/com/callagent/host/calls/SimLabels.kt`, `CallTelecomController.kt`, `HostCallService.kt`, `CallSessionCoordinator.kt` | `android-agent/app/src/main/kotlin/io/omnisim/android/OmniTelecomService.kt` | **In-Progress** | Outline created; not yet merged with Tether `android/app/`. |
| WebRTC audio media bridge & external playout | `rtcmedia/src/main/java/com/callagent/rtcmedia/RtcAudioSession.kt`, `PcmBridge.kt`, `NativePeer.kt`, `org/webrtc/audio/ExternalPlayout.java` | None (uses Opus/BLE & planned SIP/RTP) | **Missing** | `rtcmedia` uses a pinned WebRTC SDK patch (`rtcmedia/sdk/external-playout.patch`). Candidate for future remote-media backend alongside `webrtc-rs`. |
| TURN / relay probing & candidate budget | `rtcmedia/src/main/java/com/callagent/rtcmedia/RelayProbe.kt`, `RelayRepository.kt`, `TurnCredentials.kt`, `CandidateBudget.kt`, `TurnProbeCache.kt` | None | **Missing** | Needed for NAT traversal when VoWLAN/Tailscale is unavailable. |
| Multi-node mesh & cross-node status/dedup | `app/src/main/java/com/callagent/host/mesh/CrossNodeStatus.kt`, `HostNodes.kt`, `JoinLink.kt`, `NodeMonitor.kt`, `NodeSelectionPolicy.kt` | `app-flutter/` (planned Mesh card) | **Missing** | Concept planned for `omnisim-sms` deduplication & Flutter Link tab. |
| SMS archive backup/restore codec | `app/src/main/java/com/callagent/backup/SmsArchiveCodec.kt`, `SmsArchiveRecord.kt`, `SmsArchiveStore.kt`, `FullBackupCodec.kt` | None | **Missing** | Planned for `shared-core/crates/omnisim-sms/`. |
| Verification code (OTP) extraction & autofill | `app/src/main/java/com/callagent/host/notify/VerificationCode.kt`, `OtpAutoFillService.kt`, `InboundSmsNotifications.kt` | `android/client/src/main/java/app/tether/client/model/VerificationCode.kt`, `android-agent/app/src/main/kotlin/io/omnisim/android/SmsForwarder.kt` | **Done** (Android) | Tether client + `SmsForwarder` support OTP extraction; Rust/Flutter EN/ZH/FA parity in progress. |
| Standby power policy & wake heartbeat | `app/src/main/java/com/callagent/host/background/HostBackgroundPolicy.kt`, `WakeHeartbeat.kt`, `calls/StandbyPowerPolicy.kt`, `RtcSleepyListening.kt`, `RtcSignalingWakeLease.kt` | `relay-worker/src/index.js` (wake push model) | **Missing** | Adaptive sleep/heartbeat & wake-lease policies not yet ported to `android-agent/`. |
| Push recovery & server push signal | `app/src/main/java/com/callagent/host/push/PushRegistration.kt`, `PushRecoveryJob.kt`, `KyubeyClient.kt`, `MadokaMessagingService.kt` | `relay-worker/src/index.js`, `ios-client/Sources/OmniSimKit/PushKitRelay.swift` | **In-Progress** | Registration endpoint done in `relay-worker/`; Android FCM/unified push recovery job pending. |
| SIP signaling bridge (INVITE/BYE/INFO/MESSAGE) | `docs/implementation-notes.md` (GSM↔SIP gateway) | `core-kotlin/src/main/kotlin/io/omnisim/core/SipBridge.kt`, `ios-client/Sources/OmniSimKit/SipAdapter.swift`, `android-agent/app/src/main/kotlin/io/omnisim/android/SipGatewayAdapter.kt`, `docs/SIP.md` | **Done** (Protocol) | Wire formatting/parsing & SDP offer/answer implemented; live UDP/TCP/TLS SIP socket transport pending. |

---

## 4. `lilith-rong/SimAdmin-Enhance` (GPL-3.0 — Clean-Room Concepts)

Audited at shallow clone `/tmp/ref-audit/simadmin` (deleted after audit). Only architectural concepts and protocol schemas are referenced; zero GPL code is copied into `omni-sim-bridge`.

| Feature / Capability | SimAdmin-Enhance Reference Path(s) | `omni-sim-bridge` Path(s) | Status | Notes |
| --- | --- | --- | --- | --- |
| Linux / Debian / OpenStick modem daemon | `backend/src/state.rs`, `services/ue_worker.rs`, `scripts/simadmin.service`, `scripts/simadmin-modem-recovery.sh` | `adapters/debian/` (planned Wave 5) | **Missing** | Target deployment: Debian ARM64/x86_64, OpenStick MSM8916, EC20/EC25, OpenWrt. |
| VoWiFi / ePDG / IKEv2 / EAP-AKA stack | `backend/src/connectivity/modems/ims/vowifi/epdg.rs`, `eap_aka.rs`, `aka.rs`, `dataplane.rs`, `carrier_catalog_v7.rs`, `diagnostics.rs` | None | **Missing** | Long-term roadmap; requires USIM APDU/AKA auth + IPsec/IKEv2 XFRM dataplane (see `docs/NEXT_STAGE_REPOS.md`). |
| VoLTE / IMS SIP registration & Digest-AKA | `backend/src/connectivity/core/register.rs`, `digest_aka.rs`, `sip_frame.rs`, `sip_message.rs`, `modems/ims/volte/ipsec.rs`, `pcscf.rs`, `rtp_relay.rs` | None | **Missing** | Out of scope for Android holder mode; relevant only for headless Linux modem nodes. |
| SIP trunk runtime & Asterisk bridge | `backend/src/services/trunk/runtime.rs`, `bridge.rs`, `dialog.rs`, `sip.rs`, `transport.rs`, `scripts/asterisk/` | `docs/SIP.md`, `core-kotlin/src/main/kotlin/io/omnisim/core/SipBridge.kt` | **In-Progress** | Config & message mapping done; full PBX trunk daemon & RTP media bridge pending. |
| eSIM / eUICC (`lpac`) & MEP multi-line management | `docs/ESIM_MEP_INTERFACE_PLAN.md`, `INTEGRATE_LINE_DETAILS.md`, `backend/src/connectivity/core/own_numbers.rs` | None | **Missing** | Planned via external `lpac` CLI subprocess (AGPL-3.0 boundary) + JSON parser in `shared-core/crates/omnisim-modem/`. |
| SMS codec & voice/SMS path policy | `backend/src/connectivity/core/sms_codec.rs`, `services/orchestrator/voice_router.rs`, `bruno-api/get_sms_path_policy.bru`, `set_voice_path_policy.bru` | `docs/SIP.md`, `relay-worker/src/index.js` | **Missing** | Per-line voice/SMS path routing policy (`cellular` vs `vowifi` vs `sip-trunk`) not yet modeled in `omni-sim-bridge`. |
| DDNS hook & network route isolation | `bruno-api/set_device_ddns_config.bru`, `docs/NETWORK_ROUTE_ISOLATION.md`, `docs/ue-isolation-migration.md` | `adapters/debian/ddns/` (planned Wave 5) | **Missing** | Env-var driven DDNS hook template planned for remote Debian/OpenWrt nodes. |
| Web/Mobile diagnostics & API contract | `backend/src/api/handlers.rs`, `events.rs`, `models.rs`, `bruno-api/*.bru` | `protocol/MODULAR_CONTRACT.md`, `relay-worker/src/index.js` | **In-Progress** | Core envelope & relay routes defined; modem/eSIM diagnostic endpoints pending. |

---

## Summary Priority Roadmap

1. **Immediate (Wave 5)**: Pure-Rust crates (`omnisim-vowlan`, `omnisim-sms`, `omnisim-modem`), Debian/OpenWrt daemon (`adapters/debian/omnisim-daemon/`), and Flutter UI cards for VoWLAN pairing, multi-node mesh status, eSIM/`lpac` status, and SIP trunk summary.
2. **Next-Stage Networking**: Live TLS VoWLAN socket transport, real APNs JWT signing in `relay-worker/`, and UDP/TCP/TLS SIP socket transport using `eisenzopf/rvoip` or `x-phone/xphone-rust`.
3. **Hardware & eSIM Expansion**: External `lpac` CLI wrapper for eUICC management, DJI 4G / Quectel EC20/EC25 modem discovery, and OpenWrt `ModemManager` / `sms_tool` integration (see [`NEXT_STAGE_REPOS.md`](NEXT_STAGE_REPOS.md)).
4. **Apple Ecosystem Polish**: Wire `PushKitRelay` into `ios/Tether/`, add ActivityKit Live Activities extension, and add watchOS companion target.
