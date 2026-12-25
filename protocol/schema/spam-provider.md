# Open Spam Provider Contract (`omnisim.spam.v1`)

> License: `LicenseRef-OmniSIM-Noncommercial` (All rights reserved — `choicenew`).

A single, open contract for **caller-ID lookup and user labeling/annotation** shared between **OmniSIM Bridge** and compatible companion apps such as **[YourCallYourRule](https://github.com/choicenew/yourcallyourrule)**.

Any provider implementing one or more of the three transports below can be queried and annotated by OmniSIM Bridge simultaneously.

---

## 1. Unified Semantics

| Field | Type | Description |
| --- | --- | --- |
| `number` | `string` | Normalized E.164 or digit+`+` phone number |
| `sim_slot` | `u8` (optional) | `0` or `1` for dual-SIM Work/Personal separation |
| `verdict` | `"allow" \| "silence" \| "block" \| "unknown"` | Screening verdict (`allow` overrides `block` > `silence` > `unknown`) |
| `label` | `string` (optional) | Human-readable tag (e.g. `"Scam"`, `"Courier"`, `"Bank"`) |
| `score` | `u8` (optional) | Risk score `0..100` |
| `note` | `string` (optional) | Optional user annotation when reporting/labeling |
| `source` | `string` | Provider identifier (e.g. `"yourcallyourrule"`, `"local_rule"`) |

Fail-open rule: **timeouts or unreachable providers must return `unknown`**, never accidentally dropping legitimate calls.

---

## 2. Supported Transports

### A. PluginJS Contract (matches YourCallYourRule `plugintemplate/*.js`)

Compatible directly with YourCallYourRule's QuickJS plugin format:
- Entrypoint: `generateOutput(phone, national, e164, reqId)`
- Callback: `handleResponse(response)`
- Result channel (`PluginResultChannel`):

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
- `action`: `"block"` / `"reject"` → `block`; `"silence"` / `"mute"` → `silence`; `"allow"` / `"whitelist"` → `allow`; otherwise `unknown`.
- `success: false` → fails open to `unknown`.

### B. Android Native IPC Contract (`ContentProvider`)

No HTTP server needed on-device. A provider app exports a `ContentProvider` with a documented authority (default for YourCallYourRule: `com.yours.yourcallyourrule.omnisim.spam`).

1. **Query (lookup):**
   - URI: `content://<authority>/v1/check?number=<normalized>&sim=<slot>`
   - Returns a 1-row `Cursor` with columns: `verdict`, `label`, `score`, `source`.
2. **Label / Annotate (write-back):**
   - URI: `content://<authority>/v1/label`
   - `ContentResolver.insert(...)` with `ContentValues`: `number`, `verdict`, `label`, `note`, `sim_slot`, `reporter`.
   - Returns a URI acknowledging the stored label (or `null` if rejected/read-only).

> Recommended Android manifest protection: declare a signature or custom normal permission, or enforce allowlisted caller packages inside `ContentProvider.query`/`insert`.

### C. Generic Self-Hosted HTTP Contract (optional)

For desktop, Linux/OpenWrt routers, or self-hosted lookup bridges (note: **YourCallYourRule itself is local-first and does NOT run an HTTP server**):

- **Query:** `GET <endpoint>/v1/check?number=<normalized>&sim=<slot>`
  - Optional header: `Authorization: Bearer <token>`
  - Response `200 OK`: `{"verdict": "allow|silence|block|unknown", "label": "...", "score": 95}`
- **Label / Annotate:** `POST <endpoint>/v1/label`
  - Optional header: `Authorization: Bearer <token>`
  - Body: `{"number": "+15550999", "verdict": "block", "label": "Telemarketer", "note": "...", "sim_slot": 1}`

---

## 3. Protocol Envelope Events (`protocol/schema/envelope.json`)

- `spam.check` — request lookup for an incoming/outgoing number
- `spam.verdict` — lookup result returned to UI/call router
- `spam.label` — user-submitted label/annotation from OmniSIM UI
- `spam.label_ack` — confirmation from the provider/daemon
