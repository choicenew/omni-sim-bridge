# Next-Stage Cloneable Repositories

Vetted open-source repositories discovered via GitHub search (`gh search repos` on 2026-12-22) for extending **OmniSIM Bridge** across USB/4G dongles, eSIM/eUICC (`lpac`), OpenWrt/Debian modems, and Rust SIP/IKEv2/WebRTC networking.

> **License Hygiene Rule:** Only **MIT / Apache-2.0 / BSD / Unlicense** code may be directly integrated into `omni-sim-bridge` (which is **`LicenseRef-OmniSIM-Noncommercial`**, Source-Available Noncommercial — All Rights Reserved, choicenew). **GPL-3.0 / AGPL-3.0** tools must be invoked only as external OS processes/packages or referenced strictly for clean-room design. Verify custom/`Other` licenses before copying any code.

---

## 1. DJI 4G / LTE Dongle & Quectel EC20/EC25 SIM/eSIM Managers

| Repository | Stars | License | Language | Clone Command | Recommended Integration Point in `omni-sim-bridge` |
| --- | ---: | --- | --- | --- | --- |
| [MengMengCode/VoCat](https://github.com/MengMengCode/VoCat) | 1,492 | Other (verify) | Go | `git clone --depth=1 https://github.com/MengMengCode/VoCat.git` | Reference for EC20/EC25 discovery, AT/USSD terminal, SMS, WiFi Calling, and eSIM UX in `adapters/debian/` and `shared-core/crates/omnisim-modem/`. |
| [ZenGeekLabs/DJOneHub](https://github.com/ZenGeekLabs/DJOneHub) | 657 | Other (verify) | Go | `git clone --depth=1 https://github.com/ZenGeekLabs/DJOneHub.git` | Reference for first-gen DJI 4G USB module USB modes/AT commands to support dongles under `adapters/debian/`. |
| [rogerbush007-a11y/DJOneHub-mac-enhanced](https://github.com/rogerbush007-a11y/DJOneHub-mac-enhanced) | 631 | Other (verify) | Go | `git clone --depth=1 https://github.com/rogerbush007-a11y/DJOneHub-mac-enhanced.git` | Reference for exposing DJI 4G module as a SIM terminal (SMS, incoming call, GPS, voice control). |
| [cr-zhichen/DJOneHubNative](https://github.com/cr-zhichen/DJOneHubNative) | 183 | Other (verify) | Go | `git clone --depth=1 https://github.com/cr-zhichen/DJOneHubNative.git` | Alternative macOS DJI 4G native UI reference for future desktop client parity. |
| [tianye1999/callpilot](https://github.com/tianye1999/callpilot) | 50 | **Apache-2.0** | Python | `git clone --depth=1 https://github.com/tianye1999/callpilot.git` | Apache-2.0 reference for Quectel EC20/EG25 voice call audio, DTMF/IVR, and SMS automation in `adapters/debian/`. |
| [openvohive/openvohive](https://github.com/openvohive/openvohive) | 32 | Other (verify) | Go | `git clone --depth=1 https://github.com/openvohive/openvohive.git` | Multi-module Qualcomm 4G/5G (EC20/EC25/EC21/EG25/EM20) management & proxy reference. |
| [dannyge/vohive-docker](https://github.com/dannyge/vohive-docker) | 15 | Unspecified | Shell | `git clone --depth=1 https://github.com/dannyge/vohive-docker.git` | Reference for DJI→Quectel USB identity rewriting & multi-arch Docker deployment for `adapters/debian/`. |
| [zyp846302291-creator/DJOneHub-iOS](https://github.com/zyp846302291-creator/DJOneHub-iOS) | 4 | **MIT** | Go | `git clone --depth=1 https://github.com/zyp846302291-creator/DJOneHub-iOS.git` | MIT-licensed reference bridging 4G USB modem calls to iPhone CallKit via Go proxy (`ios-client/` + `adapters/debian/`). |

---

## 2. eSIM / eUICC (`lpac` CLI & Cross-Platform LPAs)

| Repository | Stars | License | Language | Clone Command | Recommended Integration Point in `omni-sim-bridge` |
| --- | ---: | --- | --- | --- | --- |
| [chenxuuu/sms_forwarding](https://github.com/chenxuuu/sms_forwarding) | 1,697 | **MIT** | HTML / C | `git clone --depth=1 https://github.com/chenxuuu/sms_forwarding.git` | MIT reference for low-cost ML307+ESP32C3 hardware SMS forwarding & eSIM management node. |
| [creamlike1024/EasyLPAC](https://github.com/creamlike1024/EasyLPAC) | 847 | **MIT** | Go | `git clone --depth=1 https://github.com/creamlike1024/EasyLPAC.git` | MIT reference for driving `lpac` CLI JSON output & eUICC profile UX; mirror schemas in `shared-core/crates/omnisim-modem/` and `app-flutter/`. |
| [EsimMoe/MiniLPA](https://github.com/EsimMoe/MiniLPA) | 791 | AGPL-3.0 | Kotlin | `git clone --depth=1 https://github.com/EsimMoe/MiniLPA.git` | Clean-room UX reference only (AGPL-3.0) for Android/desktop LPA workflows. |
| [estkme-group/lpac](https://github.com/estkme-group/lpac) | 781 | AGPL-3.0 | C | `git clone --depth=1 https://github.com/estkme-group/lpac.git` | **Primary runtime CLI dependency** (invoke as external subprocess only — do not link into `omni-sim-bridge` binaries). Supports QMI/MBIM/AT/PC/SC APDU backends for `adapters/debian/` & `omnisim-modem`. |
| [iebb/NekokoLPA2](https://github.com/iebb/NekokoLPA2) | 584 | **MIT** | Dart | `git clone --depth=1 https://github.com/iebb/NekokoLPA2.git` | **Top Flutter/Dart match (MIT):** Direct architectural/UI reference for integrating eSIM profile switching into `app-flutter/`. |
| [Laiqingde/esim-local-manager](https://github.com/Laiqingde/esim-local-manager) | 32 | **MIT** | C | `git clone --depth=1 https://github.com/Laiqingde/esim-local-manager.git` | MIT reference for Android root `lpac` QMI/QRTR direct eUICC control (useful for `android-agent/` / `android/helper/`). |
| [skyrocketingHong/EC25Toolbox](https://github.com/skyrocketingHong/EC25Toolbox) | 22 | AGPL-3.0 | Swift | `git clone --depth=1 https://github.com/skyrocketingHong/EC25Toolbox.git` | Clean-room reference only (AGPL-3.0) for EC25 macOS/Swift eUICC, SMS, GNSS, and call control. |

---

## 3. OpenWrt / Debian SIM, SMS & ModemManager Tools

| Repository | Stars | License | Language | Clone Command | Recommended Integration Point in `omni-sim-bridge` |
| --- | ---: | --- | --- | --- | --- |
| [4IceG/luci-app-sms-tool](https://github.com/4IceG/luci-app-sms-tool) | 163 | GPL-3.0 | HTML / Lua | `git clone --depth=1 https://github.com/4IceG/luci-app-sms-tool.git` | Clean-room reference for legacy OpenWrt `sms_tool` SMS/USSD/AT flows. |
| [4IceG/luci-app-sms-tool-js](https://github.com/4IceG/luci-app-sms-tool-js) | 85 | GPL-3.0 | JavaScript | `git clone --depth=1 https://github.com/4IceG/luci-app-sms-tool-js.git` | Reference for OpenWrt >= 21.02 LuCI JS integration alongside `adapters/debian/openwrt/omnisim.init`. |
| [bobbyunknown/openwrt-modemmanager-enhanced](https://github.com/bobbyunknown/openwrt-modemmanager-enhanced) | 5 | GPL-3.0 | Shell | `git clone --depth=1 https://github.com/bobbyunknown/openwrt-modemmanager-enhanced.git` | Auto device-path detection patterns for OpenWrt `ModemManager` (`adapters/debian/openwrt/`). |
| [ilblogdicristiangallo/luci-graphic-modemmanager](https://github.com/ilblogdicristiangallo/luci-graphic-modemmanager) | 1 | Unspecified | LuCI / Shell | `git clone --depth=1 https://github.com/ilblogdicristiangallo/luci-graphic-modemmanager.git` | Reference for dynamic `mmcli` LTE/5G band-lock inspection. |
| [noob4ik/openwrt-sms-archive](https://github.com/noob4ik/openwrt-sms-archive) | 0 | **MIT** | Go | `git clone --depth=1 https://github.com/noob4ik/openwrt-sms-archive.git` | MIT reference for lightweight OpenWrt SMS archiving synced to `omnisim-sms`. |
| [dmnvpro/openwrt-sms-tg-forwarder](https://github.com/dmnvpro/openwrt-sms-tg-forwarder) | 0 | **Unlicense** | Shell | `git clone --depth=1 https://github.com/dmnvpro/openwrt-sms-tg-forwarder.git` | Public-domain shell hook pattern for OpenWrt modem SMS forwarding events into `omnisim-daemon`. |

---

## 4. Rust VoWiFi, IKEv2, SIP & WebRTC Crates (and VoWiFi References)

| Repository | Stars | License | Language | Clone Command | Recommended Integration Point in `omni-sim-bridge` |
| --- | ---: | --- | --- | --- | --- |
| [webrtc-rs/webrtc](https://github.com/webrtc-rs/webrtc) | 5,212 | **Apache-2.0** | Rust | `git clone --depth=1 https://github.com/webrtc-rs/webrtc.git` | **Primary Rust WebRTC crate:** Replace Android-only `rtcmedia` path with cross-platform ICE/DTLS/SRTP/Opus media transport in a future `shared-core/crates/omnisim-webrtc/` crate. |
| [eisenzopf/rvoip](https://github.com/eisenzopf/rvoip) | 658 | **MIT** | Rust | `git clone --depth=1 https://github.com/eisenzopf/rvoip.git` | **Primary Rust SIP/VoIP stack (MIT):** Upgrade `SipBridge` from message formatter to full UDP/TCP/TLS SIP UA/trunk + SRTP media engine. |
| [Ground-Zerro/AtlasTunnel](https://github.com/Ground-Zerro/AtlasTunnel) | 29 | **MIT** | Rust | `git clone --depth=1 https://github.com/Ground-Zerro/AtlasTunnel.git` | MIT reference for IKEv2/IPsec tunnel state machine toward native Rust VoWiFi/ePDG support. |
| [rusticata/ipsec-parser](https://github.com/rusticata/ipsec-parser) | 24 | **Apache-2.0** | Rust | `git clone --depth=1 https://github.com/rusticata/ipsec-parser.git` | Apache-2.0 `nom`-based IKEv2 packet parser for diagnostics & future `omnisim-vowifi` crate. |
| [x-phone/xphone-rust](https://github.com/x-phone/xphone-rust) | 6 | **MIT** | Rust | `git clone --depth=1 https://github.com/x-phone/xphone-rust.git` | **Ultra-lightweight MIT SIP+RTP crate:** Zero heavy telephony deps; PCM frame channels ideal for `adapters/debian/omnisim-daemon/` and `shared-core/`. |
| [101t/fs-service](https://github.com/101t/fs-service) | 5 | **MIT** | Rust | `git clone --depth=1 https://github.com/101t/fs-service.git` | MIT REST-to-FreeSWITCH gateway reference for PBX SIP trunk provisioning (`docs/SIP.md`). |
| [ryfineZ/carrier-ims-for-pixel](https://github.com/ryfineZ/carrier-ims-for-pixel) | 2,284 | **Apache-2.0** | Kotlin | `git clone --depth=1 https://github.com/ryfineZ/carrier-ims-for-pixel.git` | Apache-2.0 CarrierConfig / IMS / VoLTE / VoWiFi reference for Android holder compatibility (`docs/COMPATIBILITY.md`). |
| [MddIdd/mdd-sim-gateway](https://github.com/MddIdd/mdd-sim-gateway) | 742 | GPL-3.0 | Python | `git clone --depth=1 https://github.com/MddIdd/mdd-sim-gateway.git` | Clean-room architecture reference only (GPL-3.0) for self-hosted SIM/eSIM VoWiFi + regional egress gateway. |
| [pagecat/vowifi_gateway](https://github.com/pagecat/vowifi_gateway) | 217 | **MIT** | Python | `git clone --depth=1 https://github.com/pagecat/vowifi_gateway.git` | **Top MIT VoWiFi→SIP gateway reference:** Clean ePDG + PC/SC reader + SIP/SMS bridge flow to guide a future Rust `omnisim-vowifi` daemon. |
| [iniwex5/VoWiFiX](https://github.com/iniwex5/VoWiFiX) | 195 | GPL-3.0 | Java | `git clone --depth=1 https://github.com/iniwex5/VoWiFiX.git` | Clean-room reference only (GPL-3.0) for Qualcomm baseband VoWiFi & roaming diagnostics. |

---

## Recommended Next-Stage Adoption Order

1. **`iebb/NekokoLPA2` (MIT, Dart)** + external **`estkme-group/lpac` CLI (AGPL-3.0 subprocess)** — quickest path to real eSIM profile management in `app-flutter/` and `adapters/debian/`.
2. **`x-phone/xphone-rust` (MIT, Rust)** or **`eisenzopf/rvoip` (MIT, Rust)** — turn `omnisim-core` SIP formatting into a live SIP/RTP gateway binary in `adapters/debian/omnisim-daemon/`.
3. **`pagecat/vowifi_gateway` (MIT, Python)** + **`rusticata/ipsec-parser` (Apache-2.0, Rust)** — prototype PC/SC + ePDG VoWiFi→SIP flows cleanly.
4. **`webrtc-rs/webrtc` (Apache-2.0, Rust)** — cross-platform remote call audio without relying solely on Android `rtcmedia`.
5. **`zyp846302291-creator/DJOneHub-iOS` (MIT)** & **`tianye1999/callpilot` (Apache-2.0)** — DJI 4G / Quectel EC20/EG25 USB modem adapters.
