# OmniSIM Bridge — Debian / OpenStick MSM8916 / OpenWrt Adapter

Zero-dependency Rust daemon (`omnisim-daemon`) plus service definitions and DDNS hooks for running OmniSIM Bridge on headless Linux LTE gateways (Quectel EC20 on Debian, OpenStick MSM8916, and OpenWrt routers).

## Layout

- `omnisim-daemon/` — standalone Rust CLI crate depending only on `../../../shared-core/crates/omnisim-core`
- `systemd/omnisim-daemon.service` — hardened systemd unit for Debian / OpenStick
- `openwrt/omnisim.init` — OpenWrt `procd` init script (`/etc/init.d/omnisim`)
- `ddns/ddns-hook.sh` — env-var driven DDNS updater template (`cloudflare`, `alidns`, `dnspod`)

## Build & Verify

```bash
cd adapters/debian/omnisim-daemon
cargo test
cargo build --release
./target/release/omnisim-daemon --version
./target/release/omnisim-daemon --health --mode vowlan
./target/release/omnisim-daemon --health --sip-enabled false --network-mode wifi --lpac-bin /usr/local/bin/lpac
./target/release/omnisim-daemon --health --sip-listen 192.168.43.1:5060
./target/release/omnisim-daemon --self-test --mode vowlan
```

### CLI Flags

- `--mode <vowlan|relay|sip|ble>` — active transport mode (default: `vowlan`)
- `--sip-enabled <true|false>` — toggle optional local SIP server (default: `true`)
- `--sip-listen <addr:port>` — local SIP registrar bind address (default: `0.0.0.0:5060`)
- `--network-mode <auto|wifi|cellular|hotspot>` — preferred routing policy (default: `auto`)
- `--lpac-bin <path>` — path to external `lpac` eUICC CLI binary (default: `lpac`)
- `--health` — prints JSON health status including `sip_enabled`, `sip_listen`, `network_mode`, `hotspot_ready`, and `lpac_bin`
- `--self-test` — exercises `omnisim-core` router pinning, BLE chunking/reassembly, SIP INVITE formatting, and backoff

### Cross-compile for ARM64 (OpenStick MSM8916 / Debian ARM64)

```bash
rustup target add aarch64-unknown-linux-gnu
# Debian/Ubuntu host: sudo apt-get install gcc-aarch64-linux-gnu
CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc \
  cargo build --release --target aarch64-unknown-linux-gnu
```

### Cross-compile for OpenWrt (musl)

```bash
rustup target add aarch64-unknown-linux-musl   # or mipsel-unknown-linux-musl / armv7-unknown-linux-musleabihf
cargo build --release --target aarch64-unknown-linux-musl
```

## Debian / OpenStick MSM8916 Setup

1. Install modem & eSIM tooling:
   ```bash
   sudo apt-get update
   sudo apt-get install -y modemmanager libqmi-utils iproute2 iputils-ping curl
   ```
   Check the modem with `ModemManager` and `qmicli`:
   ```bash
   mmcli -L
   sudo qmicli -d /dev/cdc-wdm0 --nas-get-signal-strength
   sudo qmicli -d /dev/cdc-wdm0 --uim-get-card-status
   ```
2. Optional eUICC / eSIM management via [`lpac`](https://github.com/estkme-group/lpac):
   ```bash
   lpac chip info
   lpac profile list
   ```
3. Optional VoWiFi / IPsec tunnel inspection with `ip xfrm`:
   ```bash
   sudo ip xfrm state
   sudo ip xfrm policy
   ```
4. Install the daemon and systemd service:
   ```bash
   sudo useradd --system --no-create-home --groups dialout omnisim || true
   sudo install -m 0755 target/release/omnisim-daemon /usr/local/bin/omnisim-daemon
   sudo install -m 0644 systemd/omnisim-daemon.service /etc/systemd/system/omnisim-daemon.service
   printf 'OMNISIM_MODE=vowlan\n' | sudo tee /etc/default/omnisim-daemon >/dev/null
   sudo systemctl daemon-reload
   sudo systemctl enable --now omnisim-daemon
   sudo systemctl status omnisim-daemon
   ```

## OpenWrt Setup (`procd`)

```sh
opkg update
opkg install modemmanager libqmi-utils ip-full curl

cp omnisim-daemon /usr/bin/omnisim-daemon
chmod +x /usr/bin/omnisim-daemon
cp openwrt/omnisim.init /etc/init.d/omnisim
chmod +x /etc/init.d/omnisim

cat <<'EOF' > /etc/config/omnisim
config main 'main'
    option enabled '1'
    option mode 'vowlan'
EOF

/etc/init.d/omnisim enable
/etc/init.d/omnisim start
```

## DDNS Hook

```sh
export DDNS_PROVIDER=cloudflare
export DDNS_DOMAIN=example.com
export DDNS_RECORD=sim0.example.com
export CF_API_TOKEN=...
export CF_ZONE_ID=...
export CF_RECORD_ID=...
./ddns/ddns-hook.sh
```
