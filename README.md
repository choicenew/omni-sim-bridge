# OmniSIM Bridge

**Turn a spare Android phone or 4G modem into a second phone usable from your iPhone, daily Android phone, desktop, or home router.**

Works directly over encrypted Bluetooth LE (**no server, no paid Apple account**), LAN/Hotspot, optional local SIP (parallel home ringing), or a self-hosted Docker / Debian / OpenWrt daemon.

**English** · **[简体中文](docs/README.zh-CN.md)** · **[Quick Start](docs/QUICK_START.md)**

<p align="center">
  <img src="docs/screenshots/keypad.png" width="150" alt="Keypad" />
  <img src="docs/screenshots/messages.png" width="150" alt="Messages & OTP" />
  <img src="docs/screenshots/recents.png" width="150" alt="Recents" />
  <img src="docs/screenshots/contacts.png" width="150" alt="Contacts" />
  <img src="docs/screenshots/link.png" width="150" alt="Link & Routing" />
</p>
<p align="center">
  <img src="docs/screenshots/keypad_sim2.png" width="150" alt="SIM 2 Guard & VoWLAN" />
  <img src="docs/screenshots/messages_quick_reply.png" width="150" alt="Cross-Device Quick Reply" />
  <img src="docs/screenshots/link_sip.png" width="150" alt="Local SIP & Multi-Device Ring" />
  <img src="docs/screenshots/link_vpn.png" width="150" alt="VPN Controller & Spam Shield" />
  <img src="docs/screenshots/link_pairing.png" width="150" alt="Pairing, Role & eSIM" />
</p>
<p align="center">
  <img src="docs/screenshots/link_mesh.png" width="150" alt="Multi-Node Mesh & Relay" />
  <img src="docs/screenshots/link_esim.png" width="150" alt="eSIM / lpac Pool" />
  <img src="docs/screenshots/link_esim_add.png" width="150" alt="Add eSIM Profile Dialog" />
  <img src="docs/screenshots/link_sip_trunk.png" width="150" alt="SIP Trunk Summary" />
  <img src="docs/screenshots/link_keepalive.png" width="150" alt="Keep-Alive & Diagnostics" />
</p>
<p align="center"><sub>All 15 unique UI views rendered from <code>app-flutter/</code> (Flutter 3.50 + decoupled <code>material_ui</code>)</sub></p>

---

## What It Does

### Real Calls, SMS & OTP From Your Spare SIM
- **Native iOS CallKit**: incoming and outgoing calls on the system call screen with mute, speaker, Bluetooth headset, DTMF, and dual-SIM selection.
- **Two-way Call Audio**: Shizuku call-audio bridge on the Android holder forwarding Opus in memory (never recorded to disk); audio mode resets automatically on hangup so ringtone/SMS volume is never left ducked.
- **Dual-SIM SMS & OTP**: replies stay on the original SIM slot; OTP codes are extracted into one-tap copy chips with cross-node deduplication and JSON backup.
- **Inactive-SIM Hard Guard**: blocks outbound calls/SMS on inactive or unregistered slots to prevent silent fallback billing on the wrong SIM.

### Multi-Device Home Ringing & Continuity
- **Optional Local SIP (`0.0.0.0:5060`)**: multiple home phones/desktops register locally, ring in parallel, and cancel other legs on first answer.
- **App-Controlled Routing**: switch between `Auto` / `Wi-Fi Only` / `Cellular Only` / `Hotspot LAN`; hotspot supports **secondary Wi-Fi sharing** (`WifiBridge`) without burning cellular data.
- **Wi-Fi Sync & Hotspot Password Control**: sync primary device Wi-Fi credentials to the SIM holder and remotely update its hotspot password.
- **Cross-Device Notifications & Quick Reply**: native Android `NotificationListenerService` + `RemoteInput` forwards notifications so you can reply from another device.

### Multi-eSIM & Router Extensions
- **STK Remote eSIM Switching (Android)**: wake screen, switch profile via SIM Toolkit menu, sleep, and verify ICCID registration.
- **Unlimited Multi-eUICC Pool**: manage multiple eUICC chips isolated by `EID` with tags, regions, favorites, search, and pagination (backed by external `lpac` CLI).
- **Optional VPN Controller**: control an existing Clash/mihomo or V2Ray/Xray REST/WebUI endpoint.
- **Loadable Optional Modules**: clipboard sync, notification hub, eSIM, VPN, VoWiFi, hotspot sync, and spam filter (`spam_filter`) can each be toggled independently without affecting core calls or SMS.

### Recommended Companion: Caller ID & Spam Shield ([YourCallYourRule](https://github.com/choicenew/yourcallyourrule))
- **Recommended install**: pair OmniSIM Bridge with **[YourCallYourRule](https://github.com/choicenew/yourcallyourrule)** ([full feature & integration guide](docs/YOURCALLYOURRULE.md)) for on-device regex blacklist/whitelist, rule subscriptions, dual-SIM rules, STIR/SHAKEN checks, QuickJS plugins, and WebDAV sync.
- **Standard Open Contract ([`omnisim.spam.v1`](protocol/schema/spam-provider.md))**: any compatible app can be used for both **lookup (`spam.check` / `spam.verdict`)** and **user labeling/annotation (`spam.label` / `spam.label_ack`)** without hard-coding one vendor:
  - **PluginJS (`PluginResultChannel`)**: `parse_ycyr_plugin_result` matches YourCallYourRule's real QuickJS plugin output (`source`, `sourceLabel`, `predefinedLabel`, `action`, `count`).
  - **Android Native IPC (`ContentProvider`)**: standard exported authority (default `com.yours.yourcallyourrule.omnisim.spam`) — `content://<authority>/v1/check?number=<num>&sim=<slot>` for lookup and `content://<authority>/v1/label` for write-back labeling (no on-device HTTP server required).
  - **Local rules & optional generic HTTP**: `LocalSpamFilter` supports dual-SIM rules + `apply_label`, and `query_third_party_spam` / `label_third_party_spam` support self-hosted HTTP endpoints (note: YourCallYourRule itself is local-first and does **not** run an HTTP server).
  - **Fail-open by design**: timeouts or errors return `unknown` so legitimate calls are never dropped.

---

## Quick Install

Download the right package for each device role from [GitHub Releases](https://github.com/choicenew/omni-sim-bridge/releases):

### 1. Pick the Right Role

| Role | Device | Download |
| --- | --- | --- |
| **SIM Holder (`sim_holder`)** | Spare Android phone holding the SIM | `OmniSIM-Android-Host.apk` |
| **Primary (`primary`)** | Your daily phone | iPhone: `OmniSIM-iOS-unsigned.ipa`<br>Android: `OmniSIM-Android-Client.apk` |
| **Client (`client`)** | Desktop / extra phone | `OmniSIM-Desktop-Windows-x64.zip`<br>`OmniSIM-Desktop-macOS.zip`<br>`OmniSIM-Desktop-Linux-x86_64.tar.gz` |
| **Server / Router** | Docker / Debian / OpenWrt | `deploy/docker-compose.yml` or<br>`OmniSIM-openwrt-x86_64-musl.tar.gz`<br>`OmniSIM-linux-x86_64.tar.gz` |

> Switching daily phones needs no re-flashing: select **`Primary`** when pairing the new phone; the old one drops to `Client`.

### 2. Mobile Setup (Two Phones)

1. Install **`OmniSIM-Android-Host.apk`** on the spare Android phone, set it as the default dialer, and enable **Shizuku** for two-way call audio (or run `sh scripts/activate-host.sh` over USB).
2. On your daily phone:
   - **iPhone**: sideload **`OmniSIM-iOS-unsigned.ipa`** via **SideStore**, **AltStore**, or **Sideloadly** (works with a free Apple ID; refresh every 7 days).
   - **Android**: install **`OmniSIM-Android-Client.apk`**.
3. Open both apps and scan the QR code to pair (on camera-less desktops, paste `omnisim://pair?...` or enter IP + port + 6-digit code).

### 3. Optional Self-Hosted Daemon (Docker Compose)

```bash
mkdir -p ./data && chown 1000:1000 ./data
docker compose -f deploy/docker-compose.yml up -d
curl -fsS http://127.0.0.1:8787/healthz
```

For public TURN relay testing, add `--profile webrtc`, configure `deploy/turnserver.conf`, and verify with `node scripts/test-turn-media.js <ip> 3478`. See [`adapters/openwrt/README.md`](adapters/openwrt/README.md) for OpenWrt and [`adapters/README.md`](adapters/README.md) for Debian/systemd.

---

## First-Time Acceptance Checklist

1. Confirm pairing, device roles, SIM slot numbers, signal, and battery on both phones.
2. Send a test SMS and verify reply stays on the same SIM slot; place a test call and confirm two-way audio + normal ringtone volume after hangup.
3. For lock-screen ringing: keep the iOS app alive in background (do not force-swipe closed) for BLE wake; on Android complete the 4 OEM keep-alive items and use **Test Lock-Screen Call (5s)**.
4. If running the daemon: verify `GET /healthz` returns `ok` and `data/state.json` persists across container restarts.

---

## Compatibility & Real Limits

| Capability | Actual Condition / Limit |
| --- | --- |
| **Android + iOS BLE Calling & SMS** | Working today. Call audio depends on the Android ROM allowing call-audio interception ([`docs/COMPATIBILITY.md`](docs/COMPATIBILITY.md)). |
| **Free iOS Sideload Background Wake** | Works over **BLE** only (do not force-kill the app). PushKit wake after force-kill requires a paid Apple Developer account. |
| **CarPlay Messaging** | Requires a paid Apple CarPlay entitlement not included in unsigned IPAs. |
| **Desktop Apps (Windows / macOS / Linux)** | Preview: connects to a running `omnisim-daemon`; falls back to demo mock state when offline. |
| **eSIM / Modem / VPN Control** | Requires external `lpac`, `mmcli`/`qmicli`, or a running Clash/mihomo or V2Ray/Xray controller API. |

---

## Repository Layout

```text
android/        Android Gradle project (:app host APK, :client primary APK, :helper Shizuku bridge)
ios/            iOS Xcode project (Tether.xcodeproj — native CallKit / BLE / Opus)
app-flutter/    Windows / macOS / Linux Flutter desktop app
adapters/       Debian / OpenWrt static omnisim-daemon & UCI/procd scripts
shared-core/    Shared Rust core (12 modular crates — see shared-core/README.md)
relay-worker/   Optional Cloudflare Workers signaling & PushKit relay
protocol/       Canonical envelope schema & cross-platform contract
deploy/         Docker Compose & coturn config templates
scripts/        activate-host.sh & STUN Binding probe script
docs/           Quick start, compatibility, SIP, eSIM & module docs
```

## More Docs

- [Quick Start (Chinese, Roles & Troubleshooting)](docs/QUICK_START.md)
- [Android Modules](android/OMNISIM_MODULES.md) · [Server / OpenWrt](adapters/README.md) · [Rust Core](shared-core/README.md) · [Desktop App](app-flutter/README.md)
- [SIP Guide](docs/SIP.md) · [Local SIP & eSIM](docs/LOCAL_SIP_AND_ESIM.md) · [Compatibility](docs/COMPATIBILITY.md)

## Sponsorship & License

- Help bring official signed builds to the **Apple App Store** and **Google Play** via GitHub Issues (contact **`choicenew`**).
- **Source-Available, Noncommercial — All Rights Reserved (`choicenew`)**: see [`LICENSE`](LICENSE). Third-party upstream components retain their original licenses; see [`NOTICE`](NOTICE).
