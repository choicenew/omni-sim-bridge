# OmniSIM Bridge

**把备用安卓手机或 4G 模组上的手机卡，变成你随身 iPhone、安卓主力机和电脑上随时可用的电话、短信、验证码与热点中枢。**

支持近场蓝牙直连（**无需服务器、无需付费苹果账号**）、局域网/热点直连、可选本地 SIP（居家多设备并行响铃），以及自建 Docker / Debian / OpenWrt 守护进程。

**[English](../README.md)** · **简体中文** · **[3 分钟快速上手](QUICK_START.md)**

<p align="center">
  <img src="screenshots/keypad.png" width="150" alt="拨号盘" />
  <img src="screenshots/messages.png" width="150" alt="短信与验证码" />
  <img src="screenshots/recents.png" width="150" alt="通话记录" />
  <img src="screenshots/contacts.png" width="150" alt="联系人" />
  <img src="screenshots/link.png" width="150" alt="连接与路由" />
</p>
<p align="center">
  <img src="screenshots/keypad_sim2.png" width="150" alt="副卡防误拨与 VoWLAN" />
  <img src="screenshots/messages_quick_reply.png" width="150" alt="跨设备通知快速回复" />
  <img src="screenshots/link_sip.png" width="150" alt="本地 SIP 与多端并行响铃" />
  <img src="screenshots/link_vpn.png" width="150" alt="VPN 控制与骚扰拦截" />
  <img src="screenshots/link_pairing.png" width="150" alt="配对、角色与 eSIM" />
</p>
<p align="center">
  <img src="screenshots/link_mesh.png" width="150" alt="多节点 Mesh 与中继" />
  <img src="screenshots/link_esim.png" width="150" alt="eSIM / lpac 多卡池" />
  <img src="screenshots/link_esim_add.png" width="150" alt="添加 eSIM 配置弹窗" />
  <img src="screenshots/link_sip_trunk.png" width="150" alt="SIP 中继摘要" />
  <img src="screenshots/link_keepalive.png" width="150" alt="保活与诊断清单" />
</p>
<p align="center"><sub>全部 15 张无重复 UI 视图，由 <code>app-flutter/</code>（Flutter 3.50 + 独立 <code>material_ui</code> 包）实际渲染</sub></p>

---

## 能做什么

### 用备用机的号码接打电话、收发短信
- **iPhone 原生 CallKit**：来电直接弹系统全屏来电界面，支持接听、拒接、静音、免提、蓝牙耳机、DTMF 按键与双卡切换。
- **双向通话音频**：Android 副端通过 Shizuku 桥接双向 Opus 语音，音频全程不落盘；挂断自动复位音频模式，不压低后续铃声和短信提示音。
- **双卡短信与验证码**：按卡槽区分会话，回复默认沿用原卡槽，验证码自动提取为一键复制芯片；支持跨节点去重与 JSON 备份。
- **防误扣费**：未激活/未注册的卡槽禁止拨号与发信，避免静默换成另一张卡产生意外扣费。

### 居家多设备并行响铃与跨端协作
- **可选本地 SIP（`0.0.0.0:5060`）**：不需要买云服务器，家里多台手机/电脑同时接入，来电并行振铃，谁先接听其余自动取消。
- **网络路由随你控制**：可在 `自动` / `仅 Wi-Fi` / `仅流量` / `热点 LAN` 间切换；热点机支持 **Wi-Fi 二次分享**，不必消耗手机流量。
- **主设备 Wi-Fi 同步 & 热点改密**：主设备可将 Wi-Fi 密码安全同步给副端，并可远程修改副端热点密码。
- **跨设备通知与快速回复**：基于 Android 原生 `NotificationListenerService` + `RemoteInput` 汇聚消息通知，支持在其他设备上直接回复。

### 多张 eSIM 与软路由扩展
- **普通安卓机 STK 切 eSIM**：支持自动亮屏、通过 SIM 卡 STK 菜单切换目标配置并校验 ICCID。
- **无限量多 eUICC 管理**：按 `EID` 隔离多张物理 eUICC 芯片，支持标签、地区、收藏、搜索与分页（搭配外部 `lpac` CLI）。
- **可选设备 VPN 控制**：通过 REST API / WebUI 接入设备上已运行的 Clash / mihomo 或 V2Ray / Xray。
- **可选模块按需开关**：剪贴板同步、通知汇聚、eSIM、VPN、VoWiFi、热点同步、骚扰拦截（`spam_filter`）均可独立启停，不影响核心通话与短信。

### 推荐安装：来电骚扰拦截与标注（[YourCallYourRule](https://github.com/choicenew/yourcallyourrule)）
- **推荐搭配**：推荐安装 **[YourCallYourRule](https://github.com/choicenew/yourcallyourrule)**（[完整功能与接入指南](YOURCALLYOURRULE.md)），支持正则黑白名单、规则订阅、双卡独立策略、STIR/SHAKEN 验证、QuickJS 插件与 WebDAV 同步。
- **标准开放契约（[`omnisim.spam.v1`](../protocol/schema/spam-provider.md)）**：任何实现该标准接口的 App 或查号源，OmniSIM Bridge 都可以**同时用于来电查询（`spam.check` / `spam.verdict`）和用户反向标注（`spam.label` / `spam.label_ack`）**：
  - **PluginJS 插件协议（`PluginResultChannel`）**：`parse_ycyr_plugin_result` 直接兼容 YourCallYourRule 现有 QuickJS 插件输出（`source`、`sourceLabel`、`predefinedLabel`、`action`、`count`）。
  - **Android 原生 IPC（`ContentProvider`）**：标准导出接口（YourCallYourRule 约定 authority 为 `com.yours.yourcallyourrule.omnisim.spam`）—— `content://<authority>/v1/check?number=<号码>&sim=<卡槽>` 查询，`content://<authority>/v1/label` 写入标注（无需本地开 HTTP 服务）。
  - **本地规则与可选通用 HTTP**：`LocalSpamFilter` 支持双卡本地规则与 `apply_label` 标注更新；`query_third_party_spam` / `label_third_party_spam` 仅用于通用自建 HTTP 查号桥（注：**YourCallYourRule 本身是纯本地应用，不运行 HTTP 服务**）。
  - **默认放行（Fail-Open）**：超时或接口异常统一返回 `unknown`，避免误拦截正常来电。

---

## 快速安装与配置

从 [GitHub Releases](https://github.com/choicenew/omni-sim-bridge/releases) 下载对应角色的安装包（**不要装错角色**）：

### 1. 先分清三类角色

| 角色 | 是哪台设备 | 下载哪个安装包 |
| --- | --- | --- |
| **副端 / 卡机（`sim_holder`）** | 插 SIM 卡、开热点的备用安卓机 | `OmniSIM-Android-Host.apk` |
| **主端（`primary`）** | 你随身携带的主力机 | iPhone：`OmniSIM-iOS-unsigned.ipa`<br>安卓：`OmniSIM-Android-Client.apk` |
| **从端（`client`）** | 家里的电脑 / 另一台手机 | `OmniSIM-Desktop-Windows-x64.zip`<br>`OmniSIM-Desktop-macOS.zip`<br>`OmniSIM-Desktop-Linux-x86_64.tar.gz` |
| **服务端 / 软路由** | Docker / Debian / OpenWrt | `deploy/docker-compose.yml` 或<br>`OmniSIM-openwrt-x86_64-musl.tar.gz`<br>`OmniSIM-linux-x86_64.tar.gz` |

> 换主力机时不需要重新刷机：新手机配对时选择 **`Primary`**，旧手机自动降为普通 `Client`。

### 2. 安装手机端（两台手机即可开用）

1. **备用安卓机（副端）** 安装 `OmniSIM-Android-Host.apk`，设为默认电话应用；如需双向通话音频，启用 **Shizuku** 并授权，或通过 USB 运行：
   ```bash
   sh scripts/activate-host.sh
   ```
2. **随身主力机（主端）**：
   - **iPhone**：用 **SideStore / AltStore / Sideloadly** 自签名侧载 `OmniSIM-iOS-unsigned.ipa`（免费 Apple ID 可直接用，每 7 天续签一次）。
   - **安卓**：直接安装 `OmniSIM-Android-Client.apk`。
3. 打开两端 App 扫二维码完成加密配对（Windows / 无摄像头设备直接粘贴 `omnisim://pair?...` 或输入 IP + 端口 + 6 位配对码）。

### 3. 启动自建守护进程（可选，供桌面端 / 本地 SIP / 软路由）

```bash
mkdir -p ./data && chown 1000:1000 ./data
docker compose -f deploy/docker-compose.yml up -d
curl -fsS http://127.0.0.1:8787/healthz
```

- 需要公网 `coturn` 中继模板时加上 `--profile webrtc`，并编辑 `deploy/turnserver.conf` 中的公网 IP 和密钥；可用 `node scripts/test-turn-media.js <ip> 3478` 验证 STUN 连通。
- OpenWrt 用户请看 [`adapters/openwrt/README.md`](../adapters/openwrt/README.md)；Debian / systemd 用户请看 [`adapters/README.md`](../adapters/README.md)。

---

## 首次验收清单

1. **确认配对与角色**：副端显示在线、双卡槽号码正确；主端能看到信号与电量。
2. **测试短信与通话**：用自己的另一张卡发短信验证原卡槽回复与验证码复制；拨打测试确认双方都能听到声音、挂断后铃声正常。
3. **测试锁屏接听**：iPhone 保持 App 未被手动上滑强杀，锁屏测试蓝牙来电弹 CallKit；Android 主力机按机型完成 4 项保活设置后点「5 秒后触发锁屏来电」。
4. **测试服务端（如部署）**：确认 `GET /healthz` 返回 `ok`，重启容器后 `data/state.json` 配置不丢失。

---

## 兼容性与真实限制

| 能力 | 真实条件与限制 |
| --- | --- |
| **Android + iOS 近场 BLE 通话/短信** | ✅ 已完整可用。双向通话音频取决于 Android 机型/ROM 是否开放通话音频拦截 API（详见 [`COMPATIBILITY.md`](COMPATIBILITY.md)）。 |
| **iOS 免费侧载后台唤醒** | 仅支持 **BLE 蓝牙范围内** 后台唤醒（不能手动上滑强杀 App）。彻底强杀后依赖 PushKit 唤醒必须使用付费 Apple Developer 账号。 |
| **CarPlay 消息回复** | 需要苹果审批的付费 CarPlay entitlement，未签名 IPA 不包含。 |
| **桌面端（Windows / macOS / Linux）** | 当前为预览版：连接运行中的 `omnisim-daemon` 后工作，离线默认展示演示数据。 |
| **eSIM / 蜂窝模组 / VPN 控制** | 需设备本身已安装外部 `lpac` CLI、`mmcli`/`qmicli` 或运行中的 Clash/mihomo、V2Ray/Xray 控制器。 |

---

## 仓库结构

```text
android/        Android 真实工程（:app 副端 APK、:client 主端 APK、:helper Shizuku 音频桥）
ios/            iOS 真实工程（Tether.xcodeproj，原生 CallKit / BLE / Opus）
app-flutter/    Windows / macOS / Linux 桌面端 Flutter 工程
adapters/       Debian / OpenWrt 静态守护进程 omnisim-daemon 与 UCI/procd 脚本
shared-core/    共享 Rust 核心（12 个模块化 crate，详见 shared-core/README.md）
relay-worker/   可选 Cloudflare Workers 远程信令与 PushKit 中继
protocol/       统一信封 Schema 与跨端契约
deploy/         Docker Compose 与 coturn 配置模板
scripts/        activate-host.sh 与 STUN 探测脚本
docs/           快速上手、兼容矩阵、SIP、eSIM 与模块说明
```

## 更多文档

- [3 分钟快速上手（主副端分工与常见报错）](QUICK_START.md)
- [Android 模块说明](../android/OMNISIM_MODULES.md) · [服务端 / OpenWrt 部署](../adapters/README.md) · [Rust 核心库](../shared-core/README.md) · [桌面端说明](../app-flutter/README.md)
- [SIP 配置指南](SIP.md) · [本地 SIP 与 eSIM](LOCAL_SIP_AND_ESIM.md) · [机型兼容矩阵](COMPATIBILITY.md)

## 赞助上架与许可证

- 如果这个项目帮到了你，欢迎通过 GitHub Issue 联系作者 **`choicenew`** 赞助 **Apple Developer / Google Play** 官方上架费用。
- **保留所有权 · 仅限非商用**：OmniSIM Bridge 原创代码采用 [Source-Available Noncommercial License](../LICENSE)，商业使用及商店上架权利仅保留给作者本人；上游第三方开源组件遵循各自原始许可证，详见 [`NOTICE`](../NOTICE)。
