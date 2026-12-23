# OmniSIM Bridge on OpenWrt

OmniSIM Bridge provides a **zero-external-dependency static `musl` binary** of `omnisim-daemon` plus **UCI + `procd`** integration for OpenWrt routers (x86_64 soft routers and ARM64 devices).

## Quick Install (x86_64 static binary)

1. Download `OmniSIM-openwrt-x86_64-musl.tar.gz` from [GitHub Releases](https://github.com/choicenew/omni-sim-bridge/releases) (or build it yourself below).
2. Copy files onto your OpenWrt router:

```sh
tar -xzf OmniSIM-openwrt-x86_64-musl.tar.gz
install -m 0755 omnisim-daemon /usr/bin/omnisim-daemon
install -m 0755 omnisim.init /etc/init.d/omnisim
install -m 0600 omnisim.config /etc/config/omnisim
/etc/init.d/omnisim enable
/etc/init.d/omnisim start
```

3. Verify it is running:

```sh
/usr/bin/omnisim-daemon --health
```

## UCI Configuration (`/etc/config/omnisim`)

```sh
uci set omnisim.main.enabled='1'
uci set omnisim.main.sip_enabled='1'
uci set omnisim.main.sip_listen='0.0.0.0:5060'
uci set omnisim.main.api_listen='0.0.0.0:8787'
uci set omnisim.main.network_mode='auto'   # auto | wifi | cellular | hotspot
uci set omnisim.main.lpac_bin='lpac'
uci commit omnisim
/etc/init.d/omnisim restart
```

## Build Static `musl` Binary Yourself

```bash
rustup target add x86_64-unknown-linux-musl
sudo apt-get install -y musl-tools
cd adapters/debian/omnisim-daemon
cargo build --release --target x86_64-unknown-linux-musl
```

For ARM64 OpenWrt routers (`aarch64-unknown-linux-musl`), use `cross` or the OpenWrt SDK toolchain.

## Optional Companion Packages on OpenWrt
- `modemmanager` / `uqmi` (for cellular modems such as Quectel EC20 / DJI 4G)
- `lpac` (for eSIM / eUICC profile management)
- `openclash` / `mihomo` / `v2rayA` (controlled via `omnisim-vpn` REST/WebUI API)
