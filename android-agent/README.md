# Android Agent (SIM Holder)

Unified Android SIM holder scaffold combining:
- **Telecom & Call State** (`OmniTelecomService`) — default dialer role, dual-SIM call routing, per-call transport pinning.
- **Shizuku Call Audio Bridge** (`ShizukuAudioBridge`) — `TYPE_TELEPHONY` bidirectional PCM/Opus forwarding in memory (never recorded to disk).
- **SMS Forwarder** (`SmsForwarder`) — multi-SIM SMS sync, OTP extraction, and notification fallback for MIUI/HyperOS devices.

This module is designed to integrate directly with `core-kotlin` (`io.omnisim.core`) and can sit alongside existing `gsm2sip-client-android` / Madoka clients.
