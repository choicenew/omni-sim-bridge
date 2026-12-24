# OmniSIM Bridge 快速上手指南（中文）

> 版权声明：本指南及 OmniSIM Bridge 原创内容采用 [OmniSIM Bridge 非商业源代码可用协议](../LICENSE)（保留所有权，仅限非商用）。

本指南用最直白的方式说明 **角色怎么分、包怎么下、不同场景怎么装、怎么切换主端**。

---

## 第一步：先分清 3 个角色（主端 / 副端 / 从端）

| 角色（代码标识） | 通俗叫法 | 装在什么设备上 | 权限与职责 |
| --- | --- | --- | --- |
| **副端 / 卡机（`sim_holder`）** | 插 SIM 卡的设备 | 备用安卓手机、Debian/EC20 随身 Wi-Fi、OpenWrt 软路由 | 持有实体 SIM / eSIM，提供通话音频、短信/OTP、通知转发、热点与可选本地 SIP。 |
| **主端（`primary`）** | 随身主力机 | 你的日常 iPhone 或主力安卓手机 | 接打电话、收发短信、管理设备开关；**只有 `primary` 可以向 `sim_holder` 推送主 Wi-Fi 凭证与热点密码修改指令。** |
| **从端（`client`）** | 辅机 / 桌面端 | 第二台手机、平板、Windows/macOS/Linux 电脑 | 共享接打电话、看短信/验证码、收通知；不可覆盖主 Wi-Fi 同步策略。 |

### 怎么切换主端？
很简单：**不需要重装卡机**。在新手机配对时（或在 App 的 **Link** 页面）将角色选为 **`Primary`**，系统会自动把原主端降级为 **`Client`**，之后只有新的主端拥有向 `sim_holder` 下发 Wi-Fi 凭证同步的权限。

---

## 场景 1：两台手机（插卡备用安卓机 + iPhone 或安卓主力机）

1. **下载安装包**（来自 [GitHub Releases](https://github.com/choicenew/omni-sim-bridge/releases)）：
   - **插卡备用安卓机（副端/卡机）**：下载并安装 `OmniSIM-Android-Host.apk`
   - **主力机（主端）**：
     - iPhone：下载 `OmniSIM-iOS-unsigned.ipa`（通过 **SideStore** / **AltStore** / **Sideloadly** 侧载）
     - 安卓主力机：下载并安装 `OmniSIM-Android-Client.apk`
2. **激活卡机权限（推荐）**：
   连接备用安卓机到电脑（开启 USB 调试），运行：
   ```bash
   ./scripts/activate-host.sh
   ```
   - 如需通话双向音频采集/注入，请在备用安卓机安装并启动 **Shizuku**。
   - 如需转发其他 App 通知，请在系统设置开启 **通知使用权（Notification Listener）**。
3. **配对**：
   打开两端 App，用主端扫码（或粘贴 `omnisim://pair?...` 链接）完成端到端加密 BLE 配对。

---

## 场景 2：手机 + 电脑（Windows / macOS / Linux）

1. **下载桌面端**：
   - Windows：`OmniSIM-Desktop-Windows-x64.zip`
   - macOS：`OmniSIM-Desktop-macOS.zip`
   - Linux：`OmniSIM-Desktop-Linux-x86_64.tar.gz`
2. **解压并启动**桌面应用。
3. **配对与连接**：
   - 电脑没有摄像头也没关系，直接粘贴 `omnisim://pair?...` 配对链接即可。
   - 在 **Link** 页面填入运行中的 `omnisim-daemon` 地址（例如 `http://<设备IP>:8787`）；未连接守护进程时桌面端会默认回退到离线演示状态。

---

## 场景 3：软路由 / 随身 Wi-Fi（Docker / Debian / OpenWrt）

### 方式 A：Docker Compose（推荐）
```bash
docker compose -f deploy/docker-compose.yml up -d
curl http://127.0.0.1:8787/healthz
```
- HTTP API 端口：`8787`
- 可选本地 SIP（UDP）端口：`0.0.0.0:5060`
- 持久化状态文件：自动保存至挂载卷中的 `state.json`

### 方式 B：OpenWrt 软路由（静态 `musl` 包）
1. 下载 `OmniSIM-openwrt-x86_64-musl.tar.gz` 并解压安装。
2. 通过 `procd` 与 UCI 管理：
   ```bash
   uci show omnisim
   /etc/init.d/omnisim restart
   ```
   详细步骤见 [`adapters/README.md`](../adapters/README.md)。

### 方式 C：Debian / OpenStick（随身 Wi-Fi）
下载 `OmniSIM-linux-x86_64.tar.gz`（含 `omnisim-daemon` 与 `libomnisim_ffi.so`），配合 `adapters/debian/systemd/omnisim-daemon.service` 使用。

---

## 常见安装问题速查

| 问题 | 原因与解决方法 |
| --- | --- |
| **iOS 免费侧载 7 天过期** | 使用 **SideStore** 可在手机端自动/一键续签；**AltStore** / **Sideloadly** 需每 7 天连接局域网或电脑重签。 |
| **Windows 弹出 SmartScreen 警告** | 当前 Release 为未签名构建，点击「更多信息」→「仍要运行」即可。 |
| **安卓收不到其他 App 的通知转发** | 需在系统设置 → 特殊应用权限 → **通知使用权** 中勾选 OmniSIM Host，并加入省电白名单。 |
| **iPhone 强杀后台后收不到来电** | 免费侧载 **仅支持 BLE 后台唤醒**；**PushKit VoIP 推送**需要付费 Apple Developer 账号及 PushKit 权限（见 [README 已知限制](../README.md)）。 |
| **eSIM / 蜂窝模块 / VPN 按钮提示不可用** | 这些硬件与网络功能依赖外部程序：`lpac`（eSIM）、`mmcli`/`qmicli`（蜂窝模块）以及 Clash/mihomo 或 V2Ray REST API（VPN）。 |
