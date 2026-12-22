# OmniSIM Bridge Build & Install Guide

Concise copy-paste commands to build, install, and deploy every component of **OmniSIM Bridge**.

## 1. Android APK & Shizuku Helper (`android/`)

### Prerequisites
- JDK 17
- Android SDK (API 34/35) with `ANDROID_HOME` set, or `android/local.properties` copied from `android/local.properties.example`

### Build & Install
```bash
cd android
cp -n local.properties.example local.properties   # edit sdk.dir if needed
./gradlew :app:assembleDebug
adb install -r app/build/outputs/apk/debug/app-debug.apk
```

Optional: build the companion helper / client modules:
```bash
./gradlew :helper:assembleDebug :client:assembleDebug
```

### Enable Shizuku (Call-Audio Interception)
1. Install **Shizuku** on the Android SIM holder device (Android 11+ supports Wireless Debugging with no PC).
2. Start the Shizuku service and grant **OmniSIM / Tether** permission inside Shizuku.
3. On Xiaomi HyperOS / MIUI, enable **USB debugging (Security settings)** and allow **Service SMS** / notification listener fallback.
4. Exempt both Shizuku and the app from battery optimization.

## 2. iOS IPA (`ios/` — Xcode, AltStore, SideStore)

### Prerequisites
- macOS with Xcode 15+ (Swift 5.9+)
- Apple Developer account (free personal team works for local sideloading; paid team required for PushKit VoIP entitlements)

### Option A: Build & Run with Xcode
```bash
cd ios
open Tether.xcodeproj
```
1. Select the `Tether` target → **Signing & Capabilities** → choose your Team and a unique Bundle Identifier.
2. Connect your iPhone and press **Run (`⌘R`)**.

### Option B: Export Unsigned / Ad-Hoc IPA for AltStore / SideStore
```bash
cd ios
xcodebuild -project Tether.xcodeproj \
  -scheme Tether \
  -configuration Release \
  -destination 'generic/platform=iOS' \
  CODE_SIGNING_ALLOWED=NO \
  build

# Package .app into an .ipa
mkdir -p build/Payload
cp -r ~/Library/Developer/Xcode/DerivedData/Tether-*/Build/Products/Release-iphoneos/Tether.app build/Payload/
(cd build && zip -r ../OmniSIM-Tether.ipa Payload)
```
Transfer `OmniSIM-Tether.ipa` to your iPhone and install it with **AltStore** or **SideStore**.

## 3. Cloudflare Relay Worker (`relay-worker/`)

### Test Locally
```bash
cd relay-worker
npm run check && npm test
```

### Deploy to Cloudflare Workers
```bash
cd relay-worker
npx wrangler login
npx wrangler deploy
```
Optionally bind a KV namespace in `wrangler.toml` to persist PushKit tokens across worker restarts (otherwise the worker falls back to an in-memory `Map`).

## 4. SIP Gateway (`core-kotlin/` + `docs/SIP.md`)

### Run Kotlin Core Tests
```bash
cd core-kotlin
gradle test --no-daemon
```

### Connect a PBX / Softphone
1. Configure an endpoint on **Asterisk (`chan_pjsip`)** or **FreeSWITCH** with `ulaw` (`PCMU/8000`) and `opus` (`48000`) enabled.
2. Read `X-OmniSIM-Slot` (`0` or `1`) and `X-OmniSIM-Gen` headers in your dialplan for dual-SIM routing.
3. Full configuration snippets are in [`SIP.md`](SIP.md).

## 5. Validate Protocol Schema
```bash
jq empty protocol/schema/envelope.json
```
