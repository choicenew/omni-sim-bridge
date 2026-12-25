# YourCallYourRule Integration Guide · 集成指南

<p align="center">
  <img src="screenshots/yourcallyourrule/ycyr_elite_home_dark.png" width="180" alt="YourCallYourRule Home (Dark)" />
  <img src="screenshots/yourcallyourrule/ycyr_elite_home_light.png" width="180" alt="YourCallYourRule Home (Light)" />
  <img src="screenshots/yourcallyourrule/ycyr_elite_home_zh.png" width="180" alt="YourCallYourRule Home (Chinese)" />
</p>
<p align="center">
  <img src="screenshots/yourcallyourrule/callshield_shield_dark.png" width="140" alt="Call Shield (Dark)" />
  <img src="screenshots/yourcallyourrule/callshield_shield_light.png" width="140" alt="Call Shield (Light)" />
  <img src="screenshots/yourcallyourrule/callshield_history_dark.png" width="140" alt="Blocked Call History" />
  <img src="screenshots/yourcallyourrule/callshield_settings_dark.png" width="140" alt="Overlay & Sync Settings" />
</p>
<p align="center"><sub>Main <code>EliteHomePage</code> (top) & <code>CallShieldApp</code> flavor (bottom) from <code>choicenew/yourcallyourrule</code> (Flutter 3.50 + <code>material_ui</code>)</sub></p>

<p align="center">
  <img src="screenshots/yourcallyourrule/app_logo.png" alt="YourCallYourRule brand logo" width="72" />
  <img src="screenshots/yourcallyourrule/brand_splash.png" alt="YourCallYourRule wordmark" width="180" />
</p>

---

## 1. Overview · 概述

**[YourCallYourRule](https://github.com/choicenew/yourcallyourrule)** is a local-first, highly customizable Android call/SMS screening companion app that integrates with **OmniSIM Bridge** via the open **`omnisim.spam.v1`** contract ([`protocol/schema/spam-provider.md`](../protocol/schema/spam-provider.md)).

- **Google Play (Stable)**: `com.yours.yourcallyourrule` ([Store](https://play.google.com/store/apps/details?id=com.yours.yourcallyourrule) · [Beta](https://play.google.com/apps/testing/com.yours.yourcallyourrule))
- **Community**: [Telegram Channel](https://t.me/yourcallyourrule) · [Telegram Group](https://t.me/+GHoPy6xwQEU1ZThh)
- **SMS Filtering Note**: Due to Google Play policy restrictions, the Play Store build excludes SMS filtering; full SMS filtering is provided in GitHub Releases builds (the two flavors cannot be installed side-by-side).

**[YourCallYourRule](https://github.com/choicenew/yourcallyourrule)** 是一款本地优先、高度可定制的 Android 来电与短信拦截伴侣应用，通过开放的 **`omnisim.spam.v1`** 契约（见 [`protocol/schema/spam-provider.md`](../protocol/schema/spam-provider.md)）与 **OmniSIM Bridge** 互通。

---

## 2. Core Features · 核心功能

| Feature / 功能 | Details / 说明 |
| --- | --- |
| **Regex Blacklist & Whitelist / 正则黑白名单** | Manage allowed and blocked numbers with regular expression matching for complex rules. / 支持使用正则表达式定义复杂的黑白名单规则。 |
| **Rule Import/Export & Subscriptions / 规则导入导出与在线订阅** | Export/share rule sets and subscribe to remote blocklist URLs for automatic updates. / 支持导出分享规则集及通过 URL 订阅在线黑名单。 |
| **Dual-SIM Rules / 双卡识别规则** | Apply distinct screening rules depending on which SIM card receives the call. / 根据接收来电的 SIM 卡应用差异化规则。 |
| **Flexible Blocking Actions / 灵活拦截操作** | Hang up, mute/silence, or answer-and-hang-up blocked calls. / 支持挂断、静音或接听后立即挂断。 |
| **STIR/SHAKEN Verification / 来电认证** | Leverages STIR/SHAKEN caller ID verification in supported regions (e.g. North America). / 在北美等支持地区集成 STIR/SHAKEN 来电显示验证。 |
| **QuickJS Plugin System / QuickJS 插件系统** | Run custom JavaScript lookup plugins (`plugintemplate/*.js`) and develop/test them headlessly via `plugindemo` + `SKILL.md` without an Android emulator. / 支持自定义 JS 查询插件，可通过 `plugindemo` 与 `SKILL.md` 在本地 QuickJS 无模拟器环境下开发和单测。 |
| **Cloud Backup & Restore / 云端备份与恢复** | Supports **WebDAV**, **Google Drive**, and **OneDrive**. / 支持 WebDAV、Google Drive 和 OneDrive 备份恢复。 |
| **Local-First Privacy / 本地优先隐私** | All rules and data stay on-device; the app ships **no built-in online number database**. / 所有数据均在本地管理，不内置在线号码数据库。 |

---

## 3. `omnisim.spam.v1` Standard Package Integration · 标准包集成

In `yourcallyourrule`, the integration lives in `packages/spam_provider_bridge/` and follows a strict protocol/hub/driver split:

- `pyro_spam_provider_bridge_protocol/` — pure Dart contract models (`SpamProviderContract`, `SpamLabelSubmission`) and `SpamProviderDelegate` interface.
- `pyro_spam_provider_bridge_hub/` — stateless `SpamProviderBridgeHub` with **fail-open** semantics (never drops legitimate calls on error/timeout).
- `pyro_spam_provider_bridge_driver/` — platform drivers for Android native IPC (`OmniSimSpamContentProvider`) and optional desktop loopback HTTP (`LocalSpamHttpServer`).

```dart
SpamProviderBridgeHub.instance.registerDelegate(myCoordinatorDelegate);
SpamProviderBridgeDriver.attach();
```

### Unified Semantics · 统一语义

- `verdict`: `"allow" | "silence" | "block" | "unknown"` (precedence: `allow` overrides `block` > `silence` > `unknown`).
- `sim_slot`: optional `0` or `1` for dual-SIM separation.
- **Fail-open rule**: timeouts, missing data, or unreachable providers always return `unknown`.

### A. Android Native IPC (`ContentProvider`)

No HTTP server is opened on Android. `OmniSimSpamContentProvider` is exported with `${applicationId}.omnisim.spam`:

- **Main app authority**: `content://com.yours.yourcallyourrule.omnisim.spam`
- **CallShield flavor authority**: `content://com.pyro.callshield.omnisim.spam`

1. **Query (lookup)**
   - URI: `content://com.yours.yourcallyourrule.omnisim.spam/v1/check?number=<normalized>&sim=<slot>`
   - Returns a 1-row `MatrixCursor` with columns: `verdict`, `label`, `score`, `source`.
   - Lookup order: live Flutter delegate (`MethodChannel`, `800ms` fail-open timeout) → persisted `SharedPreferences` (`omnisim_spam_labels`) cold-start fallback → `unknown`.
2. **Insert (label / annotate)**
   - URI: `content://com.yours.yourcallyourrule.omnisim.spam/v1/label`
   - `ContentValues`: `number`, `verdict`, `label`, `note`, `sim_slot`, `reporter`.
   - Writes immediately to `SharedPreferences` for cold-start safety and forwards to the live delegate when attached.
   - `update(...)` delegates to `insert(...)`; `delete(...)` is a no-op returning `0`.

### B. Desktop Loopback HTTP (`LocalSpamHttpServer`)

For desktop platforms (`macOS / Linux / Windows`), `LocalSpamHttpServer` binds strictly to `127.0.0.1` (passing `port: 0` requests an OS-assigned ephemeral port):

- Optional auth: `Authorization: Bearer <apiToken>` when `apiToken` is configured.
- **Query**: `GET http://127.0.0.1:<port>/v1/check?number=<normalized>&sim=<slot>` → `200 OK` JSON verdict.
- **Label**: `POST http://127.0.0.1:<port>/v1/label` → `201 Created` (`{"ok": true}`) or `422 Unprocessable Entity` (`{"ok": false}`).

> On Android, prefer `OmniSimSpamContentProvider` over HTTP (OS-managed, cold-start safe, zero open ports).

### C. QuickJS PluginJS (`PluginResultChannel`)

Matches YourCallYourRule's `plugintemplate/*.js` contract:

- Entrypoint: `generateOutput(phone, national, e164, reqId)`
- Callback: `handleResponse(response)`
- Result emission: `sendMessage('PluginResultChannel', JSON.stringify(...))`

```json
{
  "requestId": "req-1",
  "success": true,
  "source": "My Plugin",
  "sourceLabel": "Scam",
  "predefinedLabel": "Fraud Scam Likely",
  "action": "block",
  "count": 42
}
```

Mapping into OmniSIM `SpamVerdict`:
- `"block"` / `"reject"` → `block`
- `"silence"` / `"mute"` → `silence`
- `"allow"` / `"whitelist"` → `allow`
- Any other value or `success: false` → `unknown` (fail open)

### D. OmniSIM Protocol Envelope Events · 协议信封事件

- `spam.check` — request lookup for an incoming/outgoing number
- `spam.verdict` — lookup verdict returned to UI / call router
- `spam.label` — user-submitted label/annotation from OmniSIM UI
- `spam.label_ack` — confirmation from the provider/daemon

---

## 4. Related Files · 相关文档

- [`protocol/schema/spam-provider.md`](../protocol/schema/spam-provider.md) — normative `omnisim.spam.v1` contract
- [`docs/INTEGRATION.md`](INTEGRATION.md) — general OmniSIM Bridge integration guide
- [`docs/REFERENCE_INTEGRATION_MATRIX.md`](REFERENCE_INTEGRATION_MATRIX.md) — ecosystem integration matrix
- Upstream source: [`choicenew/yourcallyourrule`](https://github.com/choicenew/yourcallyourrule) (`packages/spam_provider_bridge/`)
