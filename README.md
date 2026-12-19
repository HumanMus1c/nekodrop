<p align="center">
  <img src="app/assets/nekodrop.png" width="128" alt="nekodrop">
</p>

<h1 align="center">nekodrop</h1>

<p align="center">
  <b>用笔记本自带无线网卡在 Windows 上原生收发 AirDrop，Wi-Fi 照常上网；<br>同时打通OPPO 互传、小米互传、Google Quick Share、华为分享、LocalSend 与跨生态规则中继。</b><br>
  不需要 USB 网卡，不需要关闭安全启动，不需要 Linux 虚拟机，也不需要 Mac。
</p>

<p align="center">
  <b>简体中文</b> · <a href="docs/readme/README.zh-Hant.md">繁體中文</a> · <a href="docs/readme/README.en.md">English</a> · <a href="docs/readme/README.ja.md">日本語</a> · <a href="docs/readme/README.ko.md">한국어</a> · <a href="docs/readme/README.fr.md">Français</a> · <a href="docs/readme/README.es.md">Español</a> · <a href="docs/readme/README.ru.md">Русский</a> · <a href="docs/readme/README.uk.md">Українська</a>
</p>

<p align="center">
  <a href="https://nekodrop.studiozhe.com/">官网</a> · <a href="../../releases/latest">下载</a> · <a href="docs/ARCHITECTURE.zh-CN.md">全景架构</a> · <a href="docs/COMPATIBILITY.zh-CN.md">网卡兼容性</a> · <a href="#自助适配网卡">自助适配网卡</a> · <a href="docs/SPONSOR.zh-CN.md">硬件补贴计划</a> · <a href="docs/wiki/MCP.md">AI 助手 · MCP</a> · <a href="CHANGELOG.md">更新日志</a>
</p>

<p align="center">
  <a href="#交流群"><img alt="QQ群 1137780084" src="https://img.shields.io/badge/QQ%E7%BE%A4-1137780084-12b7f5?logo=qq&logoColor=white"></a>
  <img alt="platform" src="docs/badges/platform.svg">
  <img alt="speed" src="docs/badges/speed.zh-CN.svg">
  <img alt="protocols" src="docs/badges/protocols.zh-CN.svg">
  <img alt="card" src="docs/badges/card.svg">
  <img alt="license" src="https://img.shields.io/badge/license-GPL--2.0-blue?logo=gnu&logoColor=white">
  <a href="#赞助"><img alt="赞助" src="https://img.shields.io/badge/%E8%B5%9E%E5%8A%A9-%E7%88%B1%E5%8F%91%E7%94%B5%20%7C%20Buy%20Me%20a%20Coffee-946ce6?logo=githubsponsors&logoColor=white"></a>
</p>

<p align="center">
  <a href="https://trendshift.io/repositories/374013?utm_source=trendshift-badge&amp;utm_medium=badge&amp;utm_campaign=badge-trendshift-374013" target="_blank" rel="noopener noreferrer">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://trendshift.io/api/badge/trendshift/repositories/374013/weekly?language=C%23&amp;theme=dark"/>
      <img src="https://trendshift.io/api/badge/trendshift/repositories/374013/weekly?language=C%23" alt="zheznanohana%2Fnekodrop | Trendshift Weekly" width="250" height="55"/>
    </picture>
  </a>
  <a href="https://trendshift.io/repositories/374013?utm_source=trendshift-badge&amp;utm_medium=badge&amp;utm_campaign=badge-trendshift-374013" target="_blank" rel="noopener noreferrer">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://trendshift.io/api/badge/trendshift/repositories/374013/daily?language=C%23&amp;theme=dark"/>
      <img src="https://trendshift.io/api/badge/trendshift/repositories/374013/daily?language=C%23" alt="zheznanohana%2Fnekodrop | Trendshift" width="250" height="55"/>
    </picture>
  </a>
  <a href="https://upstar.dev/r/zheznanohana/nekodrop" target="_blank" rel="noopener noreferrer">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://upstar.dev/badge/zheznanohana/nekodrop/day/windows-dark.svg"/>
      <img alt="Upstar: #1 Riser Of The Day in Windows, November 30, 2026" src="https://upstar.dev/badge/zheznanohana/nekodrop/day/windows.svg" width="250" height="55"/>
    </picture>
  </a>
</p>

> [!CAUTION]
> **高危病毒/木马警告**：本项目**仅通过**本仓库的 [GitHub Releases](https://github.com/zheznanohana/nekodrop/releases) 与官方主页 **[nekodrop.studiozhe.com](https://nekodrop.studiozhe.com/)** 提供官方下载，**没有任何其他官网或第三方镜像**。搜索引擎中出现的 **`neko-drop.com` 是冒牌病毒/木马网站**（其分发的 67 MB `NekoDrop.v0.1.1.zip` 为恶意投毒包，并诱导绕过 SmartScreen 与授予管理员权限），**绝对不要下载或运行其中的任何文件**！

<p align="center">
  <img src="docs/demo.gif" width="760" alt="实机拍摄：iPhone 与 Windows 11 用自带 Intel AX201 网卡双向收发原生 AirDrop，同时保持 Wi-Fi 在线">
  <br>
  <sub>实机拍摄：未装任何 App 的 iPhone ↔ Windows 11，自带 Intel AX201，全程 Wi-Fi 在线。</sub>
</p>

## 一个软件，打通六种互传协议

| 生态 / 协议 | 对端设备 | 是否免装 App | 说明 |
|---|---|---|---|
| **Apple AirDrop**（原生 AWDL） | iPhone · iPad · Mac | ✅ 原生免装 | 直接出现在苹果隔空投送列表，实测最高 **74.6 MB/s**；支持「仅限联系人」（Apple ID / 导入 Mac 证书）与 iOS / iPadOS 26.x |
| **OPPO 互传**（实验性） | OPPO · 一加 · 真我 | ✅ 原生免装 | 同局域网 Wi-Fi 下 BLE 雷达自动发现、双向高速收发，内置隐私脱敏 BLE 诊断扫描器（默认关闭，可在设置开启） |
| **小米互传**（澎湃 OS / MIUI，实验性） | 小米 · Redmi（澎湃 OS / MIUI） | ✅ 手机自带 | 首次在 nekodrop 扫码登录小米账号一次，之后同局域网内通过原生 Lyra / mDNS 双向收发，无需逐次扫码、ADB 或小米电脑管家；已实机验证 Xiaomi 12S Ultra / 17 Pro Max 双向互传，旧设备保留扫码接收回退 |
| **Google Quick Share**（实验性） | Pixel · 三星 · 其他内置快速分享的 Android | ✅ 原生免装 | 同局域网双向收发，接收前核对两端验证码；手机端接收范围需设为「所有人」，暂不支持 Wi-Fi Direct 与联系人模式（默认关闭，欢迎在 [#128](../../issues/128) 反馈机型） |
| **华为分享 Huawei Share**（实验性） | 华为 · 鸿蒙手机和平板 | ✅ 原生免装 | 同局域网双向收发，首次传输需手机选「所有人可见」；基于 [anDrop](https://github.com/TakeruF/androp) 的华为分享实现（GPL-3.0），尚未在 Windows 上用华为设备实机验证（默认关闭） |
| **LocalSend**（v2，实验性） | Android · iOS · macOS · Windows · Linux | 需对端安装 LocalSend | 同局域网全平台兜底，支持双向 TLS 客户端证书，与 AirDrop 共用同一套雷达与发送界面（默认关闭） |
| **跨生态规则中继**（可视化流向图） | AirDrop ⇄ OPPO 互传 ⇄ LocalSend 任意组合 | — | 将 Windows 电脑作为本地零配置桥接中转站：按设备配置单向/双向转发规则，仅规则内来源自动接收并无缝转发（Quick Share 与华为分享暂不参与中继） |

## 全新 Rust + GPUI 原生前端（v3.4.0 稳定版）

从 `v3.3.0` 起，nekodrop **告别了旧版 C# WPF 与 .NET 运行时**，整套桌面前端用 **Rust + GPUI** 从零重写：

- **纯原生 GPU 渲染，零 .NET、零 WebView2**：不再拖着浏览器内核或 .NET 运行时跑，界面、核心协议栈与系统服务全链路 Rust 化，冷启更快、常驻更轻。
- **安装包暴瘦 75%（~78 MB → 19 MB）**：多个协议引擎与后台服务合并为单一 `nekodrop-engine.exe`；安装包不再全量打包各厂商固件，首次安装仅按本机网卡精准下载所需固件并校验 SHA-256。
- **Windows Fluent 质感 & 一体化侧栏交互**：原生支持 **Mica / Mica Alt / Acrylic** 磨砂与云母背景（尊重系统透明与高对比度设置），支持跟随系统 / 深色 / 浅色一键切换、卡片圆角实时调节与自定义主题包；首页与设置合二为一，侧栏展开时自动靠边避让任务栏，带非线性过渡动效，并提供雷达 / 列表 / 网格与「完全模仿访达」视图。
- **富媒体系统通知**：接收图片直接出图、视频自动提取封面，B 站（含 `b23.tv`）与 YouTube 链接自动抓取标题与封面，在通知栏内即可一键接受、拒绝、打开或复制。

> 当前稳定版为 **v3.5.0**。直接覆盖安装即可保留设置、账号、历史记录和插件。旧版 WPF 客户端仍可从 [v3.2.0](https://github.com/zheznanohana/nekodrop/releases/tag/v3.2.0) 下载。

## [竞速榜](https://nekodrop.studiozhe.com/race/)

在插件商店单独安装「竞速」，选择保存位置并生成 1 GB 文件。选择已启用的协议和传输方向，回主页跑一次。成绩先留在本机，可保存 PNG 或选择上传，调优配置单独勾选。

## AI 助手 · MCP（[v3.5.0 稳定版](https://github.com/zheznanohana/nekodrop/releases/tag/v3.5.0)）

新安装默认勾选 **AI 助手 (MCP)**，首次启动以只读模式开启。点击侧栏闪电图标，把配置提示词复制给客户端。可以直接问：“iPhone 搜不到电脑，帮我看看卡在哪一步？”

- **诊断与修复**：查询服务日志分类和收发历史，从协议、网卡和传输事件查起，结合离线 Wiki 和仓库技能排查。读写分开授权。
- **测试与调优**：两台电脑双端对测，或用手机实测；比较网卡参数变化前后的速度，试验结束自动恢复。
- **调优配置**：按 KiB 试调七条传输路径的缓冲区，导出、导入或还原 `.nekotune`。通过商店或本地文件安装 [网卡实验包](docs/wiki/Experiments.md)，为匹配的网卡添加实验开关。
- **反馈与协作**：先分析卡在哪一步，生成带系统、驱动和协议原始字段的 Markdown 排障报告。可把报告发到 QQ 用户群；使用 GitHub 时，助手会查重并起草补充评论、问题反馈、网卡适配申请或修复 PR。

[连接 Codex、客户端配置、工具和测试流程 →](docs/wiki/MCP.md)

## 核心亮点

- **最高 74.6 MB/s 极速直连**：v3 原生 Rust AirDrop 引擎实测 846 MB 文件跑出 **74.6 MB/s**（较旧引擎快约 30%）；Intel AX201 双向 53 MB/s 且 0 丢包，MediaTek MT7922 飙至 **~48 MB/s**，Intel BE200（Wi-Fi 7）跨信道并发接收 25.8 MB/s、A-MPDU 发送达 **32 MB/s**（[实测数据](#速度)）。
- **单卡同时上网 + 纯用户态零门槛**：Intel 与 MediaTek（MT7902 / MT7925 / MT7922 / MT7920）支持**并发模式**，一张网卡同时连 Wi-Fi 上网与收发 AirDrop（默认沿用原网卡 MAC 地址，DHCP 与 MAC 过滤照常生效）。基于 UMDF 寄存器代理与 5 套用户态 C / C++ 无线电后端，**无需关闭 Secure Boot、无需开启 Windows 测试签名模式**，异常可一键退回 Windows 原厂 Wi-Fi。
- **顺手到像系统自带**：Windows 11 资源管理器一级右键「**用 nekodrop 发送**」、屏幕边缘悬浮拖放窗（拖文件 / 网页链接 / 网页图片发给单台或多台设备）、`Ctrl+V` 直接粘贴文件 / 截图 / 文字发送、默认发送设备、Windows 共享面板，以及按文件类型自动归类收件。
- **模块化插件商店 + AppContainer 沙箱**：AirDrop 之外的协议全部模块化按需启停；支持 [官方插件商店](https://github.com/zheznanohana/nekodrop-store)（ECDSA P-256 目录验签）与 `ui-bar` / `ui-menu` 前端扩展，第三方模块独立运行在 Windows **AppContainer 沙箱**中；界面内置 **9 种语言**即时切换。
- **高阶实验开关与省心运维**：Intel 并发模式可选开启 **Wi-Fi 6 (HE) 上网** 与 **数据面加速**（多线程下行实测 156–200 Mbps）；内置稳定版 / 预览版双通道自动更新（支持 GitHub 镜像与 SHA-256 校验）与服务看门狗，高风险实验特性全部默认关闭。

## 当前架构

`v3.3+` 已完成**「Rust + GPUI 客户端 → 统一 Rust 协议引擎与服务 → C / C++ 用户态无线电」**的全链路收束：

| 层级 | 组件 | 说明 |
|---|---|---|
| **桌面前端** | `nekodrop.exe`（Rust + GPUI） | GPU 加速渲染、Fluent 材质、雷达 / 列表 / 网格 / 访达视图、托盘与富通知 |
| **统一引擎与服务** | `nekodrop-engine.exe`（Rust） | 单一原生二进制按需承载 AirDrop、OPPO / 小米互传、Quick Share、LocalSend 与 `NekoDropService` |
| **独立隔离进程** | `nekodrop-huaweishare.exe` · `nekodrop-plugin-host.exe` | 华为分享因 GPL-3.0 许可独立编译；第三方插件运行在 Windows AppContainer 沙箱内 |
| **用户态无线电层** | 5 套 C / C++ 后端 + UMDF 代理 / WinUSB | 覆盖 Intel / MediaTek / Realtek（含 Wi-Fi 7 与 USB 网卡），固件首次安装按卡拉取 |

<sub>注：`app/` 下的 C# WPF 客户端仅为 `v3.2.x` 及更早版本保留参考，不再随新版安装包发布。</sub>

[![nekodrop 当前架构：Rust + GPUI 客户端、统一 Rust 协议引擎、Rust 系统服务与五个 C / C++ 用户态无线电后端](docs/architecture.zh-CN.svg)](docs/ARCHITECTURE.zh-CN.md)

[全景架构](docs/ARCHITECTURE.zh-CN.md) · [工作原理](docs/HOW-IT-WORKS.zh-CN.md)

## 速度

**v3 原生 Rust AirDrop 引擎**（`v3.0.0+`）：同一个 846 MB 文件、同一台 iPhone，旧引擎 57.3 MB/s，v3 实测 **74.6 MB/s**（快约 30%，另一次 68.8 MB/s）。

| 网卡 / 场景 | 实测速度 | 备注 |
|---|---|---|
| **Intel AX201**（HE80 + MTU 1500） | 发 **53.00 MB/s** · 收 **53.28 MB/s** | 846 MB 约 16 秒传完，Block Ack 99.85%，0 丢包 |
| **Intel AX211**（A-MPDU 修复后） | 发 **20–58 MB/s** | 社区实测（修复前 0.3–4 MB/s，见 [#133](../../pull/133)） |
| **MediaTek MT7922 / RZ616** | **~48 MB/s** | INFRA_AP HE80 + 256-token TX_FREE + A-MSDU（[#387](../../pull/387)） |
| **Realtek RTL8852BE**（按需） | 双向 **32–40 MB/s** | 单机实测（[#350](../../pull/350)） |
| **Intel BE200**（Wi-Fi 7） | 发 **~32 MB/s** · 跨信道并发收 **25.8 MB/s** | 并发全程 Wi-Fi 不掉线（[#439](../../pull/439)、[#528](../../pull/528)） |
| **Realtek RTL8922AE**（Wi-Fi 7，按需） | **22–33 MB/s** | Block Ack 提速后（[#256](../../pull/256)） |
| **Intel BE211**（Wi-Fi 7，Panther Lake） | 发峰值 **24.6 MB/s** · 收 **23.8 MB/s** | 持续发送 18 MB/s+（[#477](../../pull/477)） |
| **Realtek RTL8852CE** / **MT7902** | **~24.5 MB/s** / **~15 MB/s** | RTL8852CE 按需；MT7902 双向 A-MPDU 接收 |
| **Intel 并发模式 Wi-Fi 下行** | **156–200 Mbps** | 开启数据面加速（64 槽位 RX BA 重排 + 双异步 TAP） |

测试方法见 [docs/TESTING.md](docs/TESTING.md)。

## 支持的无线网卡

无需购买外置 USB 网卡，直接使用笔记本/主板自带 PCIe / CNVi 无线网卡。各型号按实机验证与实测表现分为五档等级：

| 等级 | 判定标准 |
|---|---|
| <img src="docs/badges/tier-diamond.png" alt="Diamond" height="24"> | 同时连 Wi-Fi（并发）+ 双向 AirDrop 稳定，且实测**收、发均达到 20 MB/s+**（附实测记录） |
| <img src="docs/badges/tier-platinum.png" alt="Platinum" height="24"> | 同时连 Wi-Fi（并发）+ 双向 AirDrop 稳定可用，且能正常归还 Windows Wi-Fi |
| <img src="docs/badges/tier-gold.png" alt="Gold" height="24"> | 按需模式下双向 AirDrop 稳定可用，且能正常归还 Windows Wi-Fi |
| <img src="docs/badges/tier-silver.png" alt="Silver" height="24"> | 真机已跑通双向 AirDrop，但仍有明显已知限制或仅单机初步验证 |
| <img src="docs/badges/tier-bronze.png" alt="Bronze" height="24"> | 驱动已内置并编译通过，或仅完成固件 / DMA 验证，尚未与苹果设备实测双向互传 |
| <img src="docs/badges/tier-unsupported.png" alt="Unsupported" height="24"> | 无上游固件或无开源用户态驱动路径 |

| 厂商 | 后端 | 型号 | 联网模式 | 支持等级 |
|---|---|---|---|---|
| **Intel** | `iwxradio` | AX201（常见 Qu/QuZ CNVi，如 `43F0`） · AX211（常规） | 同时连 Wi-Fi / 按需 | <img src="docs/badges/tier-diamond.png" alt="Diamond" height="24"> |
| **Intel** | `iwxradio` | AX200 · AX210 · AX203（Arrow Lake） · AX411 / Killer AX1690 · 9560 · 9462 | 同时连 Wi-Fi / 按需 | <img src="docs/badges/tier-platinum.png" alt="Platinum" height="24"> |
| **Intel** | `iwxradio` | AX201 少见 SoF/HR2 变体（[说明](docs/AX201-SOF.md)，`7AF0` + `SUBSYS_00748086`） | 同时连 Wi-Fi / 按需 | <img src="docs/badges/tier-silver.png" alt="Silver" height="24"><br><sub>149 信道自动用 20 MHz</sub> |
| **Intel** | `iwxradio` | AX211（Meteor Lake CNVi，`8086:7E40`，Ma） | 同时连 Wi-Fi / 按需 | <img src="docs/badges/tier-silver.png" alt="Silver" height="24"><br><sub>单机已测，异信道降速</sub> |
| **Intel** | `iwxradio` | BE201（Wi-Fi 7，CNVi，`8086:A840`，`8086:7740` 子系统 `00E0`–`00EC`） | 同时联网（实验性）/ 按需 | <img src="docs/badges/tier-silver.png" alt="Silver" height="24"><br><sub>并发大文件卡住、重连重启固件</sub> |
| **Intel** | `iwxradio` | BE200（Wi-Fi 7，MLD，`8086:272B`） | 同时连 Wi-Fi（实验性）/ 按需 | <img src="docs/badges/tier-silver.png" alt="Silver" height="24"><br><sub>跨信道并发接收峰值 25.8 MB/s，Wi-Fi 不掉线；A-MPDU 发送约 32 MB/s</sub> |
| **Intel** | `iwxradio` | AX211（Panther Lake，Sc CNVi，`8086:E440` 子系统 `0094`，GF 射频） | 同时连 Wi-Fi / 按需 | <img src="docs/badges/tier-silver.png" alt="Silver" height="24"><br><sub>单机已测双向，暂无测速记录</sub> |
| **Intel** | `iwxradio` | BE211（Wi-Fi 7，Panther Lake，Sc CNVi，`8086:E440`，WH 射频） | 同时连 Wi-Fi（实验性）/ 按需 | <img src="docs/badges/tier-silver.png" alt="Silver" height="24"><br><sub>发送峰值 24.6 MB/s，持续 18 MB/s 以上；接收 23.8 MB/s</sub> |
| **MediaTek / AMD** | `mtradio` | MT7925 / AMD RZ717 | 5 GHz 同时连 Wi-Fi / 按需 | <img src="docs/badges/tier-diamond.png" alt="Diamond" height="24"> |
| **MediaTek / AMD** | `mtradio` | MT7902 | 5 GHz 同时连 Wi-Fi / 按需 | <img src="docs/badges/tier-platinum.png" alt="Platinum" height="24"> |
| **MediaTek / AMD** | `mtradio` | MT7927 / AMD RZ738（`14C3:7927` / `6639` / `0738`，Wi-Fi 7） | 按需 | <img src="docs/badges/tier-silver.png" alt="Silver" height="24"><br><sub>实验性，单卡实测</sub> |
| **MediaTek / AMD** | `mtkradio` | MT7922 / AMD RZ616 | 5 GHz 同时连 Wi-Fi/ 按需 | <img src="docs/badges/tier-diamond.png" alt="Diamond" height="24"> |
| **MediaTek / AMD** | `mtkradio` | MT7921 / AMD RZ608 | 按需接管 | <img src="docs/badges/tier-silver.png" alt="Silver" height="24"><br><sub>双向已跑通，发送约 0.5 MB/s</sub> |
| **MediaTek** | `mtkradio` | MT7920（`14C3:7920`） | 5 GHz 同时连 Wi-Fi/ 按需 | <img src="docs/badges/tier-silver.png" alt="Silver" height="24"><br><sub>实验性，两台 Acer Nitro 实测双向传输，其中一台验证了同时上网</sub> |
| **Realtek** | `devourer` | RTL8852CE | 按需接管 | <img src="docs/badges/tier-gold.png" alt="Gold" height="24"> |
| **Realtek** | `rtw89radio` | [RTL8922AE（`10EC:8922`，Wi-Fi 7）](docs/RTL8922AE.md) | 仅按需接管 | <img src="docs/badges/tier-gold.png" alt="Gold" height="24"><br><sub>实测 22–33 MB/s</sub> |
| **Realtek** | `devourer` | RTL8852BE（`10EC:B852` / `B85B`） | 按需接管 | <img src="docs/badges/tier-silver.png" alt="Silver" height="24"><br><sub>单机实测，双向 32–40 MB/s</sub> |
| **Realtek** | `devourer` | RTL8822CE (`10EC:C822`) | 按需接管 | <img src="docs/badges/tier-silver.png" alt="Silver" height="24"><br><sub>单机已测双向，暂无聚合提速</sub> |
| **Realtek** | `devourer` | RTL8821CE (`10EC:C821`) | 实验性，仅按需 | <img src="docs/badges/tier-bronze.png" alt="Bronze" height="24"><br><sub>firmware/RX/pcap 已验证；贡献者已实测与 Mac 双向 AirDrop（#565）</sub> |
| **Realtek** | `devourer` | RTL8832CU（USB，`2357:0150`，C8852C die） | 仅按需（WinUSB 接管，期间不上网） | <img src="docs/badges/tier-gold.png" alt="Gold" height="24"><br><sub>双向实测，发送峰值约 7.6 MB/s、接收约 20 MB/s</sub> |
| **Realtek** | `devourer` | RTL8821CU（USB，`0BDA:C820`，Jaguar2 C8821C） | 仅按需（WinUSB 接管，5 GHz 40 MHz HT MCS7/40、2.4 GHz 20 MHz，期间不上网） | <img src="docs/badges/tier-bronze.png" alt="Bronze" height="24"><br><sub>🧪 实验性，本地适配（本仓库补丁）</sub> |
| 其他 | — | 高通 Qualcomm、博通 Broadcom、Lunar Lake 上的 Intel BE211（`8086:A840`）、老款 Intel 9260 / 9560（8–9 代平台）、其他 USB 网卡 | — | <img src="docs/badges/tier-unsupported.png" alt="Unsupported" height="24"> |

> **USB 网卡（实验性）**：Realtek RTL8832CU（USB，`2357:0150`）经 WinUSB 绑定后由 `nekodrop-radio-rtl.exe --usb 2357:0150` 驱动，仅按需接管：绑定与接管需管理员权限，AirDrop 期间该卡不上网，传完交还 Realtek / TP-Link 原厂驱动；断电重插后若停在驱动光盘模式，取卡时自动切回网卡模式。已与 iPhone 实测双向 AirDrop（PC→iPhone 峰值约 7.6 MB/s、iPhone→PC 约 20 MB/s），按需双向稳定、传完正常交还 Wi-Fi，定 Gold。另有 **Realtek RTL8821CU（USB，`0BDA:C820`）**，见下方注意。

> **RTL8821CU 注意**：使用前**必须禁用内置 `MI_00` 蓝牙**，并搭配**支持 LE 外设角色的外置 BLE 适配器**。启用 Realtek 蓝牙驱动后 radio 会停在 `polling FW boot`，且内置蓝牙不支持 LE 外设角色；否则可能“装得上但扫不到设备”。仅按需接管（5 GHz 40 MHz HT MCS7/40、2.4 GHz 20 MHz），实测约 1.5–2.9 MB/s，仍为实验性。

> **晋级与降级**：任一型号在提交对应标准的真机诊断报告与测速记录后即可晋级（Bronze → Silver → Gold → Platinum → Diamond）；若出现严重回归且长期无人维护，将降回对应等级。
> 未列出的无线网卡暂不支持 AWDL。完整 PCI ID、固件版本与适配新网卡指南见 **[网卡兼容性](docs/COMPATIBILITY.zh-CN.md)** · **[网卡状态与适配新网卡](docs/CARDS.zh-CN.md)**。

## 自助适配网卡

如果你的网卡不在兼容列表里，可以用仓库自带的 [**`add-wifi-card` 技能**](.agents/skills/add-wifi-card/SKILL.md)，或者直接交给开源的 [**`wifi-card-adapter` agent**](.claude/agents/wifi-card-adapter.md)。

- **技能**是适配方法：识别芯片和板卡版本，判断能否复用现有后端或需要移植哪些部分，然后构建、验证双向 AirDrop 和恢复 Windows Wi-Fi。它按阶段走：点亮（按需模式）→ 提速（Block Ack / A-MPDU，[如何判断瓶颈在空口还是上游](.agents/skills/add-wifi-card/references/throughput.md)）→ 同时连 Wi-Fi → 睡眠、扫描、停止和交还网卡的稳定性。还附带[和网卡主人远程实测的流程](.agents/skills/add-wifi-card/references/field-testing.md)。
- **agent** 按这个技能从头做到尾：读硬件 ID 或 issue，先评估再改代码，跑离线自测，最后给出改动说明和一份给网卡主人的测试步骤。它不会在你的电脑上装驱动或启动 radio，除非你明确要求并确认这台就是测试机。

1. 克隆源码，在编程助手中打开 `nekodrop` 仓库根目录。技能随源码提供，无需单独安装。

   ```powershell
   git clone https://github.com/zheznanohana/nekodrop.git
   cd nekodrop
   ```

2. 在 **设备管理器 → 网络适配器 → 网卡属性 → 详细信息 → 硬件 ID** 复制第一条完整 ID，并准备 Windows 版本。也可以用[诊断报告](docs/SUPPORT.zh-CN.md#反馈问题诊断报告)获取信息。
3. 在 Claude Code 中说「用 wifi-card-adapter 适配我的网卡」交给 agent，或调用 `/add-wifi-card` 自己一步步来；在 Codex 中调用 `$add-wifi-card`。其他助手可以直接读取 [`.agents/skills/add-wifi-card/SKILL.md`](.agents/skills/add-wifi-card/SKILL.md)，也可以手动按文档操作。
4. 不想自己动手？用 [**适配新网卡** issue 模板](../../issues/new?template=new_card.yml)提交硬件 ID 和诊断报告，愿意测试版本的话也请勾选。

> 请用 `add-wifi-card` 评估并适配我的网卡。硬件 ID 是 `<完整硬件 ID>`，系统是 `<Windows 版本和内部版本号>`。请先判断能否复用现有后端，并以按需模式验证双向 AirDrop 为目标。

实际可用范围以目标网卡的 Windows 实机结果为准。新的芯片、总线或固件接口可能需要单独移植。如需自购网卡参与社区适配，可查看 **[硬件适配补贴计划与收支记录](docs/SPONSOR.zh-CN.md)** 申请硬件补贴。

## 安装与回退

> [!WARNING]
> **免责声明**：安装和使用 nekodrop 涉及替换或接管无线网卡驱动及系统网络组件，存在导致 Wi-Fi 异常、驱动冲突或其他系统问题的风险。**强烈建议在安装或升级前先创建 Windows 系统还原点**（开始菜单搜索「创建还原点」→ 为系统盘启用保护 → 点击「创建」），并妥善备份重要数据。本软件按「现状」提供，不作任何明示或暗示担保，使用风险与损失需自行承担。

1. 确认环境：**Windows 10 2004+ / Windows 11 x64**、受支持的无线网卡、打开蓝牙。
2. 从 **[Releases](../../releases/latest)** 或官方主页 **[nekodrop.studiozhe.com](https://nekodrop.studiozhe.com/)** 下载 `nekodrop-<版本>-setup.exe` 并运行（`v3.3+` 安装包仅约 **19 MB**，首次安装会按本机网卡联网拉取对应 Wi-Fi 固件并校验 SHA-256；安装包由 SignPath 签名，目前用的还是测试证书，见[代码签名政策](docs/CODE-SIGNING.md)；若 Windows SmartScreen 弹出提示，点击「更多信息 → 仍要运行」即可；所有二进制均由本开源仓库构建，详见[隐私说明](docs/PRIVACY.md)）。
3. 点击系统托盘里的紫色小猫，打开 **允许接收**；iPhone 隔空投送设为 **所有人（10 分钟）**（或登录 Apple ID 开启「仅限联系人」）。
4. 如需使用 **OPPO 互传**、**小米互传**、**Quick Share**、**华为分享**、**LocalSend** 或 **跨生态中继**，在 **设置 → 互传与中继** 中按需开启即可。（预览版 2.7.4 起全新安装只带 AirDrop，先在 **设置 → 插件** 里打开对应模块；升级的用户原有功能都保留。）

**出问题了一键恢复**：开始菜单 → **nekodrop - restore Windows Wi-Fi**，网卡立即交还 Windows 原厂驱动。更多排查见 [常见问题](docs/SUPPORT.zh-CN.md)。

## 界面截图

<table>
  <tr>
    <td align="center"><img src="docs/screenshots/gpui-home.png" width="295" alt="全新 Rust + GPUI 主面板：雷达、拖拽与最近记录"><br><sub>全新 GPUI 主面板：Fluent 磨砂 + 雷达与拖拽收发</sub></td>
    <td align="center"><img src="docs/screenshots/gpui-settings.png" width="460" alt="全新 Rust + GPUI 一体化侧栏设置页"><br><sub>一体化侧栏展开：云母背景、主题色与卡片圆角实时调节</sub></td>
  </tr>
</table>

更多截图和全部功能说明：[使用指南](docs/USAGE.zh-CN.md)。

## 文档

| 文档 | 内容 |
|---|---|
| [使用指南](docs/USAGE.zh-CN.md) | 全部功能、安装细节、联网方式、Wi-Fi 加密、仅限联系人、OPPO 互传 / LocalSend / 中继、更新与卸载 |
| [常见问题](docs/SUPPORT.zh-CN.md) | 常见故障排查、一键回退、生成脱敏诊断报告 |
| [网卡兼容性](docs/COMPATIBILITY.zh-CN.md) · [网卡状态](docs/CARDS.zh-CN.md) | 全部 PCI ID、固件、单卡说明与适配新网卡指南 |
| [可发送文件类型](docs/FILE-TYPES.zh-CN.md) | 文件/文件夹发送规则与限制说明 |
| [全景架构](docs/ARCHITECTURE.zh-CN.md) · [工作原理](docs/HOW-IT-WORKS.zh-CN.md) | Rust 架构图、底层原理、开发进度与从源码构建 |
| [致谢与代码来源](docs/CREDITS.zh-CN.md) | 贡献者名单、上游开源代码来源与许可证 |
| [硬件适配补贴计划与收支记录](docs/SPONSOR.zh-CN.md) | 社区网卡适配补贴规则、申请流程与收支明细 |
| [模块制作指南](docs/MODULE-GUIDE.md) · [模块规范](docs/PLUGINS.md) | 自己写模块、权限和设置、上架插件商店 |
| [隐私说明](docs/PRIVACY.md) | nekodrop 会连接哪些地址、发送什么数据 |
| [代码签名政策](docs/CODE-SIGNING.md) | 安装包由谁签名、谁批准，目前的证书状态 |
| [更新日志](CHANGELOG.md) | 稳定版与预览版完整变更记录 |

## 交流群

欢迎加入 nekodrop 用户 QQ 群交流和反馈真机测试结果：**1137780084**

<p>
  <img src="docs/community/qq-group.jpg" width="240" alt="nekodrop 用户 QQ 群二维码，群号 1137780084">
</p>

社区友链：[LINUX DO](https://linux.do/)。

## 贡献者

[@ZyphrZero](https://github.com/ZyphrZero) 在 AX201 SoF/HR2 实机上验证了双向 AirDrop、不同带宽和联网模式，见[测试记录](docs/AX201-SOF.md)。

感谢 [@BaiBaiAi](https://github.com/BaiBaiAi)、[@XXD051030](https://github.com/XXD051030)、[@GGBond-cer](https://github.com/GGBond-cer)、[@DaiJiequn](https://github.com/DaiJiequn)、[@sh17632](https://github.com/sh17632)、[@YiHoooong](https://github.com/YiHoooong)、[@Yanlyn](https://github.com/Yanlyn)、[@lincoo2019](https://github.com/lincoo2019)、[@CarzyBilly](https://github.com/CarzyBilly)、[@Aobing-code](https://github.com/Aobing-code)、[@Futaoj](https://github.com/Futaoj)、[@Benson5650](https://github.com/Benson5650)、[@FaithAluten](https://github.com/FaithAluten)、[@CaoLiang114](https://github.com/CaoLiang114)、[@LiGonghao3](https://github.com/LiGonghao3)、[@Zhanyuanium](https://github.com/Zhanyuanium)、[@fysdm](https://github.com/fysdm)、[@xiaohei2333](https://github.com/xiaohei2333)、[@dddd-zdf](https://github.com/dddd-zdf)、[@xiaoyueRX](https://github.com/xiaoyueRX)、[@GUOLTAI](https://github.com/GUOLTAI)、[@leod86](https://github.com/leod86)、[@jebhi](https://github.com/jebhi)、[@Ptnan7](https://github.com/Ptnan7)、[@pedestrian139](https://github.com/pedestrian139)、[@mitang-tal](https://github.com/mitang-tal)、[@Kaleidoscope-C](https://github.com/Kaleidoscope-C)、[@Valtarean](https://github.com/Valtarean)、[@projecthorizon993](https://github.com/projecthorizon993)、[@luna-kaze](https://github.com/luna-kaze)、[@charleszhang309](https://github.com/charleszhang309)、[@RayrenSX](https://github.com/RayrenSX)、[@konik-yt](https://github.com/konik-yt)、[@mihomoQ](https://github.com/mihomoQ)、[@eitelkeit0708](https://github.com/eitelkeit0708)、[@cute-aaa](https://github.com/cute-aaa)、[@Anira-Dev](https://github.com/Anira-Dev)、[@zero1025](https://github.com/zero1025)、[@Windyskr](https://github.com/Windyskr)、[@Shigz007](https://github.com/Shigz007)、[@puppywang](https://github.com/puppywang)、[@yiming564](https://github.com/yiming564)、[@imReker](https://github.com/imReker)、[@nyako-cake](https://github.com/nyako-cake)、[@J1mmyLau](https://github.com/J1mmyLau)，以及所有提交真机日志和测试反馈的朋友。详细贡献见 [致谢](docs/CREDITS.zh-CN.md#贡献者)。

界面翻译（繁体中文、日语、韩语、法语、西班牙语、俄语、乌克兰语）在 [Crowdin](https://crowdin.com/project/nekodrop) 上协作，新文案先由 AI 补齐、标为待审核，欢迎熟悉当地用语的朋友直接在网页上校对和改译。

欢迎在 [Issues](../../issues) 反馈问题，提交时请附上[诊断报告](docs/SUPPORT.zh-CN.md#反馈问题诊断报告)。

## 赞助

赞助将优先用于补贴社区贡献者自购无线网卡进行适配开发与真机测试，收支明细与申请规则公开在 **[硬件适配补贴计划与收支记录](docs/SPONSOR.zh-CN.md)**。

<a href="https://afdian.com/a/nanohana"><img alt="爱发电" src="https://img.shields.io/badge/%E7%88%B1%E5%8F%91%E7%94%B5-nanohana-946ce6?style=for-the-badge"></a>
<a href="https://buymeacoffee.com/nanohana"><img alt="Buy Me a Coffee" src="https://img.shields.io/badge/Buy%20Me%20a%20Coffee-nanohana-FFDD00?style=for-the-badge&logo=buymeacoffee&logoColor=black"></a>

## 代码签名政策 / Code signing policy

Free code signing provided by [SignPath.io](https://about.signpath.io/), certificate by [SignPath Foundation](https://signpath.org/).

- **提交者 / Committers**：[@zheznanohana](https://github.com/zheznanohana)、[@Futaoj](https://github.com/Futaoj)
- **审核与签名批准 / Reviewer and approver**：[@zheznanohana](https://github.com/zheznanohana)
- **隐私政策 / Privacy policy**：[docs/PRIVACY.md](docs/PRIVACY.md)

目前发布版用的是测试证书，正式证书签发后切换。完整内容见[代码签名政策](docs/CODE-SIGNING.md)。

## 许可

**GPL-2.0**（[LICENSE](LICENSE)）；打包的第三方组件保留各自的许可证（[详情](docs/CREDITS.zh-CN.md#许可)）。

### 免责声明

- **独立项目与商标声明**：nekodrop 是独立开源项目，与 Apple、Microsoft、Google、华为、小米、OPPO、vivo、荣耀、Intel、MediaTek、Realtek 及任何设备或芯片厂商无任何隶属、合作或官方认可关系。AirDrop、iPhone、iPad、Mac 为 Apple Inc. 的注册商标；Windows 为 Microsoft Corporation 的商标；Intel 为 Intel Corporation 的商标；Quick Share、华为分享（Huawei Share）、小米互传（Xiaomi Share）、LocalSend 等名称及标识均归各自权利人所有，此处仅作兼容性说明。
- **互操作研究与合规使用**：本项目仅基于公开开源驱动、公开协议文档与跨生态互操作性研究构建，不包含任何受保密协议（NDA）约束的厂商专有源码或内部资料。使用者应自行遵守所在地无线电管理、网络安全及相关法律法规。
- **可选账号、插件与分发渠道边界**：「仅限联系人」等可选登录功能完全由用户自愿启用并在本地直连官方服务，本项目不收集、不存储、不中转任何账号凭据或传输文件；第三方插件、主题以及任何非本仓库 [GitHub Releases](https://github.com/zheznanohana/nekodrop/releases) 或官方主页 [nekodrop.studiozhe.com](https://nekodrop.studiozhe.com/) 分发的安装包均由各自发布者独立负责，与本项目无关。
- **无担保与风险自担**：nekodrop 运行时会通过用户态代理临时接管无线网卡，属于实验性软件，依据 GPL-2.0 按「原样（AS IS）」提供，不提供任何明示或暗示担保。因安装、使用或卸载本软件引发的网络中断、系统异常、数据丢失或兼容性风险均由使用者自行承担。

## Star 趋势

<a href="https://star-history.com/#zheznanohana/nekodrop&Date">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/svg?repos=zheznanohana/nekodrop&type=Date&theme=dark" />
    <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/svg?repos=zheznanohana/nekodrop&type=Date" />
    <img alt="Star History Chart" src="https://api.star-history.com/svg?repos=zheznanohana/nekodrop&type=Date" />
  </picture>
</a>
