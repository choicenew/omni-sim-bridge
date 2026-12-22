# Local SIP Registrar, Network Routing & eSIM (`lpac`) Architecture

Design guide for **OmniSIM Bridge** Wave 6+ covering:
1. **Optional local SIP registrar & parallel-ringing forking** (toggleable per device, Wi-Fi/LAN hotspot sync, cancel-on-first-answer)
2. **App-level network routing control** (`auto` / `wifi_only` / `cellular_only` / `hotspot_lan`)
3. **Reusable MIT patterns from [`x-phone/xphone-rust`](https://github.com/x-phone/xphone-rust) and [`iebb/NekokoLPA2`](https://github.com/iebb/NekokoLPA2)** + external `estkme-group/lpac` CLI subprocess integration

---

## 1. Optional Local SIP Registrar & Parallel-Ringing Forking

SIP is **strictly optional** in OmniSIM Bridge (`sip_enabled: bool` in `shared-core/crates/omnisim-sip-server`, `--sip-enabled <true|false>` in `adapters/debian/omnisim-daemon`, and the **Local SIP & Multi-Device Ring** toggle in `app-flutter/`). When disabled, calls continue over BLE, VoWLAN/Tailscale, or Cloudflare Relay with zero SIP overhead.

### Multi-Device Registration Table
When enabled on a host node (Android holder, Debian EC20/OpenStick, or OpenWrt router), the local registrar tracks home devices keyed by Address of Record (AOR) / `sim_slot`:

| Field | Purpose |
| --- | --- |
| `aor` / `sim_slot` | Line identifier (e.g., `sip:sim1@local.omnisim`, slot `0` or `1`) |
| `device_id` | Stable client device ID (`iphone-main`, `ipad-desk`, `mac-office`, `sip-deskphone`) |
| `contact_uri` | Reachable Wi-Fi LAN / Hotspot / Tailscale SIP URI |
| `expires_secs` & `registered_at_ms` | TTL for automatic pruning (`prune_expired(now_ms)`) |

### Parallel Ringing & Cancel-on-First-Answer
1. **Incoming cellular call arrives** on the holder (`call_id`, `from_uri`, `sim_slot`).
2. **Forking**: `LocalSipRegistrar::fork_incoming_invite(aor, call_id, from_uri)` emits one `INVITE` leg per active non-expired contact in the AOR table, each with a **unique RFC 3261 `Via` `branch` ID** (`z9hG4bK-...`).
3. **First answer wins**: As soon as any device returns `200 OK`, `winner_answered(call_id, winning_device_id)` pins the media path to that device's `call_id` + `generation` and generates `CANCEL` requests for **every other ringing leg**.
4. **Wi-Fi / LAN Hotspot sync**: When the host phone creates a Wi-Fi Hotspot or joins the same home Wi-Fi, clients automatically re-`REGISTER` with the updated local IPv4 address (no cloud relay required).

---

## 2. App-Level Network Routing Control

Every call setup consults a single deterministic routing policy (`NetworkMode` + `NetworkState`):

| `NetworkMode` | Behavior |
| --- | --- |
| `auto` | Prefers local `VoWlan` / `Sip` when Wi-Fi or Hotspot is up (if `sip_enabled`); falls back to `Ble` or `Relay` when roaming on cellular. |
| `wifi_only` | Allows `VoWlan` / `Sip` / `Ble` over Wi-Fi/LAN only; blocks cellular data egress. |
| `cellular_only` | Uses cellular-backed `Relay` (or local `Ble` proximity link); skips Wi-Fi/LAN VoWLAN attempts. |
| `hotspot_lan` | Targets the holder's local Hotspot subnet for direct zero-server `VoWlan` / local `Sip` traffic. |

---

## 3. Real Reusable Patterns from Inspected MIT Repositories

Both repositories were shallow-cloned and audited under `/tmp/next-stage` (deleted after audit).

### A. `x-phone/xphone-rust` (MIT, Rust 2021, v0.6.0)

`xphone-rust` is a clean MIT SIP/RTP library designed around event-driven calls and direct peer-to-peer SIP trunking.

| Module / File | Key Pattern Worth Adopting |
| --- | --- |
| `src/trunk/server.rs`, `src/trunk/dialog.rs`, `src/trunk/auth.rs`, `src/trunk/util.rs` | **`Server` trunk host mode** — listens directly for trusted peer `INVITE` traffic without requiring an external PBX. Implements `DialogMap` with `SETUP_TTL` (30s), `ACTIVE_TTL` (4h), and `REAP_INTERVAL` (10s) background reaping, plus `ensure_to_tag`, `generate_branch`, `generate_tag`, and `uuid_v4`. |
| `src/sip/ua.rs`, `src/sip/transaction.rs`, `src/sip/message.rs`, `src/sip/conn.rs` | Complete SIP UA, transaction state machine, and UDP/TCP/TLS (`rustls`) framing. |
| `src/codec/` (`pcmu.rs`, `pcma.rs`, `g722.rs`, `opus_codec.rs`, `g729_codec.rs`) | Feature-gated codec stack (`opus-codec`, `g729-codec`) so base builds stay lightweight while production nodes enable Opus. |
| `src/rtp` / `src/rtcp.rs`, `src/jitter.rs`, `src/srtp.rs`, `src/dtmf.rs`, `src/ice.rs`, `src/stun.rs`, `src/turn.rs` | Built-in jitter buffer, SRTP (AES/SHA1/HMAC), DTMF, and STUN/TURN/ICE helpers for NAT traversal. |
| `src/mock/` (`call.rs`, `dialog.rs`, `phone.rs`, `transport.rs`) | Clean mock transport/dialog suite for deterministic unit tests without live network sockets. |
| `testutil/docker/` (Asterisk `pjsip.conf` + `coturn`) | Ready-to-run Docker integration harness for validating SIP trunking & TURN relay interoperability. |

**Note on dependencies:** `xphone-rust`'s `Cargo.toml` pulls in `tokio`, `crossbeam-channel`, `rustls`, `aes`, `hmac`, `sha1`, `md5`, `quick-xml`, etc. Keep `shared-core/crates/omnisim-sip-server` **zero-dep** for fast offline unit tests and C-ABI embedding, and introduce `xphone` only inside an optional feature flag or dedicated `omnisim-sip-daemon` binary crate in the next stage.

### B. `iebb/NekokoLPA2` (MIT, Dart/Flutter, v2.10.0)

`NekokoLPA2` is an MIT cross-platform Flutter LPA supporting removable eUICCs, BLE/CCID readers, Android OMAPI/QRTR, and even iOS VoWiFi!

| Module / Directory | Key Pattern Worth Adopting |
| --- | --- |
| `lib/adapter/euicc_adapter.dart`, `composite_adapter.dart` | Pluggable eUICC transport abstraction unifying multiple card backends behind one Dart interface. |
| `lib/adapter/ccid/ccid_adapter.dart`, `lib/adapter/omapi/omapi_adapter.dart`, `lib/adapter/qrtr/qrtr_reader_adapter.dart`, `lib/adapter/ble/` | Concrete transport adapters for USB CCID readers, Android OMAPI (with `omapi_safety.dart`), Qualcomm QRTR, and BLE smartcard accessories. |
| `lib/logic/profile_manager.dart`, `profile_state_transition.dart`, `profile_download_session.dart`, `profile_download_retry.dart`, `download_checks.dart` | Clean separation of eSIM profile lifecycle state transitions, pre-download checks, and retry logic. |
| `lib/devtools/es10_registry.dart`, `apdu_command.dart`, `tlv_decoder_page.dart`, `card_report.dart` | Structured APDU/ES10 diagnostics and card capability reporting models. |
| `lib/vowifi/`, `lib/vowifi_sms/`, `local_packages/proletarius_vowifi/` | Flutter plugin wrapper (`VowifiCalls.swift`, `VowifiAudio.swift`, `VowifiRecoveryPolicy.swift`, `VowifiSecrets.swift`) showing how to bridge a VoWiFi engine into iOS CallKit + Flutter cleanly. |
| `lib/l10n/app_localizations_*.dart` | Ready-made pattern for multi-language Flutter localization (including `en`, `zh`, `ar`). |

---

## 4. External `estkme-group/lpac` CLI Subprocess Integration

Because `estkme-group/lpac` is **AGPL-3.0**, `omni-sim-bridge` **never links or copies `lpac` source code**. Instead, `shared-core/crates/omnisim-esim` and `adapters/debian/omnisim-daemon` (`--lpac-bin <path>`) invoke `lpac` strictly as an **external OS subprocess** and parse its JSON stdout envelope:

```json
{"type":"lpa","payload":{"code":0,"data":[{"iccid":"89...","state":"enabled","profileNickname":"Home","serviceProviderName":"Carrier"}]}}
```

Standard commands built by `omnisim-esim`:
- `lpac chip info`
- `lpac profile list`
- `lpac profile enable <iccid>` / `lpac profile disable <iccid>`
- `lpac profile delete <iccid>`
- `lpac profile nickname <iccid> <name>`
- `lpac profile download -s <smdp_address> -m <matching_id>`

Backends on Debian / OpenStick / OpenWrt are selected via standard `lpac` environment variables (e.g., `LPAC_APDU=qmi`, `LPAC_APDU=mbim`, `LPAC_APDU=at`, or `LPAC_APDU=pcsc`).

---

## 5. Implementation Roadmap

1. **Zero-dep core & UI (Wave 6 — current):** `omnisim-sip-server` (routing + `LocalSipRegistrar` + cancel-on-answer), `omnisim-esim` (`lpac` command builder + JSON parser), `--sip-enabled` / `--network-mode` / `--lpac-bin` flags in `omnisim-daemon`, and interactive Link tab controls in `app-flutter/`.
2. **Live SIP/RTP transport (Wave 7):** Feature-gated `xphone` integration in `omnisim-daemon` for real UDP/TCP/TLS SIP sockets, digest auth, and Opus/PCMU RTP relay.
3. **Real eUICC management (Wave 7):** Hook `omnisim-esim`'s `LpacRunner` to `std::process::Command` in `omnisim-daemon` and expose profile list/switch/download endpoints to `app-flutter/` using `NekokoLPA2` state-transition patterns.
