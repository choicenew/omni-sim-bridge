# OmniSIM Bridge — Headless Server, Router & Relay Adapters

Unified guide to running the headless **OmniSIM Bridge** server mainline across **Docker Compose**, **Debian / OpenStick MSM8916**, **OpenWrt**, and **Cloudflare Workers**.

## Deployment Comparison

| Target | Location | Runtime / Process Manager | Default Ports | Persistent State | Best For |
| --- | --- | --- | --- | --- | --- |
| **Docker Compose** | `../Dockerfile`, `../deploy/docker-compose.yml` | `debian:bookworm-slim` (non-root UID 1000) | `8787/tcp` (API), `5060/udp` (SIP) | `./data:/data/state.json` | Fastest self-hosted setup on Linux/NAS/VPS |
| **Debian / OpenStick** | `debian/` (`omnisim-daemon`, `systemd/`) | `systemd` (`omnisim-daemon.service`) | `127.0.0.1:8787` (API), `0.0.0.0:5060/udp` (SIP) | `/var/lib/omnisim/` or `--state-file` | Quectel EC20, OpenStick MSM8916, ARM64/x86_64 boxes |
| **OpenWrt** | `openwrt/` (`Makefile`, `files/`), `debian/openwrt/` | `procd` + UCI (`/etc/config/omnisim`) | `8787/tcp` (API), `5060/udp` (SIP) | `/etc/config/omnisim` + state JSON | Static `musl` router deployments |
| **Cloudflare Relay** | `../relay-worker/` | Cloudflare Workers (`wrangler`) | HTTPS / WSS | Worker KV / edge signaling | Optional PushKit / APNs signaling & NAT traversal |

> `omnisim-daemon` is a **zero-external-crate** Rust binary wiring `omnisim-core`, `omnisim-sip-server`, `omnisim-notify`, `omnisim-vowlan`, `omnisim-vpn`, and `omnisim-esim` directly via path dependencies.

---

## Quick Start & Verify

### 1. Docker Compose

```sh
cd deploy
mkdir -p ./data && chown 1000:1000 ./data
docker compose up -d --build
curl -fsS http://127.0.0.1:8787/healthz
```

Useful env overrides in `deploy/docker-compose.yml`:
`OMNISIM_MODE` (`vowlan|relay|sip|ble`), `OMNISIM_SIP_ENABLED` (`true|false`), `OMNISIM_SIP_LISTEN` (`0.0.0.0:5060`), `OMNISIM_API_LISTEN` (`0.0.0.0:8787`), `OMNISIM_NETWORK_MODE` (`auto|wifi|cellular|hotspot`), `OMNISIM_STATE_FILE` (`/data/state.json`), `OMNISIM_LPAC_BIN` (`lpac`).

### 2. Debian / OpenStick MSM8916 (`systemd`)

```sh
cd adapters/debian/omnisim-daemon
cargo test && cargo build --release
./target/release/omnisim-daemon --health
./target/release/omnisim-daemon --self-test
```

Start the live daemon directly:

```sh
./target/release/omnisim-daemon \
  --mode vowlan \
  --sip-enabled true \
  --sip-listen 0.0.0.0:5060 \
  --api-listen 127.0.0.1:8787 \
  --state-file ./omnisim-state.json
```

See [debian/README.md](debian/README.md) for ARM64 cross-compilation, `systemd` unit installation, and DDNS hooks (`debian/ddns/ddns-hook.sh`).

### 3. OpenWrt (`procd` + UCI)

Build a static `musl` binary (e.g. `aarch64-unknown-linux-musl` or `mipsel-unknown-linux-musl`) or use the package feed definition in [openwrt/Makefile](openwrt/Makefile).

```sh
uci show omnisim
/etc/init.d/omnisim enable
/etc/init.d/omnisim start
curl -fsS http://127.0.0.1:8787/healthz
```

See [openwrt/README.md](openwrt/README.md) for OpenWrt packaging and UCI configuration details.

### 4. Cloudflare Relay (`relay-worker/`)

```sh
cd relay-worker
npm run check && npm test
npx wrangler deploy
```

---

## Live HTTP/1.1 Control API (`omnisim-daemon`)

Implemented in `adapters/debian/omnisim-daemon/src/api.rs` (default bind `127.0.0.1:8787`, JSON responses, secrets redacted from `/v1/state`):

| Method | Path | Purpose |
| --- | --- | --- |
| `GET` | `/healthz` | Liveness/health status (`status`, `mode`, `sip_enabled`, `sip_listen`, `network_mode`, `hotspot_ready`, `lpac_bin`, `uptime_secs`) |
| `GET` | `/v1/state` | Redacted daemon state snapshot (never exposes hotspot password, VPN secret token, or paired device tokens) |
| `POST` | `/v1/pair/import` | Import an `omnisim://pair?...` URI (`{"uri":"..."}`), validate via `PairingBundle::from_uri`, and persist atomically |
| `GET` | `/v1/notifications` | List currently aggregated notifications in `NotificationHub` |
| `POST` | `/v1/notifications/ingest` | Ingest a forwarded notification (`id`, `package_name`, `app_label`, `title`, `text`, `source_device_id`, `can_reply`, `reply_key`) |
| `POST` | `/v1/notifications/reply` | Route an inline quick reply (`id`, `text`, `replier_device_id`) back to `source_device_id` |
| `DELETE` | `/v1/notifications/<id>` | Dismiss a notification by ID and persist state |
| `POST` | `/v1/network/mode` | Set preferred routing policy (`{"mode":"auto|wifi|cellular|hotspot"}`) |
| `POST` | `/v1/sip/config` | Update optional local UDP SIP registrar settings (`enabled`, `listen`) |
| `POST` | `/v1/hotspot/config` | Update & validate hotspot `ssid`, `password`, and `upstream` (`cellular|wifi_bridge|auto`) |
| `POST` | `/v1/vpn/config` | Configure on-device VPN controller (`backend`, `controller_url`, `webui_url`, `secret_token`, `enabled`) |
| `POST` | `/v1/vpn/probe` | Execute a live HTTP probe against the configured VPN controller API |
| `GET` | `/v1/esim/profiles` | Query eUICC profiles via external `lpac` CLI (`SystemLpacRunner`); returns structured `503` if `lpac` is not installed |

---

## External Runtime Dependencies

`omnisim-daemon` compiles and passes all tests with zero third-party Rust crates, but specific hardware/proxy endpoints require external tools or services on the target host:

- **eSIM / eUICC (`GET /v1/esim/profiles`)**: requires external [`lpac`](https://github.com/estkme-group/lpac) binary (AGPL-3.0, invoked strictly as a subprocess via `--lpac-bin`).
- **Cellular Modem Control**: requires `ModemManager` (`mmcli`) and/or `libqmi-utils` (`qmicli`) on Debian/OpenWrt hosts with LTE modems (e.g. Quectel EC20 / MSM8916).
- **VPN Control (`POST /v1/vpn/probe`)**: requires a running local REST controller such as **Clash / mihomo** (`http://127.0.0.1:9090`), **V2Ray / Xray / v2rayA**, or a compatible custom WebUI endpoint.
- **VoWiFi / IPsec Inspection**: `iproute2` (`ip xfrm state` / `policy`) on Linux gateways.

---

## License

OmniSIM Bridge Source-Available Noncommercial License — Copyright (c) 2026 `choicenew`. All rights reserved. See [../LICENSE](../LICENSE) in the repository root.
