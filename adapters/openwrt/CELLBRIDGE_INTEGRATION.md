# Connecting `DJI-4G-N1-CellBridge` (OpenWrt ARM64 + DJI 4G / QDC507)

`omni-sim-bridge` can use [`robin0227/DJI-4G-N1-CellBridge`](https://github.com/robin0227/DJI-4G-N1-CellBridge) as a real **OpenWrt / iStoreOS hardware modem node** without rewriting its `sysfs` / ALSA / `unix.Poll` / PyUSB ADB voice-route layer.

## 1. Architecture

```text
OmniSIM Bridge (iPhone / Android / Desktop / Local SIP)
    │ SIP UDP 5060 (PCMU 8 kHz / 20 ms, RFC 4733 + SIP INFO DTMF)
    │ over LAN or Tailscale IPv4
    ▼
OpenWrt / iStoreOS ARM64 (NanoPi R76S / Phicomm N1)
    ├─ DJI-4G-N1-CellBridge (Go gateway + procd + ALSA EG25GQDC507)
    │   └─ HTTP admin API: 127.0.0.1:8787
    └─ USB 4G Module (QDC507 / DJI 4G) + SIM → VoLTE
```

## 2. Quick Setup

1. Install and start `DJI-4G-N1-CellBridge` on your OpenWrt / iStoreOS ARM64 device following its upstream `docs/INSTALL.md`.
2. Generate SIP credentials locally on the router (never commit or share):
   ```sh
   python3 openwrt/init-secrets.py --output /tmp/cellbridge.secrets.env
   ```
3. Point OmniSIM Bridge's **SIP Trunk** (or **Local SIP** upstream) to the router:
   - **Host**: router's Tailscale IPv4 (`tailscale ip -4`) or LAN IP
   - **Port / Transport**: `5060` / `UDP`
   - **Codec**: `PCMU` (G.711 µ-law, 8 kHz, 20 ms)
   - **DTMF**: RFC 4733 or SIP INFO
   - **Credentials**: generated username/password from `cellbridge.secrets.env`

## 3. Shared Standards Adopted in `shared-core`

- `shared-core/crates/omnisim-sip-server/src/rtp_dtmf.rs`:
  - `RtpJitterBuffer` — 40 ms pre-buffer (2 frames), 300 ms burst cap (15 frames), duplicate/late drop, single-packet loss concealment.
  - `DtmfEvent` — RFC 4733 4-byte telephone-event codec (`0-9`, `*`, `#`, `A-D`).
