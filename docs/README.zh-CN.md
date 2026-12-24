# OmniSIM Bridge（简体中文）

[![CI](https://github.com/choicenew/omni-sim-bridge/actions/workflows/ci.yml/badge.svg)](https://github.com/choicenew/omni-sim-bridge/actions/workflows/ci.yml)
[![Releases](https://img.shields.io/github/v/release/choicenew/omni-sim-bridge?include_prereleases&label=releases)](https://github.com/choicenew/omni-sim-bridge/releases)
![Platforms](https://img.shields.io/badge/platforms-iOS%20%7C%20Android%20%7C%20macOS%20%7C%20Linux%20%7C%20Windows%20%7C%20OpenWrt-blue)
[![License](https://img.shields.io/badge/license-Noncommercial%20All%20Rights%20Reserved-red)](../LICENSE)

**[English](../README.md)** · **简体中文** · **[3 分钟快速上手](QUICK_START.md)**

把闲置安卓手机、随身 Wi-Fi 或 4G 模组的通话、短信/验证码、通知快速回复、热点与 eSIM，桥接到 iPhone、桌面端和自建服务器。

---

## 下载安装包（先看清角色）

| 安装包 | 装在哪台设备 | 说明 |
| --- | --- | --- |
| [`OmniSIM-Android-Host.apk`](https://github.com/choicenew/omni-sim-bridge/releases) | **副端 / 卡机（`sim_holder`）** | 装在插 SIM 卡、开热点的那台备用安卓机上 |
| [`OmniSIM-Android-Client.apk`](https://github.com/choicenew/omni-sim-bridge/releases) | **安卓主端（`primary`） / 从端** | 装在你随身携带的安卓主力机上 |
| [`OmniSIM-iOS-unsigned.ipa`](https://github.com/choicenew/omni-sim-bridge/releases) | **iOS 主端 / 从端** | 用 SideStore / AltStore / Sideloadly 自签名侧载 |
| [`OmniSIM-Desktop-Windows-x64.zip`](https://github.com/choicenew/omni-sim-bridge/releases) | **Windows 桌面端** | 解压运行，连接 `omnisim-daemon` 或粘贴配对链接 |
| [`OmniSIM-Desktop-macOS.zip`](https://github.com/choicenew/omni-sim-bridge/releases) | **macOS 桌面端** | 解压运行 `.app` |
| [`OmniSIM-Desktop-Linux-x86_64.tar.gz`](https://github.com/choicenew/omni-sim-bridge/releases) | **Linux 桌面端** | 解压运行 |
| [`OmniSIM-openwrt-x86_64-musl.tar.gz`](https://github.com/choicenew/omni-sim-bridge/releases) | **OpenWrt 软路由** | 静态 `musl` 守护进程 + UCI / `procd` |
| [`OmniSIM-linux-x86_64.tar.gz`](https://github.com/choicenew/omni-sim-bridge/releases) | **Debian / Linux 服务器** | `omnisim-daemon` + `libomnisim_ffi.so` |

---

## 3 步快速开始

### 场景 A：两台手机（最常用）
1. 备用安卓机装 **`OmniSIM-Android-Host.apk`**，USB 执行 [`scripts/activate-host.sh`](../scripts/activate-host.sh)（通话音频需 Shizuku）。
2. 主力机装 **`OmniSIM-iOS-unsigned.ipa`**（免费 Apple ID 侧载）或 **`OmniSIM-Android-Client.apk`**。
3. 扫码或粘贴 `omnisim://pair?...` 完成配对，角色选择 **`Primary`**。

### 场景 B：自建服务端 + `coturn` 中继
```bash
mkdir -p ./data && chown 1000:1000 ./data
docker compose -f deploy/docker-compose.yml --profile webrtc up -d
curl http://127.0.0.1:8787/healthz
node scripts/test-turn-media.js 127.0.0.1 3478
```

---

## 当前真实状态（不夸大）

| 能力 | 状态 | 真实说明 |
| --- | --- | --- |
| **Android + iOS 近场 BLE 通话与短信** | ✅ 可用 | 原生 CallKit、双向 Opus 音频、短信/OTP、联系人、USSD、热点/VPN 开关 |
| **Android 挂断音频复位 & 全品牌保活** | ✅ 已编入 APK | `Calls.kt` 挂断后自动调用 `AudioModeGuard.resetAfterCall()`；含 15 分钟看门狗 |
| **Android 原生通知快速回复** | ✅ 已编入 APK | `OmniNotificationListenerService` + `RemoteInput` |
| **Debian / OpenWrt / Docker 守护进程** | ✅ 可用 | HTTP API (`:8787`)、UDP SIP (`:5060`)、持久化 `state.json`、`coturn` 模板 |
| **桌面端（Windows / macOS / Linux）** | ⚠️ 预览版 | 连接 `omnisim-daemon` 后工作；离线默认演示数据 |
| **Rust 核心库（12 个 Crate）** | ✅ 单测全绿 | 详见 [`shared-core/README.md`](../shared-core/README.md) |

---

## 已知硬性限制
- 免费 Apple ID 侧载**无 PushKit 后台强杀唤醒**，近场可用 BLE 后台唤醒。
- CarPlay 信息回复需苹果审批的付费 entitlement。
- eSIM `lpac`、蜂窝 `mmcli`/`qmicli`、Clash/V2Ray 控制依赖设备上已安装对应外部程序。

## 赞助上架与协议
- 欢迎通过 GitHub Issue 赞助支持 **Apple Developer / Google Play** 官方上架费用（联系 `choicenew`）。
- **保留所有权 · 仅限非商用**：详见 [`LICENSE`](../LICENSE)；第三方开源组件归属见 [`NOTICE`](../NOTICE)。
