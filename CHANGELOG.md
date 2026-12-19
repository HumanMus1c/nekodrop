# Changelog / 更新日志

> Release channels / 发布通道：
> - **Stable（稳定版 / Latest）**：长期保留、经过稳定基线锁定的版本。当前稳定版为 **`v3.5.4`**（首个稳定基线为 `v0.1.22`）。
> - **Preview（预览版 / Pre-release）**：持续迭代的预览版（客户端默认也会收到；取消勾选「包括预览版」就只收稳定版）；GitHub Releases 保留最新 5 个非稳定版（预览版、测试版），稳定版从 v2.8.0 起保留（已撤回的版本除外），历史 Git Tag 全部保留。

---

## v3.5.4 (Stable / 稳定版)

### 中文
- **Apple ID Plus 信任与联系人同步增强**：支持按需安装/卸载 Apple Root CA 信任、可选锁定请求头不回退、新增基于 App 专用密码的 iCloud CardDAV 联系人同步及 9 语言完整本地化。感谢 @luna-kaze（#596）。
- **互传（MTA）自动解包实况照片**：接收小米/OPPO/vivo 等互传发来的 `*@olive.zip` 实况照片压缩包时自动安全解包并按静图优先保存。感谢 @projecthorizon993（#595，修复 #594）。
- **多 Windows 会话防冲突、MT7922 Code 10 恢复与驱动库清理**：新增跨会话 `Global\nekodrop-ui` 单实例锁防止双会话抢占服务；交还厂商驱动遇到 Code 10 时（即使干净停止）自动触发设备重启并在必要时回退移除重扫以恢复 Wi-Fi/蓝牙；覆盖升级时自动清理 DriverStore 中未绑定的旧版 `winawdl_regproxy` 驱动包（#598）。
- **信道切换空闲判定与 Win10 跃点超时修复**：仅多播的 AWDL 数据计数不再误刷新单播活跃时间（避免卡在信道 6 迟迟不回切），并将 `awdl0` 路由跃点等待上限延长至 30 秒。
- **AirDrop 对端证书变更即时重探**：发送遇到 `receiver_changed` 时立即失效并重新探测该设备的缓存证书（#546）。
- **GPUI 菜单动画、阴影与 Wi-Fi 错误提示优化**：修复展开侧栏点选选项时悬停底色闪灭与滑动指示条不跟手问题，优化弹出菜单双向动画与柔和投影，统一各下拉菜单悬停高亮；为 `unsupported-network:*`（如 WPA/WPA2 混合 `tkip-group`）补齐中文/多语言友好说明与路由器配置指引，并在 `nekodrop-diagnostics.txt` 中补充 `wifiError` 诊断字段（#591）；修正 BE200 延迟监听重启日志文案（#597）。

### English
- **Apple ID Plus trust & contacts sync:** add managed Apple Root CA trust on enable/uninstall, optional locked request headers without fallback, app-password iCloud CardDAV contact sync, and 9-locale translations. Thanks to @luna-kaze (#596).
- **MTA Live Photo archive unpacking:** safely unpack incoming `*@olive.zip` Live Photo bundles on receive with still-image ordering and fallback. Thanks to @projecthorizon993 (#595, fixes #594).
- **Multi-session guard, MT7922 Code 10 recovery & DriverStore cleanup:** enforce a machine-wide `Global\nekodrop-ui` single-instance mutex across Windows sessions; restart (and fall back to remove + rescan) the Wi-Fi device when vendor hand-back hits Code 10 even after a clean stop; prune stale unbound `winawdl_regproxy` packages from DriverStore on upgrade (#598).
- **AWDL idle-channel check & Win10 metric timeout:** ignore multicast-only AWDL data frames when unicast counters are available so idle channel fallback is not blocked, and extend `awdl0` interface metric wait to 30 s.
- **AirDrop stale peer certificate eviction:** immediately invalidate and re-probe a peer's cached TLS certificate after `receiver_changed` (#546).
- **GPUI menu animation, shadows & Wi-Fi error localization:** smooth out expanded sidebar option-click crossfade and indicator glide, add bidirectional popup animations with flicker-free soft shadows and consistent dropdown hover rows, localize `unsupported-network:*` errors (such as `tkip-group`) with actionable guidance, include `wifiError` in exported diagnostics (#591), and clarify the BE200 late-listener restart log label (#597).

---

## v3.5.3 (Preview / 预览版)

### 中文
- **自动信道选择修复**：当对端 iPhone 的 AWDL 信道序列同时出现 44 与 149（或手机自身 Wi-Fi 与 AWDL 同在 149）时，优先选择对端停留时隙更多的 5 GHz 信道，不再在 149 为主时误切到 44（#590）。
- **Apple ID Plus 开关立即生效**：在设置中切换 Apple ID Plus 后立即保存生效，避免未点保存直接点登录时仍启动标准 Apple ID 助手。感谢 @AllureLove98（#587）。
- **输入框 IME 组字修复**：中文/日文等输入法在输入框组字期间，退格、删除、方向键、Home/End、回车和 Esc 交还输入法处理，不再打断组字。感谢 @AllureLove98（#588）。
- **启动外观预加载**：在创建主窗口前先读取已保存的深色模式、主题、字体与卡片圆角并激活调色板，消除启动瞬间闪白。感谢 @AllureLove98（#589）。

### English
- **Auto-channel selection fix:** when a peer's AWDL channel sequence contains both 44 and 149 (or shares 149 with its Wi-Fi slots), pick the 5 GHz channel with more AWDL slots instead of always forcing 44 (#590).
- **Immediate Apple ID Plus toggle:** persist `AppleIdPlusOn` immediately when toggled so starting sign-in before clicking Save launches the selected helper. Thanks to @AllureLove98 (#587).
- **IME composition preservation:** leave Backspace, Delete, arrow keys, Home, End, Enter and Escape to the platform IME while composition is active in text inputs. Thanks to @AllureLove98 (#588).
- **Startup appearance restore:** load the saved color mode, theme, font and card radius before opening windows to avoid an initial light-theme flash. Thanks to @AllureLove98 (#589).

---

## v3.5.2 (Preview / 预览版)

### 中文
- 在「设置 → 网卡与高级」顶部，固定信道和 AirDrop 5 GHz 频宽现在放在一起。支持手动调整的网卡只显示可用档位，选择会按网卡型号保存。
- 默认选「自动」，沿用原来的启动频宽。RTL8821CE 和 RTL8821CU 在 5 GHz 下默认使用 40 MHz，也可手动选 20 MHz。2.4 GHz 仍使用 20 MHz。
- MCP 排障报告增加频宽设置值，0 表示自动。

### English
- Pinned channel and AirDrop 5 GHz channel width now appear together at the top of Settings → Card & advanced. The width menu lists only supported choices and saves the selection per adapter model.
- Auto keeps the existing startup width. RTL8821CE and RTL8821CU default to 40 MHz on 5 GHz, with 20 MHz available manually. The 2.4 GHz width stays at 20 MHz.
- MCP reports include the configured width. A value of 0 means Auto.

---

## v3.5.1 (Preview / 预览版)

### 中文
- **Apple ID Plus（高级数据保护 / AIDV CMS 解析修复）**：在 Apple ID Plus 独立助手中先按 BER/DER CMS SignedData 规范解包封装内容再解析 Plist，修复部分账号登录时出现 `InvalidXmlUtf8` / `0x82` 解析失败的问题（#557）；标准 Apple ID 助手保持不变。感谢 @AllureLove98（#586）。
- **Windows mDNS 与 Bonjour 共存修复**：
  - 恢复 Windows 服务在启动 `awdld` 后将 `awdl0` IPv4/IPv6 接口跃点数设为 `9999`，避免 Wintun 默认跃点数（5）抢占组播路由并干扰 Apple Bonjour（`mDNSResponder`）。感谢 @pedestrian139（#584）。
  - Windows 下 `nekodrop-airdrop` 的 mDNS 与临时回包 socket 严格绑定到 `awdl0` 链路本地 IPv6 地址（不再监听全网卡 `[::]:5353`），并在 `awdl0` 地址轮换与接口重连时自动重绑。感谢 @pedestrian139（#585）。
- **互传联盟旧版 v1 独立发现（实验性，默认关闭）**：新增内置模块 `mtav1`，支持通过 BLE 识别 vivo、iQOO、荣耀、魅族、联想、三星、华硕、中兴等旧版互传联盟 v1 设备并自动与 OPPO 互传（v2）去重；当前阶段仅发现识别，暂不支持发送和接收。感谢 @HumanMus1c（#561、#538）。
- **服务日志防刷屏修复**：在 Rust 服务中补回 `awdld` 重复 `unhandled frame` 告警的每分钟汇总限流（首条输出后每分钟汇总条数），避免高频告警淹没 `service.log` 与 MCP 诊断缓冲区（#537）。

### English
- **Apple ID Plus (AIDV CMS parsing fix):** decode the BER/DER CMS SignedData encapsulated content before parsing the plist in the isolated Apple ID Plus helper, fixing `InvalidXmlUtf8` / `0x82` sign-in failures (#557) while leaving the standard Apple ID helper unchanged. Thanks to @AllureLove98 (#586).
- **Windows mDNS & Bonjour coexistence:**
  - Restore setting `awdl0` IPv4/IPv6 `InterfaceMetric` to `9999` after starting `awdld` in the Rust service so Wintun's default metric (`5`) does not hijack multicast routes from Apple Bonjour (`mDNSResponder`). Thanks to @pedestrian139 (#584).
  - Bind Windows `nekodrop-airdrop` mDNS and ephemeral sockets strictly to `awdl0`'s scoped link-local IPv6 address instead of wildcard `[::]:5353`, rebinding automatically on address rotation and link recovery. Thanks to @pedestrian139 (#585).
- **Experimental legacy MTA v1 discovery (opt-in, off by default):** add standalone built-in module `mtav1` for BLE discovery, brand recognition (vivo, iQOO, Honor, Meizu, Lenovo, Samsung, etc.) and OPPO Share (v2) deduplication. Discovery only in this preview; transfers follow in later updates. Thanks to @HumanMus1c (#561, #538).
- **Service log rate-limiting:** restore per-minute aggregation for repetitive `awdld` `unhandled frame` warnings in the Rust service so noisy links do not flood `service.log` or evict MCP diagnostic history (#537).

---

## v3.5.0 (Stable / 稳定版)

### 中文
- MCP 排障报告顶部新增速览：版本、Windows Build、无线网卡、模式与信道、在线协议、近 10 分钟分类事件。传输阶段和日志标出与采集时刻相差的秒数。
- 开启 MCP 后可回查最近 60 分钟的分类日志，最多 8192 条。报告列出实际覆盖时间，同类事件合并展示次数和首末时间；可按起止时间查询单条事件。
- 报告补充被接管网卡的驱动版本、启动状态和问题码，折叠重复过滤接口，省略未启用协议的默认缓冲区，保留手动修改项。
- 新增 Realtek RTL8821CE（10EC:C821）实验性按需模式支持。感谢 @yarkono-lab（#565）。

### English
- MCP reports open with the version, Windows build, wireless adapter, mode and channel, online protocols and ten-minute event count. Transfer stages and log entries show time relative to capture.
- Query up to 8,192 classified events from the last hour while MCP is enabled. Reports show actual coverage and group repeats with counts and first/last timestamps. Filter individual events by start and end time.
- Reports include driver versions, start status and problem codes for claimed adapters. Duplicate filter interfaces and inactive buffer defaults are omitted; custom values stay visible.
- Experimental on-demand support for Realtek RTL8821CE (10EC:C821). Thanks to @yarkono-lab (#565).

## v3.4.4 (Stable / 稳定版)

### 中文
- 商店插件现在可以在侧栏提供自己的原生应用。支持多页切换、表单输入、勾选框、操作列表、指标和进度。商店增加[开发文档](https://github.com/zheznanohana/nekodrop-store/blob/main/DEVELOPERS.md)和 Rust 示例。
- 从商店更新「竞速」至 1.0.4。七种协议同框显示，未开启的协议置灰。「我的成绩」可翻阅本机记录；底部「打开榜单」直达官网。上传配置需单独勾选，已发布的成绩也可以补传或撤回配置。
- 竞速榜支持九种语言，也可按同时或按需模式筛选。小米扫码只计接收，小米 Lyra 可计收发。
- 安装和补齐网卡固件时，若上游下载失败，自动尝试 Gitee 备用源，仍按内置 SHA-256 校验。
- 合入 #577 的九语言界面改进。修正 MediaTek 简写日志在诊断时间线上漏报已发现 AWDL 帧的问题（#576）。

### English
- Store plugins can now build native sidebar apps with multiple screens, forms, checkboxes, lists, metrics and progress. See the [developer guide](https://github.com/zheznanohana/nekodrop-store/blob/main/DEVELOPERS.md) in the store.
- Update Race to 1.0.4 in the store for all seven protocols, local history, a leaderboard shortcut and optional tuning profiles. You can now attach a profile after uploading a score or withdraw it separately.
- The leaderboard supports nine languages and filters by concurrent or on-demand mode. Xiaomi QR is receive-only; Lyra supports both directions.
- Wi-Fi firmware downloads now fall back to Gitee and verify the same built-in SHA-256 hashes.
- Localized desktop messages in all nine languages (#577). Fixed missing MediaTek AWDL counters in discovery reports (#576).

---

## v3.4.3 (Stable / 稳定版)

### 中文
- 修复 AirDrop 竞速传输完成后提示「传输计数不一致」的问题。发送和接收只统计文件内容，归档头、元数据和填充不再计入进度或速度。
- 竞速沿用 1,000,000,000 字节样本与 SHA-256 校验。原有竞速文件可直接复用，在插件商店更新「竞速」后重新跑一次即可。

### English
- Fixed AirDrop races ending in a byte count mismatch. Progress and speed now count file contents on both ends, excluding archive headers, metadata and padding.
- The 1,000,000,000-byte sample and SHA-256 checks are unchanged. Update Race in the plugin store and run again with your existing file.

---

## v3.4.2 (Stable / 稳定版)

### 中文
- 新安装默认勾选 AI 助手 (MCP)，首次启动开启只读访问。可在侧栏关闭，写入与调优分别授权。
- 插件商店新增「竞速」。安装后从侧栏选择协议、发送或接收，回到主页完成一次 1 GB 传输。
- 支持生成竞速文件、选择保存位置和校验文件。跑完先保留本机记录，可生成分享卡片，登录 GitHub 后自行选择是否上传成绩与调优配置。
- [竞速榜](https://nekodrop.studiozhe.com/race/) 支持总榜、协议榜、网卡榜及交叉筛选，分别统计最快和平均发送、接收速度。

### English
- New installations include the AI assistant (MCP) with read-only access by default. Writing and tuning require separate grants.
- Install Race from the plugin store, choose a protocol and direction, then complete one 1 GB transfer on Home.
- Choose a sample directory, verify the file and save a share card. Results stay local until you publish them; sharing a tuning profile is optional.
- Filter the [leaderboard](https://nekodrop.studiozhe.com/race/) by protocol and adapter for peak and average send or receive speed.

## v3.4.1 (Preview / 预览版)

### AI 助手 · MCP

- 安装程序新增可选 Rust MCP 组件，默认不勾选。侧栏打开 AI 助手，复制提示词或 JSON 即可连接本地客户端。读取、写入和性能调优分别控制。写入时长可选 30 分钟、1 小时、本次运行或永久。
- 支持按条件查询收发历史和日志分类，查看协议、无线电和传输阶段，搜索随版本发布的中英文 Wiki，调用排障与网卡适配工作流。
- 排障先给出初步判断和验证步骤，再生成包含系统、驱动、协议和传输记录的 Markdown 报告。可复制到用户群，或按 GitHub 模板准备反馈。
- 新增双端对测和手机实测流程、配置导出与速度中位数对比。服务在试验结束后恢复原网卡参数。
- 七条传输路径支持按 KiB 调节缓冲区，调优配置支持导出、校验导入和一键还原。商店可安装网卡实验包，也可导入本地 `.nekoexp` 文件。
- [使用指南](https://github.com/zheznanohana/nekodrop/wiki/MCP) · [实验包开发](https://github.com/zheznanohana/nekodrop/wiki/Experiments)

### AI assistant · MCP

- Opt-in installation of the Rust MCP bridge with native setup, read access, timed or persistent write access and a separate tuning switch.
- Filter transfer history and diagnostic logs. Inspect live protocols, radio state and transfer stages. Search the bundled Wiki and load troubleshooting and Wi-Fi adapter workflows.
- Get an initial assessment and one verification step, then share a Markdown report with Windows, driver and protocol evidence in chat or prepare a GitHub submission.
- Compare two-PC and phone-assisted transfers, export a radio profile and measure temporary settings with automatic restoration.
- Tune protocol buffers in KiB. Export, validate, import and restore tuning profiles. Install adapter experiments from the store or local files.
- [Setup and testing](https://github.com/zheznanohana/nekodrop/wiki/MCP-en)

---

## v3.4.0 (Stable / 稳定版)

从 3.3.4 或 3.3.5–3.3.7 预览版直接覆盖安装，保留账号、设置、插件和传输记录。 / Install over 3.3.4 or the 3.3.5–3.3.7 previews to keep your accounts, settings, plugins and transfer history.

### 互传 / Transfers

- 小米互传：补回两种网络同步请求的应答。手机暂时停止广播时，电脑保留现有接收连接；数据通道未满 8 条也能开始接收。登录后缺少接收身份时自动补注册。 / Xiaomi Share now handles both sync prefixes, keeps the receiver alive across missed announcements, starts with fewer than eight lanes and retries missing receiver registration. (#550)
- 小米互传：恢复 TCP 数据通道的低延迟设置，电脑发送时按手机请求协商，最多 32 条连接。 / Restore TCP_NODELAY on MiExpress lanes and support up to 32 connections when requested by the receiving phone. (#554)
- AirDrop：传输中持续收到数据时，即使管理帧短暂中断，也会保留设备。大文件发送合并写入，接收复用解码器，传输期间减少主动查询。 / Keep active AirDrop peers across gaps in management frames, batch writes, reuse receive decoders and reduce probes during transfers. (#548)
- 账号：新增可选的 Apple ID Plus 插件，安装后在 Apple ID 设置中开启。 / Apple ID Plus is an optional plugin. Enable it in Apple ID settings after installation. (#541)

### 首页与设置 / Home & Settings

- 雷达：设备出现或离开时，双环和圆心保持不动。单台设备显示在下方，多台设备的名称避开相邻图标。优化中心呼吸和收发进度动画。 / Keep the radar rings fixed, place a single peer below the hub, give labels more room and smooth the halo and transfer arcs.
- 触控：支持轻点、拖动滑块和惯性滚动。修复自定义系统字体下悬停提示引起的闪退，可在「常规」选择界面字体。 / Tap controls, drag sliders and scroll with inertia. Fix tooltip crashes with custom system fonts and choose a font in General. (#542)
- 多语言：修复切换语言后首页仍显示中文的问题，优化九种语言的布局和中文标点换行。 / Fix mixed-language controls on Home, adjust layouts for all nine languages and improve Chinese line breaks. (#553)
- 插件：卸载后移除对应入口并停止收发服务。卸载「模仿 Finder」后恢复普通窗口和默认发送方式。 / Remove stale controls and stop services when plugins are uninstalled. Removing Finder restores the standard window and send behavior.
- 更新与诊断：下载时猫咪图标的底色随进度上升。诊断报告和抓日志统一放在「关于与更新」，可查看最近收发阶段、字节数及小米接收超时环节。 / The cat tile fills as the update downloads. About & Updates groups log capture and diagnostics, including transfer stages, byte counts and Xiaomi receive timeouts.

### 网卡 / Wi-Fi

- 调整 MT7920 的队列和接收恢复、MT7921 / MT7922 的 QoS 数据帧，以及 AX211 Ma 的接收确认与并发调度。 / Tune MT7920 queueing and recovery, MT7921 / MT7922 QoS frames and AX211 Ma receive acknowledgments and concurrent scheduling. (#535, #536, #549)
- 新增 RTL8922AE-VS（10EC:892B）和 RTL8821CU（0BDA:C820）的实验性按需模式。RTL8821CU 需禁用内置蓝牙，并使用支持 BLE 外设模式的外接蓝牙适配器。 / Add experimental on-demand support for RTL8922AE-VS and RTL8821CU. For RTL8821CU, disable the built-in Bluetooth function and use a separate adapter with BLE peripheral support. (#534, #525)
- Intel AC 3165 可使用系统 Wi-Fi 驱动安装局域网互传，不接管网卡。 / Intel AC 3165 supports LAN-only installation using the Windows Wi-Fi driver. (#494)

---

## v3.3.7 (Preview / 预览版)

- 首页：修复切换语言后仍显示中文的问题，九种语言下的设备视图、拖放区和历史记录按文字宽度排版。 / Localize the home screen and fit device, drop and history controls across all nine languages. (#553)
- 触屏：拖动页面时随画面刷新滚动，松手后自然减速，再次按下即可停住。 / Touch scrolling follows the display refresh rate, coasts on release and stops on the next touch.
- 小米互传：接收端可在数据连接未满 8 条时开始传输。已登录但缺少接收身份时自动重试注册。 / Xiaomi Lyra can receive over fewer than eight connections and retries missing receiver registration after sign-in. (#550)
- 诊断报告：增加本次运行最近的收发阶段、传输字节数和小米接收身份状态。 / Diagnostics now include recent transfer stages, byte counts and Lyra receiver status. (#554)
- 插件：启动和热重载时按安装清单启用协议。卸载后关闭对应的收发服务、配对入口、中继快捷开关或拖放浮窗。 / Respect installed modules on startup and reload. Remove stale protocol, pairing, relay and floating drop controls on uninstall.

- 设置：优化中文标点换行。诊断报告和抓取日志统一放在「关于与更新」。 / Improve Chinese line breaks and group diagnostics and log capture under About & Updates.

- 模仿 Finder：安装插件后才显示开关。卸载后恢复普通窗口和默认发送方式。 / Show the Finder switch only when installed. Removing the module restores the standard window and default send behavior.

## v3.3.6 (Preview / 预览版)

- 字体：修复部分自定义系统字体下，悬停接收路径和插件状态时可能出现的闪退。「常规」新增界面字体选择，默认跟随 Windows，无法识别时回退。 / Validate Windows UI fonts before rendering tooltips and add a font selector with automatic fallback in General.
- 触控：支持单指轻点、滑动列表，以及拖动滚动条和圆角滑块。滑动时不触发沿途按钮。 / Tap controls, pan lists and drag the scrollbar or corner-radius slider with one finger.
- 更新：下载时白猫图标的底色先淡出，再随下载进度从下往上填满。首页和「关于与更新」同步显示进度与速度。 / The cat tile fades to gray and refills from the bottom during downloads. Home and About show progress and speed.

- 雷达：搜索、发现设备和传输时保持圆心与双环大小不变。设备中心落在外环上，增减设备时沿圆弧移位，四设备不再横向拉伸。 / Keep the radar center and guides fixed across discovery and transfers. Device centers follow the outer circle, including the four-device layout.
- 动效：中心光晕改为逐帧绘制，切回窗口时延续呼吸节奏。收发进度弧在进度更新时平滑接续，不再单独对齐端点像素。 / Draw the halo in sync with frames, preserve its phase on focus changes and smooth progress updates and arc caps.
- 诊断：识别统一引擎中的 AirDrop 进程，区分历史日志与本次启动记录（#545）。 / Recognize the unified AirDrop worker and flag stale diagnostics.

---

## v3.3.5 (Preview / 预览版)

> 这是预览版，稳定版仍为 v3.3.4。/ This preview does not replace v3.3.4 Stable.

### 账户 / Accounts

- 新增可选的 Apple ID Plus（#541）。在「插件 → 账户」安装后，需在 Apple ID 设置中单独开启。安装本身不改变登录方式；关闭、卸载或模块清单不可用时使用普通登录。 / Apple ID Plus is optional. Install it under Plugins → Account, then enable it in Apple ID settings. Installing alone does not change sign-in. Disabling or removing it, or a missing or unreadable module list, selects standard sign-in.
- 已离线核验模块切换，不代表所有安全密钥或账户均已实测。 / Module selection was tested offline, not with every security key or account.

### AirDrop

- **新增 Realtek RTL8821CU（USB，实验性）支持**（RTL8821CU 拉起修正来自 DropBridge）：`nekodrop-radio-rtl.exe --usb 0bda:c820`；服务、安装器与 WinUSB 驱动包识别 `0BDA:C820` 的 `MI_02` 无线功能，仅按需接管；5 GHz 40 MHz（HT MCS7/40）、2.4 GHz 20 MHz，单空间流。**当前局限**：实测约 1.5–2.9 MB/s，速率仍不高；使用前必须禁用内置 `MI_00` 蓝牙（启用后 radio 会停在 `polling FW boot`），PC→iPhone 的发现与按需唤醒需另配支持 BLE 外设角色的外部蓝牙适配器。 / **Experimental Realtek RTL8821CU (USB) support** (RTL8821CU bring-up fixes from DropBridge): `nekodrop-radio-rtl.exe --usb 0bda:c820`; the service, installer and WinUSB package recognize the `MI_02` WLAN function of `0BDA:C820`, on-demand only; 40 MHz HT MCS7/40 on 5 GHz, 20 MHz on 2.4 GHz, one spatial stream. **Current limitations**: about 1.5–2.9 MB/s measured, still modest; disable the built-in `MI_00` Bluetooth before use (enabling it stalls the radio at `polling FW boot`), and AirDrop discovery and on-demand wake for PC→iPhone require a separate external BLE adapter with the LE peripheral role.
- MediaTek MT7921（RZ608）：AWDL 数据帧改用 QoS 格式发送（单播 TID 0、组播 TID 6），与苹果设备一致。iPadOS 26.4（Apple N1）会丢弃普通数据帧，此前 iPad 看不到电脑，电脑也连不上 iPad。MT7922 / MT7920 的组播同样改为 QoS。 / MediaTek MT7921 (RZ608) sends AWDL data as QoS Data (unicast TID 0, multicast TID 6), as Apple devices do. iPadOS 26.4 on Apple N1 drops plain Data, so iPads could not see the PC and the PC could not reach them. Multicast on MT7922 / MT7920 is QoS Data too.
- 修复传到一半卡住、随后手机看不到电脑的问题：awdld 以前在 2 秒没收到某台设备的 Action 帧后就把它移出对端表，在它下一个 MIF 之前，双向的数据帧全被丢弃。iPhone、iPad 传输中常有 2–9 秒没有被我们收到的 Action 帧，但数据还在发，于是 TCP 卡住，黑洞看门狗接着换 AWDL 地址，电脑从分享列表里消失。现在对端在最后一个 Action 或 Data 帧之后保留 10 秒，选举仍只跟随 2 秒内听到的设备。只在 MT7921 上实测。 / Fix transfers that stall and the PC then dropping out of the share sheet: awdld removed a peer 2 s after its last Action frame and dropped every frame to and from it until its next MIF. iPhones and iPads often send no Action frame we hear for 2-9 s mid-transfer while still sending Data, so TCP stalled, the black-hole watchdog then rotated the AWDL address and the PC vanished from the sheet. A peer now stays 10 s after its last Action or Data frame; the election still follows only peers heard in the last 2 s. Tested on MT7921 only.
- 传输时降低主动查询频率，仍持续监听新设备。发送合并分块写入，接收复用压缩块解码器。 / Reduce active queries during transfers without pausing discovery. Coalesce upload chunk writes and reuse the block decoder.
- MT7920：仅对该型号调整发送队列深度及接收端 Block Ack 恢复逻辑（#536）。 / Scope transmit queue and stale RX Block Ack recovery changes to MT7920.
- Intel AX211 Ma（8086:7E40）：调整接收端 Block Ack 和并发模式下的 Wi-Fi 让行（#549）。 / Adjust receive Block Ack and concurrent Wi-Fi scheduling on AX211 Ma.
- 新增 Realtek RTL8922AE-VS（10EC:892B）实验性按需模式（#534）。 / Add experimental On-Demand support for RTL8922AE-VS.

### 客户端与安装 / Client and setup

- 根据可用空间调整雷达双环大小和间距，恢复 3.2.0 的呼吸节奏；侧栏提示改为在窗口内绘制，避免延迟创建悬浮提示（#542 相关）。 / Resize and space radar rings, restore the 3.2.0 breathing cycle and draw sidebar hints inline.
- 仅有 Intel AC 3165 的电脑可以安装局域网共享功能，继续使用系统 Wi-Fi 驱动，不接管网卡、不启用 AirDrop（#494）。 / Allow LAN sharing on AC 3165 without taking over Wi-Fi or enabling AirDrop.

---

## v3.3.4 (Stable / 稳定版)

> v3.3.4 是首个采用 Rust + GPUI 客户端的稳定版，接替 v3.2.0。已安装同版本预览版的用户无需重装。 / The first stable Rust + GPUI client replaces v3.2.0. The installer is identical to the v3.3.4 preview.

### 首页与插件 / Home & plugins

- 首页雷达只保留两道浅灰圆环。淡色光晕从本机图标背后缓慢展开、收回，图标和边框保持不动。搜索时隐藏“本机”字样，短窗口为圆环和提示重新分配空间。切到设置、最小化或关闭系统动画时停止波纹。 / A soft halo expands and contracts behind the fixed hub, with two subtle guide rings. Compact windows balance the rings and search text. Waves pause in settings, when minimized, or with system animations off.
- 传输进度暂时不变时，进度弧仍有轻微明暗变化。弧长只表示真实进度，不再额外显示亮点。 / Transfer arcs gently pulse between progress updates without moving the endpoint or adding a dot.
- 插件和商店的安装按钮使用主题色和下载图标。卸载、撤销仍用中性色。 / Install buttons use the accent color and a download glyph where space allows. Remove and undo stay neutral.
- #542：右上角外观按钮改为在标题栏显示当前模式，不再弹出悬浮提示。原机闪退待复测。 / The appearance button shows the current mode inline instead of opening a tooltip. The reported crash still needs confirmation on the affected PC.

### 托盘窗口 / Tray window

- 修复断开外接屏或切换显示器时，桌面可能出现大块透明空窗的问题。托盘的后台窗口保持隐藏，首页和设置仍可正常打开。 / Keep the tray helper hidden when a monitor disconnects or the display layout changes, without suppressing the main window or settings.

### 关于与更新 / About & updates

- 版本卡和官网入口使用随主题变色的猫咪图标。更新选项收进「更新设置」，保留手动检查、自动检查、预览版、下载源和安装包清理。 / The version card and website use the themed cat icon. Manual updates stay up front; expand Update settings for automatic checks, previews, download sources and installer cleanup.
- 「生成诊断报告」与托盘菜单共用同一套保存流程。需要完整运行日志时，可单独点「抓取日志」。 / Save a diagnostic report using the same action as the tray, or collect logs separately with the installed tool.
- 新增官网、GitHub Wiki、问题反馈、QQ 群、Telegram、许可证和第三方组件入口。 / Added links to the website, GitHub Wiki, issues, QQ, Telegram, license and third-party credits.

## v3.3.3 (Preview / 预览版)

> **v3.3 全新 Rust + GPUI 原生客户端（预览版）**：整套前端从 C# WPF 重写为 **Rust + GPUI**（零 .NET、零 WebView2），安装包从约 **78 MB 缩减至 19 MB**，支持 Windows Fluent 磨砂/云母材质、一体化可折叠侧栏与富媒体系统通知。覆盖安装保留全部设置、账号、历史与插件；稳定版通道仍保留 `v3.2.0`。 / **v3.3 Brand-new Rust + GPUI native client (Preview)**: rewritten from C# WPF (zero .NET, zero WebView2), installer shrunk from **~78 MB to 19 MB**, with native Fluent materials, unified expandable sidebar, and rich notifications. Installs in place while preserving all settings, accounts, history, and plugins; Stable stays on `v3.2.0`.

### AirDrop 收发与设备发现 / AirDrop Discovery & Transfers

- **按需搜索，收发不打断**：后台启动时仅按接收设置监听，不再主动发起搜索；打开首页或访达视图才开始查找设备，关窗后保留 90 秒且不打断进行中的收发；回到空雷达时重新唤醒附近设备。 / *On-demand discovery: passive listen on startup until Home or Finder opens, stays warm 90 s after closing without interrupting active transfers, and re-wakes peers on an empty radar.*
- **修复设备重连状态错乱**：修复 iPhone 重新出现后，接收请求误挂到旧灰色卡片或同一台手机显示两次的问题；接收确认、进度与发送目标独立维护，旧目标不能用于发送。 / *Fixed stale/duplicate device cards on reconnect; receive confirmation/progress is isolated from outbound send targets.*
- **更稳的传输过程**：从收到请求到上传结束暂停后台探测与额外蓝牙唤醒；修复确认时断线、链接附带文件与引擎重启后接收状态残留的问题；发送成功与取消提示自动收起。 / *Pauses extra background probes and BLE wakes during active transfers; fixes mid-accept disconnects, link attachments, and stuck states after engine restarts; auto-dismisses sent/cancelled prompts.*
- **网络切换与 mDNS 韧性**：热切换地址时单次读不到 `awdl0` 不再立即断连；首次加入 mDNS 失败自动重试，无需重启客户端。 / *Transient `awdl0` read misses during address hot-switching no longer drop connections; initial mDNS join failures retry automatically.*
- **兼容单播 mDNS 应答**（[#539](https://github.com/zheznanohana/nekodrop/pull/539)，感谢 [@J1mmyLau](https://github.com/J1mmyLau)）：兼容只回单播 QU 的设备，同进程广播和浏览监听共享应答并保留组播回退，临时端口异常不再清空设备列表。 / *Unicast QU mDNS support (#539, thanks @J1mmyLau) with multicast fallback and resilience against transient port errors.*

### 网卡与诊断 / Wi-Fi Cards & Diagnostics

- **实验性支持 Arrow Lake 平台 Intel BE201 (FM)**（[#540](https://github.com/zheznanohana/nekodrop/pull/540)，感谢 [@nyako-cake](https://github.com/nyako-cake)）：支持 `8086:7740` 上的 BE201（FM），按子系统 ID 区分同编号的 AX203 / AX211，补齐按需固件、安装识别与诊断报告（作者已验证无线电启动与 Wi-Fi 连接，实机 AirDrop 传输欢迎反馈）。 / *Experimental Intel BE201 (FM) on Arrow Lake `8086:7740` (#540, thanks @nyako-cake), distinguished from AX203/AX211 by subsystem ID, with on-demand firmware, installer detection, and diagnostics.*

## v3.3.2 (Preview / 预览版)

> 打磨全新 **Rust + GPUI** 原生前端：首页与设置合二为一、接入顺滑过渡动效，新增深浅色一键切换与卡片圆角实时调节。 / *Polishes the new **Rust + GPUI** frontend with a unified Home & Settings sidebar window, smooth transitions, instant light/dark/system cycling, and live card corner-radius controls.*

### 首页与一体化侧栏 / Unified Home & Sidebar

- **首页与设置合一**：点击左侧图标展开对应设置页，点「首页」收回；靠右向左展开、靠左向右展开并避开任务栏，收回时同步缩小窗口与毛玻璃背景。 / *Home and Settings share one expandable window opening away from the screen edge and taskbar, shrinking the window and backdrop cleanly on collapse.*
- **可折叠侧栏与窗口记忆**：左上角 `☰` 可隐藏/展开侧栏（收起只减侧栏宽度、不拉伸卡片）；首页与设置分别记住各自宽度、共用最后调整的高度。 / *Collapsible sidebar (`☰`) without stretching cards; Home and Settings remember independent widths while sharing height.*
- **导航与状态保留**：收发状态改成下拉入口，Wi-Fi 和「关于与更新」移到左下并在当前窗口打开；首页保留待发文件、设备和最近记录，切换分类保留设置草稿。 / *Status moved to a dropdown, Wi-Fi and About/Updates moved to the lower-left (opening in-window), preserving staged files, devices, history, and setting drafts.*
- **雷达与过渡动效**：雷达恢复同心圆且轨道/波纹避开文字；接收进度环显示在发送方头像上并移除重复顶部进度条；展开/收回、侧栏选中条、开关与视图切换加入平滑过渡，尊重 Windows 动画设置，空闲时停止雷达动画。 / *Concentric radar rings with text-aware layout, avatar progress rings, and smooth panel/sidebar/switch transitions respecting Windows animation settings.*

### 外观与设置 / Appearance & Settings

- **深浅色一键切换**：点右上角图标在跟随系统、深色与浅色间循环切换并保存（固定明暗主题仍使用自身配色）。 / *Top-right icon cycles System / Dark / Light mode and saves your preference.*
- **卡片圆角调节与设置重组**：常规页新增卡片圆角实时调节与重置，接收目录与「打开文件夹」集中到常规页为首页腾出最近记录空间；重组所有设置分区并按选项显隐相关项，优化中文换行与插件卡片精简显示。 / *Live card corner-radius slider with reset, consolidated receive folder setting, contextual settings layout, cleaner text wrapping, and deduplicated plugin badges.*

## v3.3.1 (Preview / 预览版)

> 为全新 **Rust + GPUI** 客户端恢复原生 Windows Fluent 磨砂/云母材质，大幅升级富媒体 Windows 通知，并优化 iPhone → 电脑接收链路。 / *Restores native Windows Fluent Mica/Acrylic backdrops in the **Rust + GPUI** client, upgrades rich Windows notifications, and optimizes iPhone → PC receive buffers.*

### Fluent 窗口与交互 / Fluent Materials & Polish

- **原生磨砂与云母背景**：GPUI 首页与发送窗使用轻磨砂（Acrylic），设置、历史与 Wi-Fi 使用系统云母（Mica）；透明效果留在背景层，修正深色文字、卡片灰边与雷达区发暗；关闭系统透明、启用高对比度或不支持合成时退回实色。 / *Acrylic on Home/Send and system Mica on Settings/History/Wi-Fi; fixes dark text contrast and radar dimming with automatic solid fallback.*
- **兼容现有主题包材质**：复用现有主题包的 Mica、Mica Alt、Acrylic 与实色配置，无需更换主题包；漫画和墨色主题保留实色。 / *Reuses existing theme pack material settings; manga and ink themes remain solid.*
- **细节排版优化**：优化接收气泡与本机图标间距、居中网格操作、去掉重复发送状态，改进设置标签留白并显示当前选中主题名。 / *Refined bubble spacing, centered grid actions, removed duplicate send statuses, and improved settings spacing.*

### 富媒体 Windows 通知 / Rich Windows Notifications

- **按内容类型展示预览**：接收请求区分照片、视频、链接与文件并展示发送方预览；统一请求标识，修复重复弹窗、点击接受/始终接受/拒绝无效及过期请求仍显示接收中的问题。 / *Type-aware transfer requests with sender previews; unified request IDs fixing duplicate toasts, broken actions, and stale expired states.*
- **图片、视频封面 & 链接卡片**：收到照片直接出图，视频优先用 Windows 提取封面；修复 iPhone 分享 `.url` 被当成普通文件的问题并支持 `.webloc`；B 站（含 `b23.tv`）与 YouTube 分享尝试联网抓标题与封面（超时/离线保留链接和操作），通知操作支持冷启动与已运行状态。 / *Inline photo previews, Windows-extracted video covers, proper `.url` / `.webloc` handling with Bilibili (`b23.tv`) & YouTube metadata fetching, and warm/cold-start click actions.*
- **完整传输结果反馈**：补齐接收中断、发送成功、部分送达、失败、中继结果及复制反馈；收发窗口处于前台时避免重复提示，未答复请求在失焦后仍会提醒。 / *Full status notifications for interruptions, partial deliveries, failures, relay results, and clipboard copies.*

### iPhone → 电脑 / iPhone → PC

- **接收缓冲区复用**：AirDrop 复用接收缓冲区，避免每次短读清零 256 KiB 并减少热路径分配；最后一笔传输结束后恢复按需模式快速释放。 / *Reuses AirDrop receive buffers to avoid per-read 256 KiB zeroing and hot-path allocations; restores fast on-demand release.*
- **分段耗时诊断**：`airdrop-speed.log` 新增 RX 接收、收尾、应答分段计时与吞吐，不写入文件名、链接或设备名。 / *Adds redacted RX phase timings and throughput breakdown to `airdrop-speed.log`.*

---

## v3.3.0 (Preview / 预览版)

> nekodrop 换了全新的 Windows 客户端，安装包从约 78 MB 减到 19 MB。直接覆盖安装即可升级，设置、账号、历史和插件都会保留。想用稳定版请留在 `v3.2.0`。 / nekodrop has a brand-new Windows client, and the installer is down from about 78 MB to 19 MB. Install over your current version; settings, accounts, history and plugins are kept. To stay on Stable, keep `v3.2.0`.

**新客户端 / New client**

- **界面用 Rust + GPUI 重写**，替换原来的 WPF 客户端，不再需要 .NET。升级时会清理安装目录里的旧版文件。 / **The interface is rewritten in Rust with GPUI**, replacing the WPF client. It no longer needs .NET, and upgrading removes the old client's files from the install folder.
- **安装包更小，首次安装可能需要联网**（[#501](https://github.com/zheznanohana/nekodrop/pull/501)，感谢 @Futaoj）：多个引擎合并成一个程序；Wi-Fi 固件不再全部打包，安装时只下载你的网卡需要的那份，并校验 SHA-256。 / **Smaller installer; the first install may need internet access** (#501, thanks @Futaoj). Most engines now share one program. Setup downloads only the Wi-Fi firmware your card needs and checks its SHA-256, instead of bundling all of it.
- **主面板点到别处不再自动收起**，拖动后会记住位置。雷达、列表、网格只装了一种时，不再显示切换条。 / **The main panel stays open when you click elsewhere** and remembers where you dragged it. The view switcher is hidden when only one view is installed.
- **旧主题可能和以前不一样**：配色等通用设置仍然有效，但新客户端不支持主题里的 WPF 样式（XAML）。 / **Older themes may look different**: colors and other common settings still work, but the new client does not support WPF styles (XAML) inside a theme.

**传输 / Transfers**

- **AirDrop 不会再发给同名的另一台设备**（[#507](https://github.com/zheznanohana/nekodrop/pull/507)，感谢 @RayrenSX）：发送和重试都会核对是不是你选中的那台；对方变了会请你重新选择。默认设备有多个同名匹配时，也会请你手动选。 / **AirDrop no longer sends to a different device with the same name** (#507, thanks @RayrenSX). Every send and retry checks that it is the device you picked, and asks you to choose again if it changed or if several devices match your default.
- **AirDrop 传输时暂停其他蓝牙搜索**，减少对传输的干扰。 / **Other Bluetooth discovery pauses during AirDrop transfers** to reduce interference.
- **修复同时连着网线和 Wi-Fi 时，华为手机找不到电脑**（[#527](https://github.com/zheznanohana/nekodrop/issues/527)，感谢 @dreamaplely）：华为分享现在优先使用 nekodrop 连接的 Wi-Fi。 / **Fixed Huawei phones not finding a PC that is on both Ethernet and Wi-Fi** (#527, thanks @dreamaplely). Huawei Share now prefers the Wi-Fi network nekodrop is connected to.

**网卡 / Wi-Fi cards**

- **Intel BE200 发送大幅提速**（[#528](https://github.com/zheznanohana/nekodrop/pull/528)，感谢 @konik-yt）：作者实测发给 iPhone 从约 4 MB/s 提升到 32 MB/s，连续发送也不再掉速。 / **Much faster sending on Intel BE200** (#528, thanks @konik-yt): from about 4 to 32 MB/s to an iPhone in the author's test, and later sends no longer slow down.
- **Realtek RTL8832CU（USB）更稳定，升为 Gold**（[#531](https://github.com/zheznanohana/nekodrop/pull/531)，感谢 @imReker）：网卡卡死时不再留下关不掉的进程；重新插上后如果变成「驱动光盘」，会自动切回网卡。 / **Realtek RTL8832CU (USB) is more stable and now rated Gold** (#531, thanks @imReker). A stuck adapter no longer leaves a process that cannot be closed, and one that comes back as a driver CD is switched back to Wi-Fi.
- **识别更多 MediaTek MT7922**（[#532](https://github.com/zheznanohana/nekodrop/pull/532)，感谢 @projecthorizon993；[#529](https://github.com/zheznanohana/nekodrop/issues/529)，感谢 @huabuyu233）：支持硬件 ID 为 `0B48:7922` 的型号，例如 Redmi Book Pro 15 2023 上的这张。 / **More MediaTek MT7922 cards are recognized** (#532, thanks @projecthorizon993; #529, thanks @huabuyu233): those with hardware ID `0B48:7922`, such as the one in the Redmi Book Pro 15 2023.
- **修复服务异常退出后网卡一直被占用、只能重启电脑**（[#526](https://github.com/zheznanohana/nekodrop/issues/526)，感谢 @Blossom-star）：服务退出时，Windows 会一起结束它启动的网卡程序。 / **Fixed the card staying locked until a reboot after the service crashed** (#526, thanks @Blossom-star). Windows now ends the radio programs together with the service.

**插件 / Plugins**

- **修复卸载或更新运行中的插件时提示「另一个程序正在使用此文件」**：现在会先停止插件再操作，卸载前也会请你确认。 / **Fixed "another program is using this file" when removing or updating a running plugin**. The plugin is stopped first, and removal asks for confirmation.

**从 3.2.5～3.2.7 测试版升级 / Coming from the 3.2.5–3.2.7 test builds**

- 修复点「接收文件保存位置 → 更改…」闪退、快捷方式图标空白，以及滚动条无法拖动。 / Fixed the crash when changing the receive folder, blank shortcut icons, and scroll bars that could not be dragged.

**贡献者 / Contributors**

- [@Futaoj](https://github.com/Futaoj)：统一引擎与按需下载固件 / the unified engine and on-demand firmware（#501）。
- [@RayrenSX](https://github.com/RayrenSX)：#507。
- [@konik-yt](https://github.com/konik-yt)：#528。
- [@imReker](https://github.com/imReker)：#531。
- [@projecthorizon993](https://github.com/projecthorizon993)：#532。
- 问题反馈 / Reports：[@Blossom-star](https://github.com/Blossom-star)（#526）、[@dreamaplely](https://github.com/dreamaplely)（#527）、[@huabuyu233](https://github.com/huabuyu233)（#529）。

[全部改动 / Full comparison](https://github.com/zheznanohana/nekodrop/compare/v3.2.4...v3.3.0)

---

## v3.2.7-alpha (Alpha / 测试版)

**GPUI Windows 测试版，覆盖现有安装，不支持并排安装。** 日常使用建议留在稳定版。

- 同步主线至 3.2.4，包括 TUN 重连、AX201 / MT7902 调整及文本中继修复。三个设备视图空闲时显示传输协议。
- 首页和发送页只列出已安装的雷达、列表、网格；只剩一个时隐藏切换条。插件页有待应用的模块变更时，底部固定显示放弃与应用，确认框列出具体改动。
- 主面板不再因短暂失焦自动收起；统一中文拖放浮窗字重并增加文字空间。
- AirDrop 传输时暂停竞争的蓝牙发现，保留正在传输的 MTA，并在传输期间维持服务活跃。成功发送的上传耗时与对端确认耗时记录在 %LOCALAPPDATA%\nekodrop\airdrop-speed.log。实际速率仍需同机实测。

**Experimental GPUI build.** Replaces the existing installation. Includes mainline 3.2.4 changes, installed view filtering, a fixed module apply bar, focus and drag caption fixes, and Bluetooth coordination during AirDrop. Real-device throughput varies.

---

## v3.2.6-alpha (Alpha / 测试版)

**GPUI 原生 Windows 客户端的功能对齐版，仅供手动测试。** 沿用原安装位置，覆盖安装会替换现有客户端和服务，并非并排安装。日常使用建议继续用稳定版。

- 界面支持 9 种语言（跟随系统 + 8 种）并可即时切换，收件按语言归类可设置；设置中可以选择更新下载源。
- 补齐小米互传：小米账号扫码登录、SSID 与网络密钥、配对二维码窗口、退出登录；网卡页可以手动选择网卡与型号。
- 中继规则编辑器恢复：规则增删、来源/去向选择、附近设备扫描和规则流向图；来件请求用系统通知询问接收或拒绝，通知里可以直接同意。
- 「完全像 Finder」文件窗口、主窗口状态横幅、发送页逐文件列表与移除、拖浮窗逐文件移除和无效文件提示；全局快捷键被占用时会提示。
- Apple ID / 证书界面重排并修正被裁切的按钮与间距，补上验证码步骤、进度指示和状态配色；确认与警告改用应用内主题窗口。
- 长文案统一省略号截断，按钮宽度随文本伸缩；历史列表虚拟化，大数据量下不再一次性构建全部行。
- 修复：快捷键录制、语言切换后资源管理器菜单未更新、诊断报告串、商店确认文案换行、极小窗口布局、若干无障碍与空状态问题。

**Windows GPUI testing build.** Replaces the existing installation. Adds nine-language switching, Xiaomi account QR sign-in and pairing, the relay editor with a flow view, the Finder-style window, themed confirmation dialogs, dynamic text fitting and a virtualized history list. Not recommended for production.

---

## v3.2.5-alpha (Alpha / 测试版)

**GPUI 原生 Windows 客户端，供手动测试。** 沿用原安装位置，覆盖安装会替换现有客户端和服务，并非并排安装。日常使用建议继续用稳定版。

- 主界面、发送、历史记录、设置和托盘接入 Rust 收发控制器。雷达与页面切换采用非线性动效，不需要 WebView2。
- 在主线 v3.2.3 上移植 v3.2.1-alpha 的统一引擎与按需固件，保留后续网卡、AWDL IPv6、小米互传和文件处理修复。华为分享和插件宿主仍为独立进程。
- 首装可能需要联网。先校验本机缓存，缺少固件时按网卡下载并核对 SHA-256，完成后才停止旧服务。更新检查沿用主线通道，安装需用户确认。
- **已知限制**：主要适配中文浅色界面，Apple ID 登录/导入、Finder、商店、主题与部分高级设置尚未完整迁移。未覆盖所有实体网卡与跨设备互传场景。

**Windows GPUI testing build.** Replaces the existing installation. Combines the mainline fixes through v3.2.3 with the unified Rust engine and hardware-specific, SHA-256-verified firmware from v3.2.1-alpha. Internet access may be required during setup. Chinese light UI first; Apple ID onboarding, Finder, store, themes and advanced controls are incomplete. Not recommended for production.

---

## v3.2.4-alpha (Alpha / 测试版)

**仅供自愿测试，不是稳定版。** 这是 Rust 桌面迁移分支的首个 Alpha。安装器沿用现有应用 ID，会替换已安装客户端、服务和相关组件，不支持并排安装。需要 Windows 10 19041+ x64 或 Windows 11 及 WebView2 Evergreen。请保留重要数据，生产环境建议留在稳定版。

- 主窗口和设置迁移到 Tauri 2 + WebView2，托盘及拖放面板由 Win32 / Direct2D 绘制。默认隐藏 45 秒后释放 WebView。
- 收发进度、实时速率、完成动效和部分送达的历史记录已接入新客户端。
- 已知限制：部分布局和主题与 WPF 有差异，不执行旧主题的 XAML。六协议真机互传、升级兼容性和第三方插件仍需更多设备验证。

**Opt-in test build, not stable.** This Rust desktop Alpha uses Tauri 2 / WebView2 and native Win32 tray and drop panels. Requires Windows 10 19041+ x64 or Windows 11 with WebView2 Evergreen. Setup replaces the existing client, service and related components, not a side-by-side install. Legacy XAML styles are not executed. Visual parity, real-device transfers, upgrades and third-party plugins are still under evaluation. Stay on Stable for production use.

---

## v3.2.4 (Preview / 预览版)

- **Clash TUN 联动**（#518，感谢 @wunkei）：服务写入状态超时后会关闭连接，联动进程可自动重连。Windows 拒绝读取当前 Wi-Fi 时，日志会提示检查位置权限。 / **Clash TUN**: close stalled status pipes so the helper can reconnect after resume. Log a Location settings hint when Windows denies access to the current network.
- **AX201 SoF/HR2**（#517，感谢 @61767603）：针对 7A70 / 00708086 修正固件延迟参数，AirDrop 接收改用单帧，处理发现 iPhone 后单播停滞的问题。 / **AX201 SoF/HR2**: correct the firmware LTR delay and use single-frame AWDL receive on 7A70 / 00708086 to address stalled unicast after discovery.
- **MT7902 后台省电**（#515，感谢 @ReneXiong）：信标和固件完成通知不再反复延长忙轮询，空闲时让出 CPU。 / **MT7902**: beacons and firmware completions no longer extend busy polling in the background.
- **同名设备更好区分**（#516，感谢 @shaliuxin）：雷达、列表和磁贴在设备名下显示传输协议，传输时显示进度。 / **Device picker**: show the protocol beneath each idle device name in radar, list and tile views.
- **中继完整转发文本附件**（#513，感谢 @charleszhang309）：保留分享文本的链接操作、独立网址末尾的括号，并按 URL 键读取 .webloc。 / **Relay**: forward .txt attachments intact, keep link actions for text shares, preserve trailing parentheses in standalone URLs and read the URL key in .webloc shortcuts.

---

## v3.2.3 (Preview / 预览版)

- **AX210 同时上网时，上传和局域网串流快多了**（[#510](https://github.com/zheznanohana/nekodrop/pull/510)、[#88](https://github.com/zheznanohana/nekodrop/issues/88)，感谢 @luna-kaze）：以前发往路由器的数据只能一帧一帧地发，上传只有 11–13 Mbps，串流会卡。现在交给网卡固件聚合发送，实测约 39 Mbps。只影响独立的 AX210。 / **AX210 uploads and LAN streaming are much faster in Concurrent mode** (#510, #88, thanks @luna-kaze): frames to the router went out one at a time, capping uploads at 11–13 Mbps and stuttering streams. The card's firmware now aggregates them; about 39 Mbps was measured. Only the discrete AX210 is affected.
- **小米互传：同一小米账号的手机发来的文件会按「自动同意接收」直接保存**（[#511](https://github.com/zheznanohana/nekodrop/issues/511)，感谢 @AsheIcey5 的日志）：新的小米互传引擎漏掉了「已通过账号认证」的标记，所以设成「全部」后大多仍要手动点接收。 / **Xiaomi Share: files from a phone on your Xiaomi account follow auto-accept** (#511, thanks @AsheIcey5 for the logs): the new Xiaomi engine dropped the "account verified" mark, so most transfers still asked even with auto-accept set to everyone.
- **HEIC 转 JPG 不会再覆盖已有的文件**（[#512](https://github.com/zheznanohana/nekodrop/pull/512)，感谢 @charleszhang309）：两张同名照片同时转换时，后一张可能覆盖前一张。 / **HEIC to JPG conversion no longer overwrites existing files** (#512, thanks @charleszhang309): two photos with the same name converted at once could overwrite each other.
- **链接预览图超过 2 MB 时不再整张下载**（[#514](https://github.com/zheznanohana/nekodrop/pull/514)，感谢 @charleszhang309）。 / **Link preview images over 2 MB are no longer downloaded in full** (#514, thanks @charleszhang309).
- **联发科 MT7920 可以同时上网和用 AirDrop 了，发送也更快**（[#505](https://github.com/zheznanohana/nekodrop/pull/505)，感谢 @projecthorizon993）：以前这张卡只能按需接管，传文件时会断网。现在可以选「同时上网和 AirDrop」，Wi-Fi 需要是 5 GHz。发给 iPhone 的速度从约 1 MB/s 提高到 7–15 MB/s。 / **MediaTek MT7920 can use Wi-Fi and AirDrop together, and sends faster** (#505, thanks @projecthorizon993): this card used to run on demand only, so the internet dropped while sharing. You can now choose "Wi-Fi and AirDrop together"; the Wi-Fi must be 5 GHz. Sending to an iPhone went from about 1 MB/s to 7–15 MB/s.

## v3.2.2 (Preview / 预览版)

- **MT7922 / RZ616 同时上网：刚连上就是全速**（[#496](https://github.com/zheznanohana/nekodrop/issues/496)、[#503](https://github.com/zheznanohana/nekodrop/issues/503)，感谢 @Haohao787、@Altair16823）：以前启动后第一次连 Wi-Fi 听不到路由器的广播，等 3 秒后只能按老标准连接，最高 54 Mbps，要手动扫描再重连才恢复。现在等待时就能听到，直接按 Wi-Fi 5 连接。 / **MT7922 / RZ616 in Concurrent mode: full speed from the first connection** (#496, #503, thanks @Haohao787 and @Altair16823). The first join after a start could not hear the router's beacon, waited 3 seconds and fell back to an old standard, 54 Mbps at most, until you scanned and reconnected. It now hears the beacon and joins with Wi-Fi 5.
- **MT7921 / MT7922：扫描 Wi-Fi 不再打断正在进行的连接**（[#503](https://github.com/zheznanohana/nekodrop/issues/503)）：两件事撞在一起时，网卡被扫描带到别的信道，连接会接连失败。现在先连好再扫描。 / **MT7921 / MT7922: a Wi-Fi scan no longer breaks a join in progress** (#503). When the two met, the scan took the card to other channels and the join failed again and again. The scan now waits for the join.
- **能找到隐藏网络了**（[#503](https://github.com/zheznanohana/nekodrop/issues/503)）：隐藏网络回应了名字，又会被它自己不带名字的广播覆盖掉，所以「添加隐藏网络」总说找不到。Intel 和联发科网卡都已修复。 / **Hidden networks are found** (#503). The network answered with its name, but its next nameless beacon wiped that out, so adding a hidden network always failed. Fixed for Intel and MediaTek cards.
- **RTL8852CE / RTL8852BE / RTL8822CE 支持 Windows 10 的内存分配方式**（[#497](https://github.com/zheznanohana/nekodrop/issues/497)，感谢 @Wangxiaolong-ME 的分析）：Windows 10 22H2 缺少一个系统函数，网卡启动时报「radio exited」，还误说是内存碎片。现在没有这个函数时改用另一种办法。 / **RTL8852CE / RTL8852BE / RTL8822CE: memory allocation that works on Windows 10** (#497, thanks @Wangxiaolong-ME for the analysis). Windows 10 22H2 lacks one system function, so the radio exited and wrongly blamed fragmented memory. Without that function nekodrop now uses another way.
- **AirDrop 虚拟网卡没有 IPv6 时自动处理**（[#504](https://github.com/zheznanohana/nekodrop/issues/504)，感谢 @yangyongkuan 的日志）：AirDrop 只走 IPv6，缺了它就会「听得到 iPhone，却一直列不出设备」。如果只是 `awdl0` 上的 IPv6 被取消勾选，nekodrop 会重新打开；如果整个 Windows 关掉了 IPv6，日志和诊断报告会写明原因和改法。 / **Missing IPv6 on the AirDrop adapter is handled** (#504, thanks @yangyongkuan for the logs). AirDrop runs over IPv6 only; without it the PC hears the iPhone but never lists it. If IPv6 was only unticked on `awdl0`, nekodrop turns it back on. If it is off in all of Windows, the log and the diagnostic report say so and how to change it.
- **接收的文件可以按类型自动分到子文件夹**（[#498](https://github.com/zheznanohana/nekodrop/pull/498)、[#492](https://github.com/zheznanohana/nekodrop/issues/492)，感谢 @Shigz007）：在设置里打开「按文件类型自动归类接收的文件」即可，默认关闭；文件夹名称的语言可以单独选。 / **Received files can be sorted into folders by type** (#498, #492, thanks @Shigz007). Turn it on in Settings; it is off by default, and the language of the folder names can be chosen separately.
- **安装程序认得老款 Intel 网卡了**（[#495](https://github.com/zheznanohana/nekodrop/issues/495)，感谢 @dcc2026）：7260 / 3160 / 7265 / 3165 / 3168 / 8260 / 8265 / 9260 和 8–9 代平台的 9560，以前只显示一串编号，还说「有固件就能加上」。现在会写出型号，并说明这几代需要另写驱动，目前没有适配计划。 / **Setup now recognizes older Intel cards** (#495, thanks @dcc2026). The 7260, 3160, 7265, 3165, 3168, 8260, 8265, 9260 and the 9560 in 8th/9th gen PCs were shown only as a device number, with a note that they could be added if firmware exists. Setup now names the card and says that these generations need a separate driver, which is not planned.

## v3.2.0 (Stable / 稳定版)

> 新的稳定版，替代 `v3.1.11`。直接覆盖安装即可升级，原来的设置和模块都会保留。 / New **Stable**, superseding `v3.1.11`. Install over your current version; your settings and modules are kept.

- **插件前端交互条与菜单扩展（`api: 3` 新权限 `ui-bar` / `ui-menu`）**：第三方插件现在无需修改主程序即可在主面板顶部显示跟随主题的紧凑状态与快捷操作条（`set_bar`），并在托盘菜单（最多 3 项）与自身设备右键菜单（最多 4 项）中添加快捷入口（`set_menu`），点击后通过 `ui_action` 回调插件执行登录、刷新、查看状态等交互。两项权限均可在安装前查看，并在「设置 → 插件」中随时关闭；插件停止后自动清理界面。 / **Plugin interactive bar and menu extensions (`api: 3` permissions `ui-bar` / `ui-menu`)**: third-party plugins can now show a compact themed status and quick-action bar in the main panel (`set_bar`) and add items to the tray menu (up to 3) and their own device right-click menus (up to 4) via `set_menu`, receiving `ui_action` callbacks for sign-in, refresh, status checks and more. Both permissions are shown before install, can be turned off in Settings → Plugins at any time, and are cleared automatically when a plugin stops.
- **插件商店与文档全面同步**：官方商店 [nekodrop-store](https://github.com/zheznanohana/nekodrop-store) 校验器与中英文 Wiki 已同步至 `v3.2.0` 规范（原生 `.exe` 入口、清单 `api: 2/3` 及 `ui-bar` / `ui-menu` 权限）。 / **Store and docs brought up to date**: the official [nekodrop-store](https://github.com/zheznanohana/nekodrop-store) validator and Chinese/English Wiki now match the `v3.2.0` rules (native `.exe` entries, manifest `api: 2/3`, and `ui-bar` / `ui-menu` permissions).

## v3.1.11 (Stable / 稳定版)

> 新的稳定版，替代 `v3.1.4`，包含 `v3.1.5`–`v3.1.10` 的全部改动。直接覆盖安装即可升级，原来的设置和模块都会保留。用小米互传的请务必更新。 / New **Stable**, superseding `v3.1.4`, with everything from `v3.1.5`–`v3.1.10`. Install over your current version; your settings and modules are kept. If you use Xiaomi Share, please update.

- **修好小米互传，手机和电脑又能互相传文件了**（[#487](https://github.com/zheznanohana/nekodrop/issues/487)，感谢 @YJMAII 一轮轮的测试和日志）：3.0.5 换成 Rust 引擎后出现的几个问题都已修复。 / **Xiaomi Share works in both directions again** (#487, thanks @YJMAII for round after round of tests and logs). Several problems that came with the Rust engine in 3.0.5 are fixed.
  - **电脑发到手机**：不再因为「clear SDK control」中断。 / **PC to phone**: no longer stops with "clear SDK control".
  - **手机发到电脑**：不再「连接失败」，也不再报「file size changed」；视频和较大的文件也能收了。 / **Phone to PC**: no more "connection failed" or "file size changed", and videos and larger files arrive too.
- **「互传联盟」改为独立的「OPPO 互传」模块**（[#481](https://github.com/zheznanohana/nekodrop/issues/481)，感谢 @loikuan 的建议）：支持 OPPO / 一加 / 真我手机，功能和以前一样，只是名字写清楚了。原来的开关、默认设备、中继规则和已安装的模块都会保留。 / **"Android Share / Mutual Transmission Alliance" is now its own OPPO Share module** (#481, thanks @loikuan for the suggestion). It works with OPPO / OnePlus / realme phones as before, under a clearer name. Your switch, default devices, relay rules and installed module are kept.
- **OPPO 互传：发送失败时自动重试，并说明原因**（[#491](https://github.com/zheznanohana/nekodrop/issues/491)，感谢 @RegineChoi 的分析）：手机没有回应或还没准备好接收时，以前只显示「0x8000000B」。现在会先重试几次，仍然不行就写明是蓝牙连不上手机，还是手机没有打开互传接收。 / **OPPO Share retries a failed send and explains what went wrong** (#491, thanks @RegineChoi for the analysis). When the phone did not answer or was not ready to receive, nekodrop only showed "0x8000000B". It now tries a few times, then says whether Bluetooth could not reach the phone or the phone's Share was not ready to receive.
- **新增联发科 MT7920（`14C3:7920`）支持**（实验性，[#490](https://github.com/zheznanohana/nekodrop/pull/490)、[#463](https://github.com/zheznanohana/nekodrop/issues/463)，感谢 @Valtarean）：只支持按需模式，收发 AirDrop 时会暂时接管网卡，用完交还给 Windows。 / **MediaTek MT7920 (`14C3:7920`) support** (experimental, #490, #463, thanks @Valtarean). On-demand mode only: nekodrop takes the card while you use AirDrop and gives it back to Windows afterwards.
- **BE211：连续发送时第二次不再变慢**（[#488](https://github.com/zheznanohana/nekodrop/pull/488)，感谢 @Kaleidoscope-C）。 / **BE211: a second send right after the first stays fast** (#488, thanks @Kaleidoscope-C).
- **拖拽发送时不再重复弹出系统通知**（[#481](https://github.com/zheznanohana/nekodrop/issues/481)，感谢 @loikuan）。 / **No duplicate notification when you send by drag and drop** (#481, thanks @loikuan).
- **其他**：日志会写清是哪个协议出错（[#489](https://github.com/zheznanohana/nekodrop/issues/489)），第三方模块的日志重新写进 engine.log；更新或卸载时会清理旧版留在开始菜单里的两个 Clash 快捷方式（[#481](https://github.com/zheznanohana/nekodrop/issues/481)）。 / **Also**: logs say which protocol failed (#489), third-party module logs are back in engine.log, and updating or uninstalling removes two leftover Clash shortcuts from the Start menu (#481).

## v3.1.10 (Preview / 预览版)

- **小米互传：视频和较大的文件也能从手机发到电脑了**（[#487](https://github.com/zheznanohana/nekodrop/issues/487)，感谢 @YJMAII 的日志）：文件越大，手机每次发来的数据块也越大。换成 Rust 引擎后，nekodrop 最多只接受 2 MB 的数据块，所以图片正常，视频一开始传就中断。现在恢复为以前的 16 MB。 / **Xiaomi Share: videos and larger files now arrive from the phone too** (#487, thanks @YJMAII for the logs). The larger the file, the larger the pieces the phone sends. Since the move to the Rust engine nekodrop took pieces of up to 2 MB only, so pictures worked and videos stopped right at the start. The limit is back to 16 MB.

## v3.1.9 (Preview / 预览版)

- **新增联发科 MT7920（`14C3:7920`）支持**（实验性，[#490](https://github.com/zheznanohana/nekodrop/pull/490)、[#463](https://github.com/zheznanohana/nekodrop/issues/463)，感谢 @Valtarean）：只支持按需模式，收发 AirDrop 时会暂时接管网卡，用完交还给 Windows。作者已用 iPhone 16 Pro 完成双向传输。 / **MediaTek MT7920 (`14C3:7920`) support** (experimental, #490, #463, thanks @Valtarean). On-demand mode only: nekodrop takes the card while you use AirDrop and gives it back to Windows afterwards. The author has sent files both ways with an iPhone 16 Pro.

## v3.1.8 (Preview / 预览版)

- **「互传联盟」改为独立的「OPPO 互传」模块**（[#481](https://github.com/zheznanohana/nekodrop/issues/481)，感谢 @loikuan 的建议）：这个模块用的其实是 OPPO 互传的协议，支持 OPPO / 一加 / 真我手机，以前的名字容易让人以为所有安卓品牌都能用。现在它和小米互传一样单独列出，使用说明和蓝牙诊断也移到了它自己的开关下面。更新后，原来的开关、默认设备、中继规则和已安装的模块都会保留。其他品牌使用的互传联盟（v1）目前仍不支持。 / **"Android Share / Mutual Transmission Alliance" is now its own OPPO Share module** (#481, thanks @loikuan for the suggestion). It speaks OPPO Share's protocol and works with OPPO / OnePlus / realme phones; the old name suggested that every Android brand would work. It is now listed on its own, like Xiaomi Share, with its instructions and Bluetooth diagnostics under its own switch. Your switch, default devices, relay rules and installed module are kept. The Mutual Transmission Alliance (v1) that other brands use is still not supported.
- **小米互传：接收时不再报「file size changed」**（[#487](https://github.com/zheznanohana/nekodrop/issues/487)，感谢 @YJMAII 的日志）：有些手机开始传文件时不会写明长度，换成 Rust 引擎后，nekodrop 把这当成文件大小变了，刚接受就中断。现在和以前一样，以手机最初报的大小为准。 / **Xiaomi Share no longer stops with "file size changed" when receiving** (#487, thanks @YJMAII for the logs). Some phones do not state a length when they start sending a file, and since the move to the Rust engine nekodrop took that for a changed size and stopped right after you accepted. It goes by the size the phone first announced again, as before.

## v3.1.7 (Preview / 预览版)

- **小米互传：手机发到电脑时不再「连接失败」**（[#487](https://github.com/zheznanohana/nekodrop/issues/487)，感谢 @YJMAII 的日志）：手机发文件时要连进电脑的一个临时端口，v3.0.5 换了接收程序后，安装器没有给它放行 Windows 防火墙。现在安装时会放行（仅限本地网络）；一次接收结束或失败后，也会马上准备好接收下一次，不用再等 15 秒。 / **Xiaomi Share: sending from the phone to the PC no longer ends in "connection failed"** (#487, thanks @YJMAII for the logs). The phone connects to a temporary port on the PC. v3.0.5 moved receiving to a new program, and the installer did not allow it through Windows Firewall. It does now (local network only). nekodrop is also ready for the next transfer right after one ends or fails, instead of 15 seconds later.
- **日志写清是哪个协议出错**（[#489](https://github.com/zheznanohana/nekodrop/issues/489)）：端口被占用之类的错误现在会带上协议名，诊断报告不再一律算作 AirDrop 的错误。 / **Logs say which protocol failed** (#489). Errors such as a port already in use now carry the protocol's name, and the diagnostic report no longer calls them all AirDrop errors.

## v3.1.6 (Preview / 预览版)

- **拖拽发送时不再重复弹出系统通知**（[#481](https://github.com/zheznanohana/nekodrop/issues/481)，感谢 @loikuan 的截图）：拖拽小窗还开着、已经显示发送结果时，不再另外弹一条「已发送」或「发送失败」。收起小窗后，通知照常弹出。 / **No duplicate notification when you send by drag and drop** (#481, thanks @loikuan for the screenshot). While the drag window is open and shows the result, nekodrop no longer adds a "sent" or "failed" notification. They still appear once the window is closed.
- **第三方模块的日志重新写进 engine.log**（[#481](https://github.com/zheznanohana/nekodrop/issues/481)）：v3 把模块放进独立进程后，模块自己的日志和蓝牙报错都丢了。现在恢复，并多记录蓝牙广播什么时候真正开始、什么时候为 AirDrop 传输暂停和恢复。 / **Third-party module logs are back in engine.log** (#481). Since v3 runs modules in a separate process, their own log lines and Bluetooth errors were lost. They are written again, along with when a Bluetooth advertisement really starts, pauses for an AirDrop transfer and resumes.

## v3.1.5 (Preview / 预览版)

- **小米互传：发送时不再因为「clear SDK control」中断**（[#487](https://github.com/zheznanohana/nekodrop/issues/487)，感谢 @YJMAII 的报告）：有些手机会先发一小段未加密的数据，换成 Rust 引擎后，nekodrop 一收到它就让整次传输失败。现在和以前一样跳过，继续连接。 / **Xiaomi Share no longer stops with "clear SDK control" when sending** (#487, thanks @YJMAII for the report). Some phones first send a short unencrypted frame, and since the move to the Rust engine nekodrop failed the whole transfer on it. It is skipped again, as before.
- **BE211：连续发送时第二次不再变慢**（[#488](https://github.com/zheznanohana/nekodrop/pull/488)，感谢 @Kaleidoscope-C）：隔几秒再发一次时，会继续使用已经协商好的快速传输。 / **BE211: a second send right after the first stays fast** (#488, thanks @Kaleidoscope-C). It reuses the fast transfer mode that was already agreed instead of asking for it again.
- **清理旧版留下的两个 Clash 快捷方式**（[#481](https://github.com/zheznanohana/nekodrop/issues/481)，感谢 @loikuan）：2.5 和 2.6 版放在开始菜单里的「enable / disable Clash TUN switching」，更新或卸载时会一并删除。 / **Two leftover Clash shortcuts are cleaned up** (#481, thanks @loikuan). Updating or uninstalling now removes the "enable / disable Clash TUN switching" entries that 2.5 and 2.6 put in the Start menu.

## v3.1.4 (Stable / 稳定版)

- **AX201（`8086:7A70`，子系统 `00748086`）默认恢复 80 MHz，遇卡顿再自动切 20 MHz**（[#478](https://github.com/zheznanohana/nekodrop/issues/478)，感谢 @yamabuki-saaya 的对照日志）：这款网卡在不同机型上表现不一致，之前统一锁定 20 MHz 后，原本 80 MHz 正常的机器反而收不到 iPhone 的宽频数据帧、握手超时。现在 `7A70:00748086` 默认使用 80 MHz，仅在实际检测到 5 GHz 发送停滞时自动切换并记住 20 MHz；`7AF0:00748086` 保持 20 MHz 不变。 / **Intel AX201 (`8086:7A70`, subsystem `00748086`) starts at 80 MHz again and drops to 20 MHz only if TX stalls** (#478, thanks @yamabuki-saaya for the side-by-side logs). Machines with this ID do not all behave the same: forcing 20 MHz broke ones that worked at 80 MHz by preventing reception of wide-channel iPhone frames during TLS handshake. `7A70:00748086` now starts at 80 MHz and switches to 20 MHz automatically (and remembers it) only if a 5 GHz TX stall occurs; `7AF0:00748086` stays at 20 MHz.
- **未开启小米妙享时不再在启动时报错或刷屏日志**（[#484](https://github.com/zheznanohana/nekodrop/issues/484)，感谢 @Altair16823 的日志）：此前只开启 AirDrop 时，客户端仍会尝试启动未启用的 `xiaomi-lyra` 并留下 `xiaomi-lyra startup failed` 与 `Rust protocol.look: protocol is not active`。现在未开启的协议不会尝试启动，也不会再刷屏。 / **Disabled Xiaomi Lyra no longer fails at startup or spams engine logs** (#484, thanks @Altair16823 for the logs). On AirDrop-only setups, the client still tried to start the disabled `xiaomi-lyra` protocol, logging `xiaomi-lyra startup failed` and repeated `Rust protocol.look: protocol is not active` entries. Disabled protocols are now skipped cleanly.
- **并发模式读取当前 Wi-Fi 密钥更可靠，无法读取时正确回落到按需模式**（[#484](https://github.com/zheznanohana/nekodrop/issues/484)）：放宽了 Rust 服务读取 Windows 当前 Wi-Fi 配置文件时的解析限制；即便密钥无法明文读取，也不再误判为未连接 Wi-Fi 而空占网卡断网，同时补充了 Wi-Fi 继承与回落的诊断日志。 / **Concurrent Wi-Fi inheritance reads the current Windows profile more reliably and falls back cleanly instead of stranding the card offline** (#484). Relaxed profile XML key extraction in the Rust service, kept unreadable-key networks visible to the on-demand fallback path instead of treating Wi-Fi as disconnected, and added `Wi-Fi:` diagnostic log lines.
- **主界面、发送窗口或访达窗口已在前台时，不再重复弹出 Windows 系统通知**（[#481](https://github.com/zheznanohana/nekodrop/issues/481)，感谢 @loikuan 的建议）。 / **Suppress redundant Windows transfer toast notifications while the main radar, send, or Finder window is active in the foreground** (#481, thanks @loikuan).

## v3.1.3 (Stable / 稳定版)

> 替代 v3.1.2，保留其互传联盟修复，可直接覆盖安装。/ Replaces v3.1.2 and includes its Android Share (MTA) fixes. Install over your current version to upgrade.

- **iPhone 没有回应时，不再反复打断连接**（[#478](https://github.com/zheznanohana/nekodrop/issues/478)，感谢 @yamabuki-saaya 的日志）：v3.1.1 已经让 nekodrop 在更换无线地址无效时逐次拉长间隔，但 iPhone 只要回一两帧就会重新计时，实际上仍然每 15 秒换一次。现在要真正连通才会重新计时。 / **An iPhone that does not answer no longer has its connection attempts broken again and again** (#478, thanks @yamabuki-saaya for the logs). v3.1.1 made nekodrop wait longer each time a new wireless address did not help, but a frame or two from the iPhone reset that wait, so the address still changed every 15 seconds. Now only a real exchange resets it.

---

## v3.1.2 (Withdrawn / 已撤回，请使用 v3.1.3)

> 新的稳定版，替代 `v3.0.8`，包含 `v3.0.9`–`v3.1.1` 的全部改动。直接覆盖安装即可升级，设置、接收目录和 AirDrop 身份都会保留。用互传联盟和 OPPO、一加、真我手机传文件的，请务必更新。 / New **Stable**, superseding `v3.0.8`, with everything from `v3.0.9`–`v3.1.1`. It installs over your current version and keeps settings, the receive folder and the AirDrop identity. If you share files with OPPO, OnePlus or realme phones, please update.

**v3.1.1 之后新增 / New since v3.1.1**
- **修好互传联盟：和 OPPO、一加、真我手机又能互相传文件了**（3.0.6 换成 Rust 引擎后出现的问题） / **Android Share (MTA) works with OPPO, OnePlus and realme phones again, in both directions** (broken since the Rust engine in 3.0.6)
  - **电脑发到手机**：手机停在「正在连接」，电脑停在「等待接受」。手机要先收到一小段测速数据才会继续，新引擎漏发了；现在会发，手机没有回报测速结果也照样继续。 / **PC to phone**: the phone stayed on "connecting" and the PC on "Waiting…". The phone first expects a short speed test, which the new engine never sent. It is sent again, and a phone that does not report a result no longer holds things up.
  - **手机发到电脑**：点了接受以后马上失败。手机边打包边发送，没有事先写明总大小，新引擎因此拒收；现在可以正常接收。 / **Phone to PC**: the transfer failed right after you accepted it. The phone packs the files while it sends them and does not state the total size first, which the new engine refused. It is accepted now.
  - 发送更稳：蓝牙通知丢了一次会继续重发；取消后马上重发，会先等手机空出来，不再立刻提示忙。 / More reliable sending: a lost Bluetooth write is repeated, and sending again right after a cancel waits for the phone instead of failing as busy.

**自 v3.0.8 以来：主要改动 / Since v3.0.8: main changes**
- **AirDrop 可以收发 8 GB 及以上的文件**（[#476](https://github.com/zheznanohana/nekodrop/issues/476)，感谢 @caixiaohu1641687398）：两台电脑之间传，双方都要更新到 v3.0.9 或更高版本。 / **AirDrop sends and receives files of 8 GB and more** (#476, thanks @caixiaohu1641687398). Between two PCs, both need v3.0.9 or later.
- **新支持 Intel BE211（`8086:E440`，Panther Lake 笔记本，Wi-Fi 7，实验性）**（[#477](https://github.com/zheznanohana/nekodrop/pull/477)，感谢 @Kaleidoscope-C）。 / **New: Intel BE211 (`8086:E440`, Panther Lake laptops, Wi-Fi 7, experimental)** (#477, thanks @Kaleidoscope-C).
- **再次打开窗口时 AirDrop 引擎不再崩溃，找设备更快**：刚唤醒的 iPhone 断开第一次连接后，0.15 秒就会重试。 / **The AirDrop engine no longer crashes when the window is opened again, and devices are found sooner**: an iPhone that was just woken and drops the first connection is tried again after 0.15 s.
- **向 iPhone 发送时更少中途断开；AX201（SoF/HR2）固定到 44 信道时不再卡住发送**（[#478](https://github.com/zheznanohana/nekodrop/issues/478)，感谢 @yamabuki-saaya 和 @5k7p6zh9sc-commits）。 / **Sending to an iPhone is interrupted less often, and AX201 (SoF/HR2) no longer stalls when pinned to channel 44** (#478, thanks @yamabuki-saaya and @5k7p6zh9sc-commits).
- **MT7921 / MT7922：电脑睡眠唤醒后，无线网卡不再停在 Code 10**（[#474](https://github.com/zheznanohana/nekodrop/issues/474)，感谢 @99BA339）。 / **MT7921 / MT7922: the Wi-Fi card no longer ends up with Code 10 after the PC wakes from sleep** (#474, thanks @99BA339).
- **登录 Apple ID 时能收到短信验证码**（[#421](https://github.com/zheznanohana/nekodrop/issues/421)，感谢 @PotatoesCandy）。 / **Apple ID sign-in can get its code by text message again** (#421, thanks @PotatoesCandy).
- **电脑改名后，其他设备看到的名称会跟着变**（[#479](https://github.com/zheznanohana/nekodrop/issues/479)，感谢 @shaliuxin）：手动填过的名称不变。 / **The name other devices see follows the PC name** (#479, thanks @shaliuxin). A name you typed yourself stays.

## v3.1.1 (Preview / 预览版)

- **MT7921 / MT7922：电脑睡眠唤醒后，无线网卡不再停在 Code 10**（[#474](https://github.com/zheznanohana/nekodrop/issues/474)，感谢 @99BA339）：睡眠时网卡断过电，nekodrop 唤醒后没法正常关闭它，就直接还给了 Windows，于是设备管理器报 Code 10，Wi-Fi 和蓝牙都不能用。现在会先重启一次网卡设备，再交还给 Windows。 / **MT7921 / MT7922: the Wi-Fi card no longer ends up with Code 10 after the PC wakes from sleep** (#474, thanks @99BA339). The card lost power during sleep, nekodrop could not shut it down properly on wake, and Windows got it back in that state: Code 10 in Device Manager, no Wi-Fi or Bluetooth. nekodrop now restarts the device when it hands the card back.
- **向 iPhone 发送时更少中途断开**（[#478](https://github.com/zheznanohana/nekodrop/issues/478)，感谢 @yamabuki-saaya）：iPhone 传输途中会离开几秒再回来，nekodrop 等 6 秒没有回应就更换自己的无线地址，正在传的文件也就断了。现在会等 15 秒；如果换了地址对方仍不回应，之后更换的间隔会越来越长，不再反复打断连接。 / **Sending to an iPhone is interrupted less often** (#478, thanks @yamabuki-saaya). An iPhone can leave for a few seconds during a transfer. After 6 seconds without an answer, nekodrop changed its own wireless address, which ended the transfer. It now waits 15 seconds, and when a new address brings no answer either, it changes it less and less often instead of breaking connection attempts again and again.
- **登录 Apple ID 时能收到短信验证码**（[#421](https://github.com/zheznanohana/nekodrop/issues/421)，感谢 @PotatoesCandy）：用短信验证的账号会提示「HTTP 405」，收不到短信。现在改用 Apple 当前的地址请求短信；还是发不出来时，可以改用苹果设备上显示的验证码继续登录。 / **Apple ID sign-in can get its code by text message again** (#421, thanks @PotatoesCandy). Accounts that verify by text message failed with "HTTP 405". nekodrop now asks at the address Apple uses today, and if no message can be sent, sign-in continues with a code from one of your Apple devices.
- **电脑改名后，其他设备看到的名称会跟着变**（[#479](https://github.com/zheznanohana/nekodrop/issues/479)，感谢 @shaliuxin）：以前「本机显示名称」在第一次运行时就固定了，之后给电脑改名，或者把设置复制到另一台电脑，显示的还是旧名称。现在没有手动改过的名称会跟随 Windows；清空名称框再保存，也会恢复成电脑名。 / **The name other devices see follows the PC name** (#479, thanks @shaliuxin). "Device name" was fixed at the first run, so renaming the PC or copying the settings to another PC kept the old name. A name you have not typed yourself now follows Windows, and saving an empty name box goes back to the PC name.

## v3.1.0 (Preview / 预览版)

- **修好再次打开窗口时 AirDrop 引擎崩溃的问题，找设备更快**：换成新引擎后，搜索停止一段时间再打开窗口，引擎会崩溃并自动重启，每次要多等 3～4 秒，那几秒也收不到文件。现在不再崩溃，打开窗口马上开始搜索。 / **Fixed an AirDrop engine crash when the window is opened again; devices are found sooner.** With the new engine, opening the window some time after a search had ended crashed it. It restarted by itself, but that added 3–4 seconds each time, and nothing could be received meanwhile. It no longer crashes, and the search starts at once.
- **刚唤醒的 iPhone 出现得更快**：iPhone 被唤醒后常会断开第一次连接。现在会在 0.15 秒后重试，以前大多要等 2.5 秒以上。 / **An iPhone that was just woken shows up sooner.** It often drops the first connection. nekodrop now retries after 0.15 s; before, it usually waited 2.5 s or more.
- **AX201（SoF/HR2，`8086:7AF0` / `8086:7A70`，子系统 `00748086`）固定到 44 信道时不再卡住发送**（[#478](https://github.com/zheznanohana/nekodrop/issues/478)，感谢 @5k7p6zh9sc-commits）：这款网卡在 5 GHz 用 80 MHz 会停止发送，之前只在 149 信道自动改用 20 MHz，现在 44 信道也一样。 / **AX201 (SoF/HR2, `8086:7AF0` / `8086:7A70`, subsystem `00748086`) no longer stops sending when pinned to channel 44** (#478, thanks @5k7p6zh9sc-commits). This card stalls at 80 MHz on 5 GHz. It already switched to 20 MHz on channel 149, and now does so on 44 too.

## v3.0.9 (Preview / 预览版)

- **AirDrop 可以收发 8 GB 及以上的文件**（[#476](https://github.com/zheznanohana/nekodrop/issues/476)，感谢 @caixiaohu1641687398）：以前发送时会提示文件太大，iPhone 或 Mac 发来的也收不下。现在和苹果设备一样，有文件达到 8 GB 就换用另一种打包格式，没有单个文件的大小上限，对方有足够的空间就行。两台电脑之间传，双方都要更新到这个版本；小文件的传输方式不变。 / **AirDrop sends and receives files of 8 GB and more** (#476, thanks @caixiaohu1641687398). Sending one used to be refused as too large, and one from an iPhone or Mac could not be received. nekodrop now does what Apple devices do and switches to another archive format once a file reaches 8 GB, so there is no size limit for a single file as long as the receiver has the space. Between two PCs, both need this version. Smaller files are sent as before.
- **新支持 Intel BE211（`8086:E440`，Panther Lake 笔记本，Wi-Fi 7，实验性）**（[#477](https://github.com/zheznanohana/nekodrop/pull/477)，感谢 @Kaleidoscope-C）：可以同时连 Wi-Fi，也可以按需使用。与 iPhone 16 Pro 实测，发送峰值 24.6 MB/s、持续 18 MB/s 以上，接收 23.8 MB/s。Lunar Lake 笔记本上的 BE211（`8086:A840`）仍不支持。 / **New: Intel BE211 (`8086:E440`, Panther Lake laptops, Wi-Fi 7, experimental)** (#477, thanks @Kaleidoscope-C), Concurrent or On demand. Measured with an iPhone 16 Pro: sending peaks at 24.6 MB/s and holds 18 MB/s or more, receiving reaches 23.8 MB/s. The BE211 in Lunar Lake laptops (`8086:A840`) is still not supported.

## v3.0.8 (Stable / 稳定版)

> 新的稳定版，替代 `v3.0.3`，包含 `v3.0.4`–`v3.0.7` 的全部改动。直接覆盖安装即可升级，设置、接收目录和 AirDrop 身份都会保留。装过 `v3.0.5-alpha` 或 `v3.0.6` 的请务必更新。 / New **Stable**, superseding `v3.0.3`, with everything from `v3.0.4`–`v3.0.7`. It installs over your current version and keeps settings, the receive folder and the AirDrop identity. If you installed `v3.0.5-alpha` or `v3.0.6`, please update.

**v3.0.7 之后新增 / New since v3.0.7**
- **切回一直开着的发送窗口时，会重新唤醒 iPhone**：iPhone 只对新出现的蓝牙信号有反应，窗口开久了，锁过屏的手机可能一直不出现。现在切回窗口时，如果没有列出 Apple 设备，就重新发一次。 / **Returning to a send window that stayed open wakes the iPhone again**: an iPhone answers only a Bluetooth signal that has just appeared, so one that had been locked could stay missing from a window left open. Coming back to the window now sends a new signal when no Apple device is listed.
- **iPhone 没收到第一个信号时，会自动补发**：手机收到信号后通常 3～5 秒就出现，错过了却可能要等一分钟以上。现在 8 秒还没找到 Apple 设备就再发一次，每次打开窗口最多补两次，不会在后台反复发送。 / **The signal is sent again when an iPhone misses it**: an iPhone that hears it usually appears within 3 to 5 seconds, but one that missed it could take over a minute. Now it is sent again if no Apple device is found within 8 seconds, at most twice each time a window opens, never repeatedly in the background.

**自 v3.0.3 以来：升级前请注意 / Since v3.0.3: before you update**
- **不再支持用 Python 脚本启动的插件**：nekodrop 不再自带 Python，插件里的启动程序必须是 `.exe`。已装的 Python 插件升级后不会加载，设置的商店页会显示提示，请向作者获取新版。开发者可参考[模块制作指南](https://github.com/zheznanohana/nekodrop/blob/main/docs/MODULE-GUIDE.md)。 / **Plugins that start from a Python script are no longer supported**: nekodrop no longer ships Python, so the program inside a plugin must be an `.exe`. Python plugins you already have will not load after the update, and the Store page in Settings says so; ask the author for a new version. Developers can follow the [module guide](https://github.com/zheznanohana/nekodrop/blob/main/docs/MODULE-GUIDE.md).

**自 v3.0.3 以来：主要改动 / Since v3.0.3: main changes**
- **传输协议和网卡服务全部改用 Rust**（[#460](https://github.com/zheznanohana/nekodrop/pull/460)，感谢 @Futaoj）：安装包不再携带 Python 运行时和旧版 .NET 服务。 / **Transfer protocols and the Wi-Fi service now run on Rust** (#460, thanks @Futaoj). The installer no longer carries the Python runtime or the old .NET service.
- **新支持 Realtek RTL8822CE（`10EC:C822`，实验性）**（[#462](https://github.com/zheznanohana/nekodrop/pull/462)、[#437](https://github.com/zheznanohana/nekodrop/issues/437)，感谢 @mitang-tal）：按需接管，可以和 iPhone 双向 AirDrop，传完把网卡交还给 Windows。 / **New card: Realtek RTL8822CE (`10EC:C822`, experimental)** (#462, #437, thanks @mitang-tal): on demand, AirDrop both ways with an iPhone, then the card goes back to Windows.
- **交还网卡后回到原来的 Wi-Fi**（[#473](https://github.com/zheznanohana/nekodrop/issues/473)，感谢 @yuchengzhu24）：之前可能让 Windows 去连另一个已保存、但不在附近的网络，校园网和企业网（802.1X）尤其容易遇到。 / **Windows goes back to the Wi-Fi it was on** when the card is returned (#473, thanks @yuchengzhu24). It could be sent to another saved network that was out of range, most often on campus and enterprise (802.1X) networks.
- **发送 8 GB 及以上的文件时直接说明原因**（[#476](https://github.com/zheznanohana/nekodrop/issues/476)，感谢 @caixiaohu1641687398），不用等对方点了接受才失败。 / **Files of 8 GB or more are refused up front, with the reason** (#476, thanks @caixiaohu1641687398), instead of failing after the receiver accepts.
- **关闭窗口 90 秒内重新打开时，会再唤醒一次 iPhone**。 / **Reopening the window within 90 seconds of closing it wakes the iPhone again.**
- 修复：要求 nekodrop 3.0 或更高版本的插件无法安装。 / Fixed: plugins that need nekodrop 3.0 or later could not be installed.
- 停止服务时不再被 Windows 误报为失败；日志会记下每次启动和停止网卡的原因，以及 AirDrop 有没有带上 Apple ID 身份。 / Stopping the service is no longer reported as a failure by Windows. The logs record why the card was started or stopped, and whether AirDrop runs with the Apple ID identity.

**只影响 v3.0.5-alpha 和 v3.0.6 的问题，均已修复 / Fixed, and only ever in v3.0.5-alpha and v3.0.6**
- **选了「仅限联系人」，仍然向所有人开放接收**；登录了 Apple ID 却经常搜不到 iPhone。 / **Receiving stayed open to everyone with Contacts Only chosen**, and iPhones were often missing even with an Apple ID signed in.
- 每隔约 40 秒断一次网（仅 v3.0.5-alpha）。 / The network dropped about every 40 seconds (v3.0.5-alpha only).

**贡献者 / Contributors**

- [@Futaoj](https://github.com/Futaoj)：Rust 重构 / the Rust rewrite（#460）。
- [@mitang-tal](https://github.com/mitang-tal)：#462、#475。

## v3.0.7 (Preview / 预览版)

- **修复登录了 Apple ID 却经常搜不到 iPhone**：v3.0.5-alpha 和 v3.0.6 到错误的文件夹里找 Apple ID 身份，AirDrop 实际上没有带身份运行。iPhone 的「所有人」10 分钟后会变回「仅限联系人」，之后就不再回应这台电脑，要在手机上重新开关 AirDrop 才会出现。 / **Fixed iPhones often missing even with an Apple ID signed in**: v3.0.5-alpha and v3.0.6 looked for the Apple ID identity in the wrong folder, so AirDrop ran without it. An iPhone goes from Everyone back to Contacts Only after 10 minutes, and from then on it ignored this PC until AirDrop was switched off and on again on the phone.
- **修复「仅限联系人」接收不起作用**：同一个原因，这两个版本选了「仅限联系人」后，仍然会向所有人开放接收。用了这个选项的请尽快更新。 / **Fixed receiving from Contacts Only**: for the same reason, these two versions stayed open to everyone with that option chosen. If you use it, please update soon.
- `engine.log` 会写明 AirDrop 启动时有没有带上 Apple ID 身份。 / `engine.log` says whether AirDrop started with the Apple ID identity.

## v3.0.6 (Preview / 预览版)

> Rust 重构版的第一个预览版，包含测试版 v3.0.5-alpha 的全部改动，并修复它的问题。装过 v3.0.5-alpha 的请务必更新。 / The first preview of the Rust rewrite, with everything in v3.0.5-alpha and fixes for it. If you installed v3.0.5-alpha, please update.

- **修复 v3.0.5-alpha 每隔约 40 秒断一次网**：服务把网卡的统计信息当成了 Wi-Fi 状态，以为没连上，于是反复扫描、重连、重启网卡；Wi-Fi 窗口也一直显示「正在连接」和一长串英文。 / **Fixed the network dropping about every 40 seconds in v3.0.5-alpha**: the service read the radio's statistics as the Wi-Fi state, thought Wi-Fi was down, and kept scanning, joining and restarting the card. The Wi-Fi window also stayed on "Connecting" with a long line of raw text.
- **交还网卡后回到原来的 Wi-Fi**（[#473](https://github.com/zheznanohana/nekodrop/issues/473)，感谢 @yuchengzhu24）：之前可能让 Windows 去连另一个已保存、但不在附近的网络，校园网和企业网（802.1X）尤其容易遇到。 / **Windows goes back to the Wi-Fi it was on** when the card is returned (#473, thanks @yuchengzhu24). It could be sent to another saved network that was out of range, most often on campus and enterprise (802.1X) networks.
- **发送 8 GB 及以上的文件时直接说明原因**（[#476](https://github.com/zheznanohana/nekodrop/issues/476)，感谢 @caixiaohu1641687398）：AirDrop 发送用的打包格式放不下这么大的单个文件，之前要等对方点了接受才失败。 / **Files of 8 GB or more are refused up front, with the reason** (#476, thanks @caixiaohu1641687398). The archive format used for AirDrop sends cannot hold one, and the send used to fail only after the receiver accepted.
- **诊断报告重新包含网卡服务的日志**：v3.0.5-alpha 没有写这份日志。现在还会记下每次启动和停止网卡的原因。 / **Diagnostic reports include the Wi-Fi service's log again**, which v3.0.5-alpha did not write. It now also records why the card was started or stopped.
- **重新打开窗口时会再唤醒一次 iPhone**：iPhone 锁过屏后，在关闭窗口 90 秒内重新打开，nekodrop 以前不会重新发蓝牙唤醒信号，手机可能一直不出现，现在会发。如果亮屏后仍搜不到，把窗口关掉再打开一次。 / **Reopening the window wakes the iPhone again**: if you reopened it within 90 seconds of closing it, no new Bluetooth wake signal was sent, so an iPhone that had been locked could stay missing. Now one is sent. If the phone is unlocked and still missing, close and reopen the window.
- `engine.log` 重新记录 AirDrop 找到和丢失设备的事件。 / `engine.log` records AirDrop devices appearing and leaving again.
- 停止服务时不再被 Windows 误报为失败。 / Stopping the service is no longer reported as a failure by Windows.
- RTL8822CE：去掉每 2 秒写一行的调试日志（[#475](https://github.com/zheznanohana/nekodrop/pull/475)，感谢 @mitang-tal）。 / RTL8822CE: removed a debug line written to the log every 2 seconds (#475, thanks @mitang-tal).

**贡献者 / Contributors**

- [@Futaoj](https://github.com/Futaoj)：Rust 重构 / the Rust rewrite（#460）。
- [@mitang-tal](https://github.com/mitang-tal)：#475。

## v3.0.5-alpha (Alpha / 测试版)

- Windows：桌面端通过 Rust 守护进程启动协议工作进程。安装包不再携带 Python 运行时、Python 桥接脚本或旧版 .NET 服务，不提供旧引擎回退。
- 华为分享、互传联盟、小米扫码及小米账号互传迁移至 Rust。小米账号登录和授权仍由 Windows 界面负责。感谢 @Futaoj 完成 Rust 重构的主体工作（[#460](https://github.com/zheznanohana/nekodrop/pull/460)）。
- **插件：不再支持用 Python 脚本启动的插件。** 安装包格式仍是 `.nekoplugin`，但里面的启动程序必须是 `.exe`（用什么语言编写都可以），因为 nekodrop 不再自带 Python。已装的 Python 插件升级后不会加载，设置的商店页会显示提示，请向作者获取新版。插件改由 Rust 核心统一管理，每个插件由独立的 `PluginHost` 进程启动，仍在沙盒中运行。开发者可参考改用 Rust 编写的 Folder Drop 示例和[模块制作指南](docs/MODULE-GUIDE.md)。
- 修复：要求 nekodrop 3.0 或更高版本的插件无法安装。
- Windows now uses daemon-managed Rust workers without a bundled Python runtime, legacy bridge, or service fallback. Thanks to @Futaoj for the bulk of the Rust rewrite ([#460](https://github.com/zheznanohana/nekodrop/pull/460)).
- **Plugins: plugins that start from a Python script are no longer supported.** Packages are still `.nekoplugin` files, but the program inside must be an `.exe` (written in any language), because nekodrop no longer ships Python. Python plugins you already have will not load after the update, and the Store page in Settings says so; ask the author for a new version. The Rust core now manages plugins, and each one is started by its own `PluginHost` process, still inside the sandbox. Developers can start from the Folder Drop sample, now written in Rust, and the [module guide](docs/MODULE-GUIDE.md).
- Fixed: plugins that need nekodrop 3.0 or later could not be installed.

## v3.0.4 (Preview / 预览版)

> 稳定版 v3.0.3 之后的第一个预览版，只在打开「包括预览版」时推送。 / The first preview after the v3.0.3 stable release, offered only when preview updates are on.

- **新支持 Realtek RTL8822CE（`10EC:C822`，实验性）**（[#462](https://github.com/zheznanohana/nekodrop/pull/462)、[#437](https://github.com/zheznanohana/nekodrop/issues/437)，感谢 @mitang-tal）：按需接管，可以和 iPhone 双向 AirDrop，传完把网卡交还给 Windows。这张卡还没有帧聚合，速度会低于 RTL8852 系列。 / **New card: Realtek RTL8822CE (`10EC:C822`, experimental)** (#462, #437, thanks @mitang-tal): on demand, AirDrop both ways with an iPhone, then the card goes back to Windows. It has no frame aggregation yet, so it is slower than the RTL8852 cards.

**贡献者 / Contributors**

- [@mitang-tal](https://github.com/mitang-tal)：#462。

## v3.0.3 (Stable / 稳定版)

> 新的稳定版，替代 `v2.9.0`，包含 `v2.9.1`–`v3.0.1` 的全部改动，主要内容列在下面，细节见 [CHANGELOG.md](https://github.com/zheznanohana/nekodrop/blob/main/CHANGELOG.md)。直接覆盖安装即可升级，设置、接收目录和 AirDrop 身份都会保留。测试版 `v3.0.2-alpha` 里的 Rust 后端不在这一版里。 / New **Stable**, superseding `v2.9.0`, with everything from `v2.9.1`–`v3.0.1`. The main changes are below; details are in CHANGELOG.md. It installs over your current version and keeps settings, the receive folder and the AirDrop identity. The Rust backend from the `v3.0.2-alpha` test build is not part of this release.

**v3.0.1 之后新增的修复 / New since v3.0.1**
- **修复部分中国大陆 Apple ID 读不到 iCloud 通讯录**（[#457](https://github.com/zheznanohana/nekodrop/issues/457)，感谢 @Kaidi5 的排查）：Apple 有时给出一个无法解析的通讯录服务器地址，登录成功后联系人数量仍是 0。现在会自动改用同一台服务器的 `icloud.com.cn` 地址。 / **Fixed iCloud contacts not loading for some mainland China Apple IDs** (#457, thanks @Kaidi5 for the analysis): Apple can name a contacts server whose address does not resolve, so sign-in worked but no contacts were read. nekodrop now tries the same server at its `icloud.com.cn` address.

**自 v2.9.0 以来：AirDrop / Since v2.9.0: AirDrop**
- **全新的原生 AirDrop 引擎，传输提速约 30%**：同一个 846 MB 文件、同一台 iPhone，从 57.3 提高到 74.6 MB/s，启动更快，占用的内存和 CPU 更少。 / **A new native AirDrop engine, about 30% faster**: the same 846 MB file to the same iPhone went from 57.3 to 74.6 MB/s, with a faster start and less memory and CPU use.
- **「保持原格式」时，iPhone 直接发 HEIC 和 HEVC 原片**（[#444](https://github.com/zheznanohana/nekodrop/pull/444)，感谢 @eitelkeit0708），不再先转成 JPEG 和 H.264。 / **With "keep original format", iPhones send HEIC and HEVC as they are** (#444, thanks @eitelkeit0708) instead of converting to JPEG and H.264 first.
- **发图片时对方能看到缩略图**（[#436](https://github.com/zheznanohana/nekodrop/pull/436)，感谢 @eitelkeit0708），**收到的文件可以保留原来的时间**（[#392](https://github.com/zheznanohana/nekodrop/pull/392)，感谢 @mihomoQ，默认关闭）。 / **Outgoing images carry a thumbnail** (#436, thanks @eitelkeit0708), and **received files can keep their original dates** (#392, thanks @mihomoQ; off by default).
- **接收时不再被后台搜索和蓝牙广播拖慢**（[#446](https://github.com/zheznanohana/nekodrop/pull/446)、[#393](https://github.com/zheznanohana/nekodrop/issues/393)，感谢 @eitelkeit0708 和 @YiHoooong）。 / **Background discovery and the Bluetooth beacon no longer slow down a receive** (#446, #393, thanks @eitelkeit0708 and @YiHoooong).
- **修复 iOS 26/27 上部分 iPhone 突然收发不了**（[#440](https://github.com/zheznanohana/nekodrop/pull/440)、[#231](https://github.com/zheznanohana/nekodrop/issues/231)，感谢 @eitelkeit0708）。 / **Fixed some iPhones on iOS 26/27 suddenly not sending or receiving** (#440, #231, thanks @eitelkeit0708).

**自 v2.9.0 以来：网卡 / Since v2.9.0: cards**
- **MT7922 / RZ616 升为 Diamond（钻石）**（[#387](https://github.com/zheznanohana/nekodrop/pull/387)，感谢 @YiHoooong）：实测发送 47.8 MB/s、接收 41.5 MB/s。 / **MT7922 / RZ616 moves to Diamond** (#387, thanks @YiHoooong): measured at 47.8 MB/s sending and 41.5 MB/s receiving.
- **Intel BE200 可以边上网边 AirDrop**（[#438](https://github.com/zheznanohana/nekodrop/pull/438)、[#439](https://github.com/zheznanohana/nekodrop/pull/439)，感谢 @Anira-Dev）：跨信道最高 25.8 MB/s，Wi-Fi 不掉线。 / **Intel BE200 runs AirDrop beside Wi-Fi** (#438, #439, thanks @Anira-Dev): up to 25.8 MB/s across channels without dropping Wi-Fi.
- **新支持 Panther Lake 笔记本上的 AX211**（[#428](https://github.com/zheznanohana/nekodrop/pull/428)，感谢 @zero1025）和 **TP-Link RTL8832CU USB 网卡**（实验性，[#391](https://github.com/zheznanohana/nekodrop/pull/391)，感谢 @imReker）。 / **New cards**: the AX211 in Panther Lake laptops (#428, thanks @zero1025) and the TP-Link RTL8832CU USB adapter (experimental, #391, thanks @imReker).
- **网卡卡住时更容易恢复**：5 GHz 信道反复卡住时自动改用 6 信道（[#286](https://github.com/zheznanohana/nekodrop/issues/286)，感谢 @hq999999）；MT7921 / MT7922 完全收不到信号时会提示怎么做（[#403](https://github.com/zheznanohana/nekodrop/issues/403)，感谢 @teamnils）。 / **Better recovery from a stuck card**: AirDrop moves to channel 6 when a 5 GHz channel keeps stalling (#286, thanks @hq999999), and an MT7921 / MT7922 that hears nothing says what to do (#403, thanks @teamnils).

**自 v2.9.0 以来：上网、登录和其他 / Since v2.9.0: Wi-Fi, sign-in and the rest**
- **Apple ID 登录更可靠**（[#421](https://github.com/zheznanohana/nekodrop/issues/421)）：Apple 服务器出错或证书服务器断线时自动重试，不用再输一遍密码和验证码。 / **More reliable Apple ID sign-in** (#421): server errors and dropped certificate requests are retried without asking for the password and code again.
- **用过 VPN 之后，不再出现「Wi-Fi 已连接但网页打不开」**；按需模式传完文件后，**网络唤醒设置不再被清掉**（[#412](https://github.com/zheznanohana/nekodrop/issues/412)，感谢 @JiPengLin）。 / **No more "connected, but no page opens" after using a VPN**, and **Wake-on-LAN settings survive an on-demand transfer** (#412, thanks @JiPengLin).
- **装了 Hyper-V 或 ZeroTier 时，安卓互传能连上电脑**（[#407](https://github.com/zheznanohana/nekodrop/issues/407)，感谢 @s793016）；**AltServer、iTunes Wi-Fi 同步等局域网发现不再失灵**（[#411](https://github.com/zheznanohana/nekodrop/pull/411)，感谢 @pedestrian139）。 / **Android Share reaches the PC with Hyper-V or ZeroTier installed** (#407, thanks @s793016), and **LAN discovery for AltServer and iTunes Wi-Fi sync works again** (#411, thanks @pedestrian139).
- **LocalSend 来件默认要你确认**（[#415](https://github.com/zheznanohana/nekodrop/pull/415)，感谢 @charleszhang309）；**修复更新包下载完、程序却还停在旧版本**。 / **LocalSend offers ask first by default** (#415, thanks @charleszhang309), and **an update can no longer download and leave the old version installed**.

**贡献者 / Contributors**

- 感谢 @Futaoj 的 v3 后端重构，以及上面提到的每一位。 / Thanks to @Futaoj for the v3 backend refactor, and to everyone named above.

## v3.0.2-alpha (Alpha / 测试版)

> **特殊测试版**：应用内更新不会推送这个版本，需要手动下载安装。覆盖安装 v3.0.1 即可升级，设置、接收目录与 AirDrop 身份全部保留。 / **Special test build**: the in-app updater does not offer this build; download and install it manually. Installs over v3.0.1 in place while preserving settings, the receive folder, and AirDrop identity.

- **Rust 后端重构合集（[#460](https://github.com/zheznanohana/nekodrop/pull/460)）**：
  - **Rust 服务完整化与切换就绪（[#459](https://github.com/zheznanohana/nekodrop/pull/459)、[#465](https://github.com/zheznanohana/nekodrop/pull/465)）**：移植 Windows WLAN/站点网络（`wlan`/`wlan_backup`/`wlan_ipv4`/`wlan_wake`/`tap_net`/`station_dns`）与 Supervisor 完整编排；补齐 `--dump-radio-launches`（与 C# 逐行一致）、`--give-back` 与 `--status` CLI；`install.ps1` 新增 `-UseRustService`（及 `NEKODROP_USE_RUST_SERVICE=1`）可选切换开关。 / **Full Rust service & cutover readiness** (#459, #465): ported Windows WLAN/station networking and full Supervisor orchestration; added `--dump-radio-launches` (line-identical with C#), `--give-back`, and `--status` modes; added `-UseRustService` / `NEKODROP_USE_RUST_SERVICE=1` opt-in cutover in `install.ps1`.
  - **共享传输层与原生协议插件（[#458](https://github.com/zheznanohana/nekodrop/pull/458)、[#466](https://github.com/zheznanohana/nekodrop/pull/466)）**：抽离共享 `nekodrop-transfer` crate，新增原生 Rust 协议引擎 `nekodrop-localsend`、`nekodrop-huaweishare`（CoAP UDP 5684 + P-256/AES-256-GCM + DFile TCP）与 `nekodrop-quickshare`（UKEY2 P-256 + Nearby Connections Protobuf + mDNS + BT 回环代理）。 / **Shared transfer layer & native Rust protocol plugins** (#458, #466): extracted shared `nekodrop-transfer` crate and added native Rust `nekodrop-localsend`, `nekodrop-huaweishare`, and `nekodrop-quickshare` engines.
  - **发布优化、退役清理与防漂移门禁（[#456](https://github.com/zheznanohana/nekodrop/pull/456)、[#464](https://github.com/zheznanohana/nekodrop/pull/464)）**：优化 Rust Release 编译配置（thin LTO / strip），清理已退役的 C# `app/flclash-link/`、`scripts/patch-engine.py`、`installer/airdrop-beacon.ps1`；补齐 `iwxradio/radio.json` 中的 `8086:E440` 并在 `nekodrop-cli verify-manifests` 增加跨源硬件清单一致性校验；清零全 workspace `clippy -D warnings` 并加固生产锁抗 poison。 / **Release/CI optimization, legacy cleanup & drift guards** (#456, #464): optimized release profile, removed retired legacy assets, added `8086:E440` to `iwxradio/radio.json` with cross-source PCIe validation in `nekodrop-cli verify-manifests`, resolved all workspace clippy warnings, and hardened production mutex poison handling.

## v3.0.1 (Preview / 预览版)

> 应用内更新会推送这个版本。从 v2.9.8 或 v3.0.0-alpha 直接升级，设置、接收目录和 AirDrop 身份都会保留。 / The in-app updater offers this build. It upgrades v2.9.8 and v3.0.0-alpha in place and keeps settings, the receive folder and the AirDrop identity.

- **原生 Rust AirDrop 引擎转为预览版**：v3.0.0-alpha 的新引擎（传输提速约 30%）随应用内更新推送给预览通道。 / **The native Rust AirDrop engine moves to Preview**: the v3.0.0-alpha engine (about 30% faster transfers) now reaches the preview channel through the in-app updater.
- **「保持原格式」时，iPhone 直接发 HEIC 和 HEVC 原片**（[#444](https://github.com/zheznanohana/nekodrop/pull/444)）。接收端改为声明 Apple 的媒体能力 v3，iOS 不再先把照片转成 JPEG、视频转成 H.264。大视频准备时间放宽到 120 秒；对方在开始上传前断开时，界面立刻显示失败，不用等满两分钟。 / **With "keep original format", iPhones send HEIC and HEVC as they are** (#444): the receiver advertises Apple's media capabilities v3, so iOS no longer converts photos to JPEG and videos to H.264 first. Large videos get 120 s to prepare, and a sender that leaves before uploading shows as failed at once.
- **接收时暂停后台搜索，连不上的设备逐步放慢探测**（[#446](https://github.com/zheznanohana/nekodrop/pull/446)）。接收文件期间不再发 /Discover 抢占 AWDL 信道；对没有应答的设备按 2、8、20、60 秒退避，对方换地址或端口、蓝牙重新唤醒后立即恢复。awdld 在接收突发时也会公平地回 ACK。 / **Background discovery pauses while receiving, and silent peers are probed less often** (#446): no /Discover competes with an upload for the AWDL channel, unanswered peers back off at 2, 8, 20 and 60 s, and a new address or port or a Bluetooth wake resets that. awdld also keeps ACKs fair during receive bursts.
- **修复 iOS 26/27 的 Apple N1 单播黑洞**（[#440](https://github.com/zheznanohana/nekodrop/pull/440)，[#231](https://github.com/zheznanohana/nekodrop/issues/231)）。awdld 能察觉并自行恢复；网卡在同一个接口上换 MAC 时，AirDrop 原地换用新地址并重新广播，接收端口和进行中的连接都保留，正在进行的搜索和发送会在新地址上重试。 / **Fixed the Apple N1 unicast black hole on iOS 26/27** (#440, #231): awdld detects and recovers from it, and when the adapter rotates its MAC on the same interface, AirDrop switches to the new address in place, re-announces it, keeps the receive port and open connections, and retries discovery and sends on the new address.
- **MediaTek 多设备 AWDL**（[#445](https://github.com/zheznanohana/nekodrop/pull/445)）：mtkradio 按设备分别记录序号和块确认状态，ADDBA 应答受控，接收卡住时自适应恢复。 / **MediaTek multi-peer AWDL** (#445): mtkradio keeps sequence and block-ack state per peer, gates ADDBA responses and recovers adaptively from receive stalls.
- **Intel BE200 缓冲式宏 TDMA**（[#439](https://github.com/zheznanohana/nekodrop/pull/439)）：跨信道 AirDrop 最高 25.8 MB/s，Wi-Fi 不掉线；修复 `_staq` / ADDBA 卡住。 / **Intel BE200 buffered macro-TDMA** (#439): up to 25.8 MB/s cross-channel AirDrop without dropping Wi-Fi, and fixes for `_staq` / ADDBA stalls.

**贡献者 / Contributors**

- [@eitelkeit0708](https://github.com/eitelkeit0708)：#440、#444、#445、#446。
- [@Anira-Dev](https://github.com/Anira-Dev)：#439。
- [@zheznanohana](https://github.com/zheznanohana)：合并到重构后的分支，并把引擎部分移植到 Rust AirDrop 引擎。 / Merged them onto the refactored branch and ported the engine changes to the Rust AirDrop engine.
- [@Futaoj](https://github.com/Futaoj)：v3 的后端重构（见 v3.0.0-alpha）。 / The v3 backend refactor (see v3.0.0-alpha).

## v3.0.0-alpha (Alpha / 测试版)

> **特殊测试版**：应用内更新不会推送这个版本，需要手动下载安装。直接覆盖安装 v2.9.8 即可升级，设置、接收目录和 AirDrop 身份（iPhone 上看到的还是同一台电脑）都会保留。 / **Special test build**: the in-app updater does not offer it; download and install it by hand. Installing over v2.9.8 upgrades in place and keeps settings, the receive folder and the AirDrop identity, so iPhones still see the same PC.

**AirDrop 引擎改为原生 Rust**（@zheznanohana） / **Native Rust AirDrop engine** (@zheznanohana)

- **AirDrop 传输提速约 30%。** 同一个 846 MB 文件、同一台 iPhone 实测：旧引擎（12/2）57.3 MB/s，新引擎 74.6 MB/s；当天另一次 68.8 MB/s，约快 20%。比旧版最快的一次（66.7 MB/s）快约 12%。引擎从内置 Python 换成原生程序 `nekodrop-airdrop.exe`：启动更快，传输时占用的内存和 CPU 更少；蓝牙唤醒在引擎内直接完成，不再另外启动 PowerShell。 / **AirDrop transfers about 30% faster.** The same 846 MB file to the same iPhone went from 57.3 MB/s on the old engine to 74.6 MB/s (another run that day: 68.8 MB/s, about 20% faster), about 12% above the old engine's best run (66.7 MB/s). The engine moves from the bundled Python to the native `nekodrop-airdrop.exe`: it starts faster and uses less memory and CPU while transferring, and the Bluetooth wake beacon runs inside the engine instead of a separate PowerShell process.
- **v2.9.8 的 AirDrop 功能全部保留**：仅限联系人、链接收发、Live Photo、保留原始时间戳、「保持原格式」、备用端口、发图片带缩略图（[#436](https://github.com/zheznanohana/nekodrop/pull/436)）、网卡失效后自动退避恢复（[#431](https://github.com/zheznanohana/nekodrop/issues/431)），以及 iPhone 唤醒后第一次连接被断开时的快速重试。 / **Every v2.9.8 AirDrop feature is kept**: Contacts Only, sending and receiving links, Live Photos, original timestamps, original media format, spare ports, image thumbnails (#436), backing off and recovering when the adapter stops working (#431), and the quick retry when an iPhone drops the first connection after waking.
- **升级时清理旧的 Python 引擎文件**，Windows 防火墙改为放行新引擎（[#277](https://github.com/zheznanohana/nekodrop/issues/277) 的阻止规则清理也覆盖它）。Quick Share、华为分享和插件仍使用内置 Python。 / **Upgrades remove the old Python engine files**, and Windows Firewall allows the new engine (the #277 block-rule cleanup covers it too). Quick Share, Huawei Share and plugins still use the bundled Python.
- 新增本地测试：`scripts\test-airdrop-loopback.py`（两个引擎在本机互传文件、缩略图和链接）和 `scripts\ci-local.ps1`（在自己的 Windows 上跑一遍 CI 的检查）。 / New local tests: `scripts\test-airdrop-loopback.py` (two engines exchange files, a thumbnail and a link on this PC) and `scripts\ci-local.ps1` (the CI checks on your own Windows machine).

**后端重构**（@Futaoj） / **Backend refactor** (@Futaoj)

- **拆出无界面核心**：新增 `NekoDrop.Core`（不依赖界面的业务核心）与 `NekoDrop.Contracts`（契约库），服务的 Supervisor 拆分为多个模块。 / **Headless core**: added `NekoDrop.Core` (business logic with no UI dependency) and `NekoDrop.Contracts`, and split the service's Supervisor into modules.
- **插件协议**：NPP-Radio v1（无线后端插件）与 NPP-User v3（用户态插件）规范，附 JSON Schema 和 Python / .NET SDK。 / **Plugin protocols**: NPP-Radio v1 (radio backends) and NPP-User v3 (user plugins), with JSON Schemas and Python / .NET SDKs.
- **网卡层**：各款网卡后端共用的 C++ 库 `radiocommon`，每款网卡一份 `radio.json` 描述；RTL8832CU（USB）的 WinUSB 驱动包。 / **Radios**: the shared C++ library `radiocommon` with a `radio.json` manifest per card, and the WinUSB driver package for the RTL8832CU (USB).
- **Rust 后端工作区**：Clash 出站联动改由原生 `nekodrop-flclash-link.exe` 负责（支持 FlClash、Clash Verge Rev 与独立 Clash）；随安装包附带诊断工具 `nekodrop-cli.exe` 和实验性的 Rust 服务 `nekodrop-service-rs.exe`（目前只在构建时自检，实际运行的服务仍是 `NekoDropService.exe`）。 / **Rust backend workspace**: Clash egress handling moves to the native `nekodrop-flclash-link.exe` (FlClash, Clash Verge Rev and standalone Clash); the installer also carries the diagnostic tool `nekodrop-cli.exe` and the experimental Rust service `nekodrop-service-rs.exe` (self-tested at build time only; the running service is still `NekoDropService.exe`).
- 移除旧的实验性内核驱动路径。 / Removed the old experimental kernel driver path.

**贡献者 / Contributors**

- [@Futaoj](https://github.com/Futaoj)：后端重构、插件协议与 SDK、`radiocommon` 网卡库、Rust 后端工作区与 `nekodrop-flclash-link`。 / Backend refactor, plugin protocols and SDKs, the `radiocommon` radio library, the Rust backend workspace and `nekodrop-flclash-link`.
- [@zheznanohana](https://github.com/zheznanohana)：原生 Rust AirDrop 引擎、从 v2.9.8 的升级迁移、实测与发布。 / The native Rust AirDrop engine, the upgrade path from v2.9.8, testing and the release.

## v2.9.9 (Alpha / 测试版)

- **后端微内核与双插件协议架构重构（跟进主线 v2.9.8）**：移除旧内核驱动路径，抽离 `NekoDrop.Contracts` 契约库与无头核心 `NekoDrop.Core`，实现 `NPP-Radio v1` 无线电插件宿主与 `NPP-User v3` 用户态插件协议（提供 JSON Schema 及 Python / .NET / Rust SDK），并统一共享 C++ 无线电基础库 `radiocommon`。 / Backend microkernel and dual plugin protocol refactor (synced with main v2.9.8): removed legacy kernel driver paths, extracted `NekoDrop.Contracts` and headless `NekoDrop.Core`, implemented the `NPP-Radio v1` radio plugin host and `NPP-User v3` user plugin protocol (with JSON Schemas and Python / .NET / Rust SDKs), and consolidated the shared C++ `radiocommon` library.
- **融合 Rust 后端工作区并打包发布**：正式使用原生 Rust 版 `nekodrop-flclash-link.exe` 替换原 C# Clash 出站联动进程（完整支持 `--enable`/`--disable`/`--stop` 生命周期、FlClash / Clash Verge Rev / Standalone 自动发现与租约回滚）；随安装包一并集成诊断与清单校验工具 `nekodrop-cli.exe` 及实验性 Rust 服务骨架 `nekodrop-service-rs.exe`（主服务由重构后的 C# `NekoDropService.exe` 负责实际硬件接管与子进程管理）。 / Integrated the 6-crate Rust backend workspace into the installer: replaced the C# Clash egress watcher with the native Rust `nekodrop-flclash-link.exe` (supporting `--enable`/`--disable`/`--stop`, FlClash / Clash Verge Rev / Standalone discovery, and lease rollback), and bundled `nekodrop-cli.exe` plus experimental `nekodrop-service-rs.exe` alongside the refactored C# `NekoDropService.exe`.

## v2.9.8 (Preview / 预览版)

- **Apple ID 验证通过后，AirDrop 证书服务器断线时可以接着领证书。** NekoDrop 会重试，并保留已经通过验证的登录状态，不用再输一遍密码和验证码。 / NekoDrop retries AirDrop certificate requests after a connection failure and resumes from the verified Apple ID session without asking for the password or verification code again.

- **修复安装包下载完、程序却还停在旧版本的问题。** 安装器不再调用本机的 C# 编译器，遇到占用中的旧程序文件会先换名，再装入新文件。 / Fixed an update that could download successfully but leave the old app installed. Setup now moves locked files aside without invoking the local C# compiler.

## v2.9.7 (Preview / 预览版)

- **Apple ID 验证后遇到 503，在同一次登录里重试**（[#421](https://github.com/zheznanohana/nekodrop/issues/421)）。Apple 给出等待时间时会按提示重试，不再因为这类故障切换登录配置、重新跑验证。 / After Apple ID verification, retry temporary server errors within the same sign-in flow.
- **发图片时，AirDrop 随请求带上缩略图**（[#436](https://github.com/zheznanohana/nekodrop/pull/436)）。iPhone 和 Mac 可以在接收提示中显示预览。 / AirDrop sends a thumbnail with outgoing images so the receiving device can show a preview.
- **LocalSend 来件默认手动确认**（[#415](https://github.com/zheznanohana/nekodrop/pull/415)）。开启全局「所有人」后可自动接收；LocalSend 设备仍可作为中继目标。 / LocalSend offers require confirmation unless global auto-accept is set to Everyone. LocalSend peers remain available as relay destinations.
- **无线启动失败时，后台重复唤醒不再打断服务的重试**（[#312](https://github.com/zheznanohana/nekodrop/pull/312)）。这一版也更新了服务通信、MediaTek radio 的退出处理和 Quick Share 蓝牙连接（[#423](https://github.com/zheznanohana/nekodrop/pull/423)）。 / Background wake requests no longer interrupt an active radio recovery. This build also updates service messaging, MediaTek radio shutdown, and Quick Share Bluetooth handling.
- **MT7922 / RZ616 升为 Diamond（钻石）**。已验证 5 GHz 并发；AirDrop 实测发送 47.8 MB/s、接收稳定 41.5 MB/s（[#387](https://github.com/zheznanohana/nekodrop/pull/387)）。 / MT7922 / RZ616 moves to Diamond, with verified 5 GHz Concurrent support and measured two-way AirDrop.

## v2.9.6 (Preview / 预览版)

- **恢复 Windows Wi-Fi 后，AirDrop 停止在已失效的网卡接口上反复搜设备**（#431）。接口回来后自动恢复搜索。 / AirDrop pauses discovery on an unavailable interface and resumes when it becomes reachable again.
- **只关 AirDrop，托盘不再显示「已暂停」**（#422）。LocalSend 和安卓互传的接收状态照常显示。 / Turning off AirDrop no longer makes the whole app look paused in the tray.
- **改进睡眠唤醒和无线配置保存，修正一款 AX201 的网卡识别**（#419、#416、#418）。LocalSend 会核对 HTTPS 接收端的证书（#408）。 / Improved wake handling and configuration writes, corrected an AX201 profile, and added LocalSend receiver certificate verification.
- **AirDrop 更快重试刚唤醒的 iPhone**（#434）；**MT7922 / RZ616** 在接收中断时会尝试恢复（#435）。 / AirDrop retries a newly awakened iPhone sooner and attempts recovery if MT7922 stops receiving during a session.
- **同一个安装包包含三项网卡更新**：Intel **BE200** 并发联网和 AirDrop（#438）、Panther Lake **AX211 GF / E440:0094**（#428）、TP-Link **RTL8832CU USB / 2357:0150** 按需传输（#391）。 / One installer includes BE200 Concurrent updates, Panther Lake AX211 GF support, and on-demand AirDrop for RTL8832CU USB.

## v2.9.5 (Preview / 预览版)

**修复 / Fixed**
- **按需模式传完文件后，网卡的唤醒设置不再被清掉**（[#412](https://github.com/zheznanohana/nekodrop/issues/412)，感谢 @JiPengLin 的分析，连要恢复哪几项设置都查好了）：网卡交还给原厂驱动后，Windows 会把设备管理器「电源管理」里的「允许此设备唤醒计算机」「只允许幻数据包唤醒计算机」重置为关闭，网络唤醒（WOL）就失效了。现在 nekodrop 会记下这几项设置，交还网卡后把原来开着的重新打开；nekodrop 不会关掉任何一项。 / **The card's wake settings survive an on-demand transfer** (#412, thanks @JiPengLin for the analysis, down to which settings to restore): after the card went back to the vendor driver, Windows reset Device Manager's "Allow this device to wake the computer" and "Only allow a magic packet to wake the computer", so Wake-on-LAN stopped working. nekodrop now keeps these settings and turns the ones that were on back on after the hand-back; it never turns one off.
- **MT7921 / MT7922 在扫描 Wi-Fi 时被关掉，不再让 Windows 找不到网络**（[#413](https://github.com/zheznanohana/nekodrop/pull/413)，感谢 @RayrenSX 的修复和实测）：扫描到一半时停止 AirDrop（例如在扫描时选了一个 Wi-Fi），网卡可能没回到原来的信道就被重置，交还后 Windows 列不出任何网络，要完全关机才恢复。现在先回到 AirDrop 信道、退出扫描再关闭；关闭没成功时，交还给 Windows 后会把网卡重启一次。 / **An MT7921 / MT7922 stopped during a Wi-Fi scan no longer leaves Windows without networks** (#413, thanks @RayrenSX for the fix and the testing): stopping AirDrop mid-scan (for example by picking a Wi-Fi network while it scanned) could reset the card before it returned to its channel, and Windows then listed no networks until a full shutdown. The radio now returns to the AirDrop channel and leaves the scan before it closes; if the shutdown fails, the card is restarted once after it goes back to Windows.

## v2.9.4 (Preview / 预览版)

**修复 / Fixed**
- **装了 Hyper-V 或 ZeroTier 等虚拟网卡时，安卓互传能连上电脑**（[#407](https://github.com/zheznanohana/nekodrop/issues/407)，感谢 @s793016 定位原因并给出修复）：以前用了 Hyper-V 外部虚拟交换机时，真正的局域网地址在 vEthernet 上，会被跳过；ZeroTier、Tailscale 这类组网工具的地址反而被告诉手机，手机连不回来。现在优先选网关在同一网段的地址，组网工具的网卡不再参与。 / **Android Share (MTA) reaches the PC with Hyper-V or ZeroTier installed** (#407, thanks @s793016 for finding the cause and the fix): with a Hyper-V external switch the real LAN address sits on vEthernet and was skipped, while the address of an overlay network such as ZeroTier or Tailscale was offered to the phone, which could not connect back. The address whose gateway is on its own subnet now comes first, and overlay adapters are left out.
- **AirDrop 的虚拟网卡 awdl0 不再抢占局域网组播**（[#411](https://github.com/zheznanohana/nekodrop/pull/411)，感谢 @pedestrian139）：awdl0 以前跃点数是 5，排在所有网卡前面，Bonjour 会跑到它上面，导致 AltServer、iTunes Wi-Fi 同步等局域网发现失灵。现在它的跃点数设为 9999；AirDrop 按网卡直接使用 awdl0，不受影响。 / **AirDrop's awdl0 adapter no longer takes over LAN multicast** (#411, thanks @pedestrian139): its interface metric of 5 put it ahead of every other adapter, so Bonjour bound to it and LAN discovery for AltServer, iTunes Wi-Fi sync and similar tools broke. Its metric is now 9999; AirDrop uses awdl0 directly and is not affected.

## v2.9.3 (Preview / 预览版)

**新增 / Added**
- **MT7921 / MT7922 完全收不到信号时会提示**（[#403](https://github.com/zheznanohana/nekodrop/issues/403)，感谢 @teamnils 的分析和思路）：这类网卡偶尔会卡在一种状态，启动一切正常，却收不到任何信号，重启电脑也没用。以前界面只会一直显示「正在寻找附近的设备」，现在大约一分钟后会告诉你关机并断电一分钟。 / **An MT7921 / MT7922 that receives nothing at all now says so** (#403, thanks @teamnils for the analysis and the idea): these cards can get stuck in a state where they start normally but hear no signal, and restarting the PC does not help. The window used to keep saying "Looking for nearby devices"; after about a minute it now tells you to shut down and cut the power for a minute.

**修复 / Fixed**
- **通知弹不出来时能查到原因**：以前通知失败没有任何记录，第三方插件的接收请求和通知就像没发过一样。现在原因会写进日志（例如在 Windows 设置里关掉了通知），插件调用 `notify` 时也会收到。开始菜单里的 nekodrop 快捷方式被删掉时，会自动重新登记通知。 / **A notification that does not appear now leaves a reason**: failures used to go unrecorded, so a third-party plugin's receive request or notification seemed never to have been sent. The reason is now in the log (for example, notifications turned off in Windows Settings), and a plugin that calls `notify` gets it too. If nekodrop's Start menu shortcut was deleted, nekodrop registers its notifications again by itself.

## v2.9.2 (Preview / 预览版)

**修复 / Fixed**
- **用过 VPN 之后，不再出现「Wi-Fi 已连接但网页打不开」**：深信服 EasyConnect 这类 VPN 会改掉网卡的 DNS，断开后却不改回 nekodrop 的网卡。现在「同时联网和 AirDrop」模式下，如果网卡上另外设置的 DNS 都没有应答，而路由器给的 DNS 正常，nekodrop 会在一分钟内自动改回路由器的 DNS。VPN 正在使用时不受影响；你自己设的 DNS 如果只是在当前网络用不了，换到能用的网络会自动恢复。 / **No more "Wi-Fi connected, but no page opens" after using a VPN**: VPN clients such as Sangfor EasyConnect change the DNS servers of every adapter and do not change them back on nekodrop's. In Concurrent mode, when none of the DNS servers set on the adapter answers and the router's do, nekodrop now goes back to the router's within a minute. A VPN in use is not affected, and DNS servers you set yourself come back on a network where they work.
- **用旧版互传协议（v1）的手机不再显示成「可发送」**（[#362](https://github.com/zheznanohana/nekodrop/issues/362)、[#394](https://github.com/zheznanohana/nekodrop/issues/394)，感谢 @OldSaria66 和 @amao12580）：nekodrop 还不能和这类手机互传，以前却显示「可发送」，点了只报一串代码。现在会直接写明「旧版互传，暂不支持」，并提示可以改用 LocalSend。有些手机的名字显示成一长串乱码，也一并修好了。 / **Phones with the older Android Share protocol (v1) no longer say "Ready"** (#362, #394, thanks @OldSaria66 and @amao12580): nekodrop cannot exchange files with them yet, but listed them as ready and then failed with a bare code. They now say "Older Android Share, not supported yet" and point to LocalSend. Some phones also showed a long string of random characters as their name; that is fixed too.

**改进 / Improved**
- **在 5 GHz 信道上反复卡住时，自动改用 6 信道**（[#286](https://github.com/zheznanohana/nekodrop/issues/286)，感谢 @hq999999 的多份日志）：有的 AX210 一到 149 信道就发不出数据，以前会一直在 149 上重启。现在两分钟内第二次卡住，就自动退回 6 信道并留在那里，能传但速度较慢。在「网卡与高级」里指定了固定信道的不受影响。诊断日志也会记下卡住时网卡的状态，方便继续查原因。 / **AirDrop moves to channel 6 when a 5 GHz channel keeps stalling** (#286, thanks @hq999999 for the logs): some AX210 cards stop sending as soon as they use channel 149, and nekodrop kept restarting them there. After a second stall within two minutes it now goes to channel 6 and stays there: slower, but it works. A fixed channel you chose in settings is kept. The log also records the state of the card during a stall, to help find the cause.

## v2.9.1 (Preview / 预览版)

**新增 / Added**
- **可以保留文件原来的时间**（[#392](https://github.com/zheznanohana/nekodrop/pull/392)，感谢 @mihomoQ）：在「设置 → 网络与接收」打开「保留文件原始时间戳」后，通过 AirDrop、LocalSend 和互传联盟收到的文件会保留原来的创建和修改时间，照片和视频尽量用拍摄时间。默认关闭，这样新收到的文件仍按接收时间排在最前。 / **Received files can keep their original dates** (#392, thanks @mihomoQ): turn on "Preserve original file timestamps" in Settings → Network, and files received over AirDrop, LocalSend and Android Share keep their creation and modification times; photos and videos use the capture date where possible. It is off by default, so new files still sort by when they arrived.

**改进 / Improved**
- **MT7922 / RZ616 的 AirDrop 快了很多**（[#387](https://github.com/zheznanohana/nekodrop/pull/387)，感谢 @YiHoooong 实测）：作者给 iPhone 发一个 621 MB 的视频，速度为 43–65 MB/s；以前发送最高只有约 5.5–10 MB/s。打开高吞吐模式时，从 iPhone 接收约 41–51 MB/s。 / **Much faster AirDrop on the MT7922 / RZ616** (#387, thanks @YiHoooong for the tests): the author sent a 621 MB video to an iPhone at 43–65 MB/s, where sending used to top out at about 5.5–10 MB/s. With high-throughput mode on, receiving from an iPhone ran at about 41–51 MB/s.
- **接收大文件时开着 nekodrop 窗口，不再拖慢速度**（[#393](https://github.com/zheznanohana/nekodrop/issues/393)，感谢 @YiHoooong 的对比测试）：Wi-Fi 和蓝牙共用一张网卡时，窗口打开后的蓝牙广播会抢占传输时间，作者在 MT7922 上测得速度从 51 掉到 13 MB/s。现在接收超过 3 秒就暂停广播，传完再恢复。 / **Keeping the nekodrop window open no longer slows down a large receive** (#393, thanks @YiHoooong for the comparison): when Wi-Fi and Bluetooth share one card, the Bluetooth beacon that runs while the window is open took time from the transfer; on an MT7922 the speed fell from 51 to 13 MB/s. The beacon now pauses once a receive has lasted 3 seconds and comes back afterwards.

## v2.9.0 (Stable / 稳定版)

> 新的稳定版，替代 `v2.8.0`，包含 `v2.8.1`–`v2.8.9` 的全部改动，主要内容列在下面，细节见 [CHANGELOG.md](https://github.com/zheznanohana/nekodrop/blob/main/CHANGELOG.md)。/ New **Stable**, superseding `v2.8.0`, with everything from `v2.8.1`–`v2.8.9`. The main changes are below; details are in CHANGELOG.md.

**v2.8.9 之后新增的修复 / New since v2.8.9**
- **第三方插件会跟着网络变化自动启动和重启**：以前开机时还没连上网，需要局域网的插件就一直不启动；换了 Wi-Fi，插件还在用旧的 IP 地址。现在网络稳定后会自动处理，正在传文件时会等传完。 / **Third-party plugins follow network changes**: a plugin that needs the local network never started if the PC was still offline when nekodrop started, and kept the old IP address after a switch to another Wi-Fi. nekodrop now starts or restarts it once the network has settled, and waits for a running transfer to finish.
- 插件开发文档写清楚了怎样在后台一直能被发现，以及怎样弹出接收文件的通知。 / The plugin docs now explain how to stay discoverable in the background and how to show the receive notification.

**自 v2.8.0 以来：网卡和速度 / Since v2.8.0: cards and speed**
- **Intel 网卡传文件更快，上网更稳**（[#355](https://github.com/zheznanohana/nekodrop/pull/355)、[#378](https://github.com/zheznanohana/nekodrop/pull/378)，感谢 @mihomoQ）：AX210 按需模式发给 iPhone 从 41.5 提高到 52.1 MB/s；「同时联网和 AirDrop」模式下，Wi-Fi 和 AirDrop 在同一信道时延迟更稳，连 iPhone 热点不再丢包。 / **Intel cards: faster transfers, steadier Wi-Fi** (thanks @mihomoQ): sending to an iPhone from an AX210 in On-Demand mode went from 41.5 to 52.1 MB/s. In Concurrent mode, latency is steadier when Wi-Fi and AirDrop share a channel, and an iPhone hotspot no longer loses packets.
- **Realtek RTL8852BE 的 AirDrop 双向可用**（[#350](https://github.com/zheznanohana/nekodrop/pull/350)，感谢 @Windyskr）：发给 iPhone 从约 0.4 提高到 36–40 MB/s，接收从 6–10 提高到约 32 MB/s。 / **Realtek RTL8852BE: AirDrop works both ways** (thanks @Windyskr): sending to an iPhone went from about 0.4 to 36–40 MB/s, and receiving from 6–10 to about 32 MB/s.
- **MT7902 从 iPhone 接收不再只有约 160 KB/s**（[#354](https://github.com/zheznanohana/nekodrop/issues/354)，感谢 @simple66666），实测约 10 MB/s。 / **MT7902: receiving from an iPhone is no longer stuck at about 160 KB/s** (thanks @simple66666); it reached about 10 MB/s in their test.
- **实验性支持 Lunar Lake 笔记本上的 AX211**（[#383](https://github.com/zheznanohana/nekodrop/issues/383)，感谢 @PafaTao）。 / **Experimental support for the AX211 in Lunar Lake laptops** (thanks @PafaTao).

**自 v2.8.0 以来：上网 / Since v2.8.0: staying online**
- **连着企业网、校园网时不再断网**（[#352](https://github.com/zheznanohana/nekodrop/issues/352)，感谢 @bestxby）：「同时联网和 AirDrop」模式连不上需要账号登录的 Wi-Fi（802.1X），现在会自动改用按需模式。需要网页登录的 Wi-Fi 也更容易拿到 IP 地址（[#381](https://github.com/zheznanohana/nekodrop/pull/381)，感谢 @mihomoQ）。 / **Company and campus Wi-Fi no longer goes offline** (thanks @bestxby): Concurrent mode cannot join Wi-Fi with an account sign-in (802.1X), so nekodrop now switches to On-Demand mode. Wi-Fi with a login page is also more likely to give the PC an IP address (thanks @mihomoQ).
- **检测到 Clash 的 TUN 网卡时，自动打开「Clash TUN 联动」**（[#363](https://github.com/zheznanohana/nekodrop/issues/363)），不想用可以在「设置 → 插件」移除。 / **Clash TUN switching turns on by itself when a Clash TUN adapter is found**; remove it in Settings → Plugins if you do not want it.
- **Wi-Fi 断线和电脑唤醒后的恢复更可靠**（[#379](https://github.com/zheznanohana/nekodrop/pull/379)，感谢 @mihomoQ）。 / **More reliable recovery after Wi-Fi drops and after sleep** (thanks @mihomoQ).

**自 v2.8.0 以来：收发文件 / Since v2.8.0: sending and receiving**
- **小米手机可以直接发文件到电脑，不用每次扫码**（[#372](https://github.com/zheznanohana/nekodrop/pull/372)，感谢 @cute-aaa）：在电脑上登录一次小米账号，手机上选「我的笔记本」。小米手机也能设为默认发送设备、存进中继规则（[#357](https://github.com/zheznanohana/nekodrop/issues/357)，感谢 @niustark）。 / **Xiaomi phones can send straight to the PC, with no QR code each time** (thanks @cute-aaa): sign in to your Xiaomi account once on the PC, then pick "My laptop" on the phone. A Xiaomi phone can also be a default send device and part of a relay rule (thanks @niustark).
- **接收大文件和大量实况照片不再中途卡住或失败**（[#377](https://github.com/zheznanohana/nekodrop/issues/377)，感谢 @caixiaohu1641687398）。 / **Large files and big batches of Live Photos no longer stall or fail midway** (thanks @caixiaohu1641687398).
- **默认接收文件夹跟随 Windows 的「下载」位置**（[#356](https://github.com/zheznanohana/nekodrop/pull/356)，感谢 @yiming564）：把「下载」移到别的盘后，新收到的文件会存到那里。 / **The default receive folder follows Windows Downloads** (thanks @yiming564): if you moved Downloads to another drive, new files go there.
- **一加等手机不再重复显示成两台**（[#388](https://github.com/zheznanohana/nekodrop/pull/388)，感谢 @YiHoooong），**粘贴的截图不再变成全透明**（[#373](https://github.com/zheznanohana/nekodrop/pull/373)，感谢 @charleszhang309）。 / **OnePlus and similar phones no longer show up twice** (thanks @YiHoooong), and **pasted screenshots no longer turn fully transparent** (thanks @charleszhang309).

**自 v2.8.0 以来：第三方插件和后台 / Since v2.8.0: plugins and background use**
- **插件可以一键更新，一次就能卸干净**；插件经你允许后可以弹窗，例如请你输入配对码。 / **Plugins update in one click and uninstall completely the first time**; with your permission they can show a window, for example to ask for a pairing code.
- **后台更省电**（[#380](https://github.com/zheznanohana/nekodrop/pull/380)，感谢 @mihomoQ）：打开拖拽悬浮窗时，作者测得桌面空闲时的 CPU 用量少了约 79%。 / **Less work in the background** (thanks @mihomoQ): with the drag window on, the author measured about 79% less CPU use on an idle desktop.

## v2.8.9 (Preview / 预览版)

**改进 / Improved**
- **Intel 网卡发送更快**（[#378](https://github.com/zheznanohana/nekodrop/pull/378)，感谢 @mihomoQ 实测）：作者在 AX210 上给 iPhone 发一个 778 MB 的视频，按需模式从 41.5 提高到 52.1 MB/s，「同时联网和 AirDrop」模式从 40.2 提高到 47.1 MB/s。 / **Faster sending on Intel cards** (#378, thanks @mihomoQ for the tests): sending a 778 MB video to an iPhone from an AX210 went from 41.5 to 52.1 MB/s in On-Demand mode, and from 40.2 to 47.1 MB/s in Concurrent mode.
- **切换模式时更快把网络交还给 Windows**（[#379](https://github.com/zheznanohana/nekodrop/pull/379)，感谢 @mihomoQ）：清理 nekodrop 虚拟网卡的地址，从约 1.4 秒缩短到不到 0.1 秒。 / **The network goes back to Windows sooner when you switch modes** (#379, thanks @mihomoQ): clearing the address of nekodrop's virtual adapter takes under 0.1 seconds instead of about 1.4.
- **后台更省电**（[#380](https://github.com/zheznanohana/nekodrop/pull/380)，感谢 @mihomoQ 实测）：打开拖拽悬浮窗时，nekodrop 不再监听系统里每个窗口的弹出，作者测得桌面空闲时的 CPU 用量少了约 79%。按需模式的蓝牙唤醒也只处理隔空投送的广播。 / **Less work in the background** (#380, thanks @mihomoQ for the tests): with the drag window on, nekodrop no longer listens to every window that opens in Windows; the author measured about 79% less CPU use on an idle desktop. Bluetooth wake in On-Demand mode now only handles AirDrop advertisements.
- **收到的文件名更安全**（#380）：LocalSend、互传联盟和小米互传会去掉文件名里能伪装扩展名的隐藏字符。 / **Safer names for received files** (#380): LocalSend, Android Share and Xiaomi Share drop hidden characters that can disguise a file's extension.

**修复 / Fixes**
- **连着企业网、校园网时，不会再因为「同时上网和 AirDrop」而断网**（[#352](https://github.com/zheznanohana/nekodrop/issues/352)，感谢 @bestxby 的日志）：需要账号登录的 Wi-Fi（802.1X）在这个模式下连不上，以前网卡仍会被接管，整台电脑没有网。现在会自动改用按需模式，并说明原因。 / **Company and campus Wi-Fi no longer goes offline in Concurrent mode** (#352, thanks @bestxby for the logs): this mode cannot join Wi-Fi with an account sign-in (802.1X), but nekodrop still took the card and left the PC without a network. It now switches to On-Demand mode and says why.
- **Wi-Fi 断线和电脑唤醒后的恢复更可靠**（#379）：适用于「同时联网和 AirDrop」模式。自动重连的网络不再被当成你手动选的；电脑唤醒时如果 nekodrop 正忙，也不会漏掉重新启动网卡。 / **More reliable recovery after Wi-Fi drops and after sleep** (#379): for Concurrent mode. A network rejoined automatically no longer counts as one you picked, and the card restart after sleep is no longer missed when nekodrop is busy at that moment.
- **托盘图标更稳定**（#380）：注册右键菜单时不会再关掉后台的 nekodrop，全新的 Windows 11 上图标颜色也能看清。 / **A steadier tray icon** (#380): registering the Explorer menu no longer closes nekodrop in the background, and the icon is visible on a fresh Windows 11.
- **小米手机可以存进中继规则**，断开后也会从列表里消失（#380）。 / **Xiaomi phones can be kept in relay rules**, and leave the list when they disconnect (#380).

## v2.8.8 (Preview / 预览版)

**改进 / Improved**
- **检测到 Clash 的 TUN 网卡时，自动打开「Clash TUN 联动」**（[#363](https://github.com/zheznanohana/nekodrop/issues/363)、[#352](https://github.com/zheznanohana/nekodrop/issues/352)）：以前在「同时联网和 AirDrop」模式下开 TUN 可能上不了网，要自己去加装这个插件。现在会自动打开并弹出通知，不需要管理员确认。在「设置 → 插件」移除后，不会再自动打开。适用于 Clash Verge Rev、FlClash 等使用 mihomo 内核的客户端；FlClash 仍需先开启一次外部控制器。 / **Clash TUN switching turns on by itself when a Clash TUN adapter is found** (#363, #352): in Concurrent mode, turning on TUN could cut off the internet until you added this module yourself. nekodrop now turns it on and shows a notification, with no administrator prompt. If you remove it in Settings → Plugins, it stays off. This covers clients with a mihomo core, such as Clash Verge Rev and FlClash; FlClash still needs its external controller turned on once.
- **发送完成后，等约 8 秒再重新唤醒对方的隔空投送**（[#374](https://github.com/zheznanohana/nekodrop/pull/374)，感谢 @charleszhang309）：以前传完立刻唤醒。现在先给 iPhone 一点收尾时间，好让它传完后更容易重新出现在列表里。每次发送后只唤醒一次，关掉 nekodrop 窗口就取消。 / **After a send, nekodrop waits about 8 seconds before waking the receiver's AirDrop again** (#374, thanks @charleszhang309): it used to do this at once. The iPhone now gets a moment to finish, which should help it show up in the list again. This happens once per send and is cancelled when you close the nekodrop window.
- **电脑名太短时会提示**（[#389](https://github.com/zheznanohana/nekodrop/issues/389)，感谢 @kato-megumi-0923 定位原因）：电脑名少于 8 个字符时，OPPO / 一加 / 真我手机搜不到电脑。互传联盟的设置里现在会说明，改名并重启即可。 / **A hint when the computer name is too short** (#389, thanks @kato-megumi-0923 for finding the cause): OPPO, OnePlus and realme phones cannot find a PC whose name has fewer than 8 characters. The Android Share setting now says so; rename the PC and restart.

**修复 / Fixes**
- **一加等手机不再重复显示成两台**（[#388](https://github.com/zheznanohana/nekodrop/pull/388)，感谢 @YiHoooong 在一加 Ace 5 上实测）：多出来的那台标着「仅接收」，点了发不出去。 / **OnePlus and similar phones no longer show up twice** (#388, thanks @YiHoooong, tested on a OnePlus Ace 5): the extra entry said "Receive only" and could not be sent to.

## v2.8.7 (Preview / 预览版)

**新增 / New**
- **支持 Lunar Lake 笔记本上的 AX211**（[#383](https://github.com/zheznanohana/nekodrop/issues/383)，感谢 @PafaTao 定位原因）：它和 BE201 共用设备 ID `8086:A840`，以前被当成 BE201，启动时报 `unsupported card`。现在会按 AX211 加载固件，目前是实验性支持。 / **AX211 in Lunar Lake laptops** (#383, thanks @PafaTao for finding the cause): it shares the device ID `8086:A840` with the BE201, was taken for one, and stopped with `unsupported card`. It now loads the AX211 firmware. Support is experimental.

**修复 / Fixes**
- **附近有另一台苹果设备时，接收大文件不再中途卡住**（[#377](https://github.com/zheznanohana/nekodrop/issues/377)，感谢 @caixiaohu1641687398 的日志）：适用于 AX200 / AX201 / AX210 / AX211 等 Intel 网卡。以前传输途中，另一台设备一来联系电脑，就会挤掉正在传文件的 iPhone，速度掉到几乎为零，最长持续一分钟。 / **Receiving a large file no longer stalls when another Apple device is nearby** (#377, thanks @caixiaohu1641687398 for the logs): for Intel cards such as AX200, AX201, AX210 and AX211. Another device contacting the PC mid-transfer used to push out the iPhone that was sending, and the speed fell to almost nothing for up to a minute.
- **校园网、企业网等需要网页登录的 Wi-Fi 更容易拿到 IP 地址**（[#381](https://github.com/zheznanohana/nekodrop/pull/381)，感谢 @mihomoQ 在 AX211 上实测）：适用于「同时联网和 AirDrop」模式。第一次请求没有回应时，会改用这类网络能接受的广播方式重试，家用路由器不受影响。 / **Campus and company Wi-Fi with a login page is more likely to give the PC an IP address** (#381, thanks @mihomoQ, tested on an AX211): for Concurrent mode. If the first request goes unanswered, nekodrop retries with the broadcast replies such networks need. Home routers are not affected.
- **小米手机可以设为默认发送设备**（[#357](https://github.com/zheznanohana/nekodrop/issues/357)，感谢 @niustark）：以前添加后不会保留。 / **A Xiaomi phone can be a default send device** (#357, thanks @niustark); it used to be dropped after you added it.
- **日志日期统一用公历**（[#384](https://github.com/zheznanohana/nekodrop/issues/384)，感谢 @Heybh 的报告）：Windows 区域设为沙特阿拉伯等地时，服务日志会写成 1448 年。 / **Log dates always use the Gregorian calendar** (#384, thanks @Heybh for the report): with a region such as Saudi Arabia, the service log said 1448.

## v2.8.6 (Preview / 预览版)

**新增 / New**
- **第三方插件可以弹窗了**：插件申请「弹出窗口」权限后，可以显示一段文字、最多三个按钮和一个输入框，例如请你输入配对码。窗口顶部固定显示插件名，弹出时不会抢走键盘；直接关掉后，它 30 秒内不能再弹。不想看到，可以点弹窗上的「不再允许这个模块弹窗」，或在「设置 → 插件」里关掉。开发者见 [PLUGINS.md](docs/PLUGINS.md#dialogs)。 / **Third-party modules can show pop-up windows**: with the new `dialog` permission, a module can show a text, up to three buttons and a text box, for example to ask for a pairing code. The module's name is always on top, and the window does not take the keyboard; after you close one without answering, the module has to wait 30 seconds. To turn them off, use the link in the window or Settings → Plugins. For developers: [PLUGINS.md](docs/PLUGINS.md#dialogs).

## v2.8.5 (Preview / 预览版)

**新功能 / New**
- **小米手机可以直接发文件到电脑，不用每次扫码**（[#372](https://github.com/zheznanohana/nekodrop/pull/372)，感谢 @cute-aaa）：在电脑上用小米账号扫码登录一次，手机和电脑连同一个局域网，然后在手机的文件管理里长按文件 → 发送 → 我的笔记本。以前登录过的账号会自动升级。手机上固定显示「我的笔记本」，改设备名不会变。@cute-aaa 用 Xiaomi 12S Ultra 和 17 Pro Max 双向实测，17 Pro Max 上 256 MiB 文件约 95–110 MB/s。扫码接收仍然保留。 / **Xiaomi phones can send straight to the PC, with no QR code each time** (#372, thanks @cute-aaa): sign in to your Xiaomi account once on the PC, keep both on the same LAN, then long-press a file in the phone's file manager → Send → My laptop. Existing sign-ins are upgraded automatically. The phone always shows "My laptop", whatever the device name. @cute-aaa tested both directions with a Xiaomi 12S Ultra and a 17 Pro Max, with a 256 MiB file at about 95–110 MB/s on the 17 Pro Max. Receiving by QR code is still there.

**改进 / Improved**
- **小米互传更容易上手**（[#372](https://github.com/zheznanohana/nekodrop/pull/372)）：装好小米互传模块后会自动开启，没登录时打开一次登录窗口。来自同一小米账号的文件会遵循「自动接受」设置。 / **Easier Xiaomi Share setup** (#372): installing the module turns it on and opens the sign-in window once if needed. Files from your own Xiaomi account follow the auto-accept setting.
- **LocalSend 只收下一部分文件时会说清楚**（[#375](https://github.com/zheznanohana/nekodrop/pull/375)，感谢 @charleszhang309）：显示实际送达几项，历史里分开记录已送达和未送达的。 / **LocalSend says when only some files were taken** (#375, thanks @charleszhang309): it shows how many were delivered, and the history lists delivered and undelivered items separately.

**修复 / Fixes**
- **一次接收很多实况照片，不再传到快 100% 时失败**（[#377](https://github.com/zheznanohana/nekodrop/issues/377)，感谢 @caixiaohu1641687398 的日志）：一张实况照片在传输里算好几个条目，以前总数超过 512 就会整批拒收。 / **Receiving many Live Photos at once no longer fails near 100%** (#377, thanks @caixiaohu1641687398 for the logs): one Live Photo counts as several entries, and more than 512 entries used to reject the whole batch.
- **粘贴的截图不再变成全透明**（[#373](https://github.com/zheznanohana/nekodrop/pull/373)，感谢 @charleszhang309）。 / **Pasted screenshots no longer turn fully transparent** (#373, thanks @charleszhang309).
- **按需模式：发送完成后的快速归还网卡重新生效**；传输中设备离线时，进度和取消按钮会保留；一次拖入超过 16 个邮件附件之类的虚拟文件时会提示分批，不再悄悄丢掉多出的；仿 Finder 窗口能回到左侧或上方副屏的原位置；一条格式错误的 LocalSend 消息不再中断找设备（[#375](https://github.com/zheznanohana/nekodrop/pull/375)，感谢 @charleszhang309）。 / **On demand: the quick hand-back of the card after sending works again**; progress and Cancel stay when a device goes offline mid-transfer; dropping more than 16 virtual files (such as mail attachments) asks for smaller batches instead of silently losing the rest; the Finder-style window returns to its place on a screen to the left or above; one malformed LocalSend message no longer stops discovery (#375, thanks @charleszhang309).
- **网卡不支持「同时」模式时，Wi-Fi 窗口会直接说明**（[#376](https://github.com/zheznanohana/nekodrop/issues/376)，感谢 @MafiaItachi）：以前选了「同时」后仍提示切换到「同时」，例如 MT7921。 / **The Wi-Fi window says so when the card cannot run Wi-Fi and AirDrop together** (#376, thanks @MafiaItachi): it used to ask you to switch to the mode already chosen, for example on an MT7921.
- **小米互传不再列出 Mac 上的小米互联服务**（[#371](https://github.com/zheznanohana/nekodrop/issues/371)，感谢 @V1ncentGa0）：目前发给它一定会失败。 / **Xiaomi Share no longer lists Xiaomi's Mac app** (#371, thanks @V1ncentGa0): sending to it always failed.

## v2.8.4 (Preview / 预览版)

**改进 / Improved**
- **Intel 网卡：Wi-Fi 和 AirDrop 在同一信道时，上网更稳、传文件更快**（[#355](https://github.com/zheznanohana/nekodrop/pull/355)，感谢 @mihomoQ）：适用于 AX200 / AX201 / AX210 / AX211 等网卡的「同时联网和 AirDrop」模式。以前两边轮流占用同一个信道，延迟忽高忽低，连 iPhone 热点时还会丢包。@mihomoQ 的 AX211 在 149 信道实测：发给 iPhone 从 32 提高到 41 MB/s，从 iPhone 接收从 31 提高到 45 MB/s；AX210 连 iPhone 热点时，丢包从约 20% 降到 0。 / **Intel cards: steadier Wi-Fi and faster transfers when Wi-Fi and AirDrop share a channel** (#355, thanks @mihomoQ): for Concurrent mode on AX200, AX201, AX210, AX211 and similar cards. The two used to take turns on the same channel, so latency swung up and down, and an iPhone hotspot lost packets. On @mihomoQ's AX211 on channel 149, sending to an iPhone went from 32 to 41 MB/s and receiving from 31 to 45 MB/s; on an AX210 joined to an iPhone hotspot, packet loss went from about 20% to 0.

**修复 / Fixes**
- **按需模式 + 仿 Finder 窗口：打开窗口就会开始找设备**（[#368](https://github.com/zheznanohana/nekodrop/issues/368)，感谢 @Captain-Yi 的日志）：以前打开这个窗口或用右键发送时，没有通知服务接管网卡，要等附近的 iPhone 把电脑唤醒才能搜到设备。 / **On demand with the Finder-style window: opening it now starts the search** (#368, thanks @Captain-Yi for the logs): opening this window, or sending from the right-click menu, did not ask the service to take the card, so nothing was found until a nearby iPhone woke the PC.
- **通过 LocalSend 找到的电脑显示为电脑图标**（[#365](https://github.com/zheznanohana/nekodrop/issues/365)，感谢 @babelturm）：以前显示成手机。 / **PCs found through LocalSend have a computer icon** (#365, thanks @babelturm); they used to look like phones.

## v2.8.3 (Preview / 预览版)

**修复 / Fixes**
- **MT7902 从 iPhone 接收不再只有约 160 KB/s**（[#354](https://github.com/zheznanohana/nekodrop/issues/354)，感谢 @simple66666 定位原因并实测）：nekodrop 以前告诉 iPhone 这张卡能同时收两路数据，实际只能收一路，iPhone 每次都要降速重发。现在如实声明，@simple66666 的电脑上恢复到约 10 MB/s。 / **MT7902: receiving from an iPhone is no longer stuck at about 160 KB/s** (#354, thanks @simple66666 for finding and testing the cause): nekodrop announced two spatial streams for a card that receives one, so the iPhone had to resend everything at a lower rate. On @simple66666's PC it now reaches about 10 MB/s.
- **「同时联网和 AirDrop」模式下，小米互传能找到手机了**（[#357](https://github.com/zheznanohana/nekodrop/issues/357)，感谢 @niustark 的日志）：这个模式下电脑通过 nekodrop 自己的虚拟网卡上网，查找小米手机时却跳过了它。 / **Xiaomi sharing looks for phones in Concurrent mode** (#357, thanks @niustark for the logs): in this mode the PC is online through nekodrop's own virtual adapter, which the search skipped.
- **默认接收文件夹跟随 Windows 的「下载」位置**（[#356](https://github.com/zheznanohana/nekodrop/pull/356)，感谢 @yiming564）：把「下载」移到别的盘后，文件会存到新位置的 `nekodrop` 文件夹，不再存回 C 盘。已经收到的文件不会移动，自己选过的文件夹保持不变。 / **The default receive folder follows Windows Downloads** (#356, thanks @yiming564): if you moved Downloads to another drive, files go to the `nekodrop` folder there. Files already received stay where they are, and a folder you chose yourself is kept.

## v2.8.2 (Preview / 预览版)

**第三方模块：一次卸干净，能看版本、能一键更新 / Third-party modules: uninstall once, see versions, update in one click**
- **修复要卸载两次才能卸掉**。以前卸载时模块还在运行，占着自己的文件夹，第一次只删掉一部分。现在先停止模块再卸载；之前留下的空文件夹不再显示，下次安装或卸载模块时会清掉。 / **Fixed modules that had to be uninstalled twice.** The module was still running and held its own folder, so the first try deleted only part of it. It is now stopped first. Empty folders left earlier no longer show and are cleared the next time you install or uninstall a module.
- **卸载不再留下设置和数据**。模块的设置、数据和对文件夹的访问权限会一起删除，收到的文件会保留。 / **Uninstalling no longer leaves settings and data behind.** The module's settings, data and access to your folders go too. Files you received stay.
- **一键更新**。*设置 → 插件* 会显示哪些模块有新版本，可以单独更新，也可以点「全部更新」，只需确认一次、重启一次。新版本多要了权限会列出来；更新失败会保留原来的版本。 / **One-click updates.** *Settings → Plugins* shows which modules have a newer version. Update one, or all of them with one confirmation and one restart. Newly asked permissions are listed, and a failed update keeps the old version.
- **防止重复安装**。再次安装已有的模块时，会说明是更新、同一版本还是旧版本，由你决定。 / **No accidental reinstalls.** Installing a module you already have now says whether it is an update, the same version or an older one, and you decide.

## v2.8.1 (Preview / 预览版)

**Realtek RTL8852BE 的 AirDrop 双向可用，速度大幅提升 / Realtek RTL8852BE: AirDrop both ways, much faster**（[#350](https://github.com/zheznanohana/nekodrop/pull/350)，感谢 @Windyskr / thanks @Windyskr）
- **发给 iPhone：约 0.4 MB/s → 36–40 MB/s**。原来的发射功率过高，信号失真，iPhone 解不出高速率的数据，现在降到合适的功率。 / **To an iPhone: about 0.4 MB/s → 36–40 MB/s.** The card sent at too high a power for the iPhone to decode its fast rates; the power is now lower.
- **从 iPhone 接收：6–10 MB/s → 约 32 MB/s**。网卡现在会先听信道是否空闲再发送，不再盖住 iPhone 的数据。 / **From an iPhone: 6–10 MB/s → about 32 MB/s.** The card now checks that the channel is free before it sends, so it no longer talks over the iPhone.
- **电脑能找到 iPhone 了**。以前 AirDrop 运行时，这张卡自带的蓝牙发不出信号，唤醒不了 iPhone。现在空闲时 Wi-Fi 和蓝牙共用天线；传输进行时，这张卡的蓝牙设备会暂停。 / **The PC now finds the iPhone.** The card's own Bluetooth was kept off the air while AirDrop ran and could not wake the iPhone. Wi-Fi and Bluetooth now share the antenna while idle; Bluetooth devices on this card pause during a transfer.

以上速度来自 @Windyskr 的一台电脑和一部 iPhone（372 MB 视频，信道 149）。其他网卡不受影响。 / Speeds are from @Windyskr's PC and iPhone (a 372 MB video, channel 149). Other cards are unchanged.

## v2.8.0 (Stable / 稳定版)

> 新的稳定版，替代 `v2.7.6`，包含 `v2.7.7`–`v2.7.13` 的全部改动，主要内容列在下面，细节见 [CHANGELOG.md](https://github.com/zheznanohana/nekodrop/blob/main/CHANGELOG.md)。/ New **Stable**, superseding `v2.7.6`, with everything from `v2.7.7`–`v2.7.13`. The main changes are below; details are in CHANGELOG.md.

**第三方模块能做的事更多，由你决定 / Third-party modules can do more, and you decide**
- **新增四项权限**：蓝牙、Wi-Fi（查看和切换网络）、连接这台电脑上的其他程序、读取剪贴板文字。蓝牙和 nekodrop 自带的协议用的是同一类能力：扫描和广播、GATT 连接读写、GATT 服务端、RFCOMM 收发。安装前照常逐项列出。 / **Four more permissions**: Bluetooth, Wi-Fi (see and switch networks), connecting to other programs on this PC, and reading clipboard text. Bluetooth covers what nekodrop's own protocols use: scans and advertisements, GATT as client and server, and RFCOMM. Each permission is listed before you install, as before.
- **装好以后也能逐项关掉**：*设置 → 插件* 里，每个第三方模块下面有一张权限卡片，互联网、蓝牙、Wi-Fi、通知、打开链接和剪贴板都可以单独开关。 / **Turn them off later**: in *Settings → Plugins* each third-party module has a card with switches for the internet, Bluetooth, Wi-Fi, notifications, web links and the clipboard.
- **修复模块读不到你要发送的文件**：模块以前打不开桌面、下载等位置的文件。现在只对正在发送的文件开放只读权限，发送结束就收回。 / **Modules can read the files you send**: they could not open files on the desktop, in Downloads and so on. Each file being sent is now opened to the module, read only, until the send ends.
- **修复模块在「公用网络」上连不到局域网**：Windows 新连的 Wi-Fi 默认就是公用网络。现在可以连局域网，没有互联网权限的模块仍然上不了网。已经装好的模块要重新安装一次才生效。 / **Modules reach the local network on public networks**, which is what Windows makes of a new Wi-Fi. Those without the internet permission still cannot reach the internet. Install a module once more for this to apply.

模块作者请看 / For module authors: [docs/PLUGINS.md](https://github.com/zheznanohana/nekodrop/blob/main/docs/PLUGINS.md#bluetooth)

**修复 / Fixes**
- **其他设备的驱动崩溃，不再连累 nekodrop 的网卡驱动**（[#346](https://github.com/zheznanohana/nekodrop/issues/346)，感谢 @JackieZ123430 的详细取证）：报告里 iPhone 的 USB 驱动崩溃时，同一个进程里的网卡代理驱动也一起退出，没能让网卡停止写内存，随后多个程序接连崩溃。现在代理驱动使用独立的进程，所有网卡都适用。Intel 网卡另外多一层保护：代理驱动意外退出时，先重新连上它、让网卡停下来，再释放内存。 / **A crash in another device's driver no longer takes nekodrop's card driver with it** (#346, thanks @JackieZ123430 for the detailed analysis): in the report the iPhone USB driver crashed, the card's proxy driver in the same process ended with it and could not stop the card from writing to memory, and many programs then crashed. The proxy now has a process of its own, on every card. Intel cards get one more safeguard: if the proxy goes away unexpectedly, nekodrop reconnects to it and stops the card before releasing the memory.
- **LocalSend 发送中途失败后可以马上重试**（[#344](https://github.com/zheznanohana/nekodrop/pull/344)，感谢 @charleszhang309）：上传失败时会通知接收端结束这次传输，对方不再一直显示忙碌。 / **LocalSend can retry right after a send fails midway** (#344, thanks @charleszhang309): the receiver is told to end the transfer, so it no longer stays busy.
- **互传联盟发送时没有局域网，提示里会写明怎么办**（[#345](https://github.com/zheznanohana/nekodrop/issues/345)，感谢 @Memory2314）：AirDrop 正在占用网卡时电脑没有 Wi-Fi，先选「暂停 AirDrop」，等 Wi-Fi 重新连上再发。 / **The Mutual Transfer Alliance "no LAN address" error now says what to do** (#345, thanks @Memory2314): while AirDrop holds the card the PC has no Wi-Fi, so choose "Pause AirDrop" and send once Wi-Fi is back.

**自 v2.7.6 以来 / Since v2.7.6**
- **Intel 网卡更快更稳**（[#328](https://github.com/zheznanohana/nekodrop/pull/328)、[#333](https://github.com/zheznanohana/nekodrop/pull/333)，感谢 @mihomoQ）：接收大文件不再掉到约 20 KB/s，跨信道发送明显提速，空闲时不再误重启。 / **Faster, steadier Intel cards** (thanks @mihomoQ): large receives no longer drop to about 20 KB/s, cross-channel sends are much faster, and an idle radio is no longer restarted by mistake.
- **实验性支持 MediaTek MT7927**（[#322](https://github.com/zheznanohana/nekodrop/pull/322)，感谢 @Ptnan7）**和 Meteor Lake 平台的 Intel AX201**（[#331](https://github.com/zheznanohana/nekodrop/issues/331)，感谢 @ZongXu-Luo）。 / **Experimental support for the MediaTek MT7927** (thanks @Ptnan7) **and the Intel AX201 on Meteor Lake** (thanks @ZongXu-Luo).
- **按需模式传完后，Windows 会自动连回 Wi-Fi**，802.1X 企业 / 校园网的登录信息也会保留（[#334](https://github.com/zheznanohana/nekodrop/issues/334)，感谢 @Captain-Yi）。 / **Windows reconnects to Wi-Fi after On-Demand transfers** and keeps 802.1X sign-ins (thanks @Captain-Yi).
- **MT7921 / MT7922 掉线后不再反复重试**，也不再交还给原厂驱动，避免系统卡死（[#338](https://github.com/zheznanohana/nekodrop/issues/338)，感谢 @LemonPG）。 / **An MT7921 / MT7922 that drops off the bus is no longer retried or handed back**, which could freeze the PC (thanks @LemonPG).
- **iPhone 发送时偶尔显示「已拒绝」已修复**（[#325](https://github.com/zheznanohana/nekodrop/pull/325)，感谢 @paynehe3023）。 / **iPhone sends no longer show "Declined" now and then** (thanks @paynehe3023).
- **商店可以下载主题，Quick Share 可以收文字和链接**（[#323](https://github.com/zheznanohana/nekodrop/pull/323)，感谢 @charleszhang309）。 / **Themes in the store; Quick Share receives text and links** (thanks @charleszhang309).
- **中继不再漏掉实况照片的视频，LocalSend 保存失败后可以马上重试**（[#339](https://github.com/zheznanohana/nekodrop/pull/339)，感谢 @charleszhang309）。 / **Relay no longer drops the video of a Live Photo, and LocalSend can retry right after a failed save** (thanks @charleszhang309).

## v2.7.13 (Preview / 预览版)

**修复 / Fixes**（[#339](https://github.com/zheznanohana/nekodrop/pull/339)，感谢 @charleszhang309 / thanks @charleszhang309）
- **中继不再漏掉文件**：实况照片的视频、和照片同名的视频以前不会转发，不保留本地副本时还会被一起删掉，现在都会转发。LocalSend 的接收方只收了一部分文件时，电脑上的整批文件会保留。 / **Relay no longer leaves files behind**: the video of a Live Photo, or one with the same name as a photo, was not passed on, and was deleted too when no local copy is kept. Both files are now forwarded. If a LocalSend receiver takes only some of the files, the whole batch stays on the PC.
- **LocalSend 保存失败后可以马上重试**：保存文件夹不可用时，以前会占着接收位置最多约两分钟，期间对方重试会被拒绝。另外，保存位置里有同名文件夹时会自动换一个文件名。 / **LocalSend can retry right after a failed save**: an unavailable save folder used to hold the receive slot for up to about two minutes, and retries were refused meanwhile. A folder with the same name as the incoming file now gets a new file name instead of an error.
- **商店加载时增删来源，会自动重新加载**，显示最新的结果。 / **Changing the store's sources while it loads reloads it**, so the list shows the latest sources.
- **一次发送多个链接，传输记录里每个链接各占一条**，不再只留下第一个。 / **Sending several links records each one in the history**, not just the first.

## v2.7.12 (Preview / 预览版)

**修复 / Fixes**
- **按需模式归还网卡后，802.1X 企业 / 校园 Wi-Fi 的账号密码会跟着配置一起恢复**（[#334](https://github.com/zheznanohana/nekodrop/issues/334)，感谢 @Captain-Yi）：Windows 按配置的 ID 保存 802.1X 登录信息，而网卡归还后 Windows 可能新建一个 WLAN 接口，恢复的配置换了 ID，Windows 找不到原来的登录信息，于是每次都要求重新输入。现在会把这份加密的登录信息原样移到新的 ID 下；nekodrop 不解密它，它也不离开该用户自己的注册表。更新后第一次可能还要再输一次。 / **802.1X (enterprise / campus) Wi-Fi sign-ins come back with the network after On-Demand hand-backs** (#334, thanks @Captain-Yi): Windows files an 802.1X sign-in under the profile's ID. A hand-back can create a new WLAN interface, where the restored profile gets a new ID, so Windows asked for the user name and password every time. The encrypted sign-in now moves to the new ID as it is; nekodrop never decrypts it and it stays in that user's own registry. You may have to type it once more after updating.
- **MT7921 / MT7922（含 RZ608）从 PCIe 总线掉线后，不再反复重试，也不再把它交还给原厂驱动**（[#338](https://github.com/zheznanohana/nekodrop/issues/338)，感谢 @LemonPG 的详细定位）：网卡的寄存器全部读出 `0xffffffff` 时，之前会连续重启 radio，退出时再交还给 Windows 驱动，报告里系统随后卡死重启。现在会停下来，提示关机并断电一分钟；从睡眠恢复、点「重试」或重新启动后会再检查一次，网卡恢复了就照常归还。 / **An MT7921 / MT7922 (RZ608 included) that drops off the PCIe bus is no longer retried in a loop or handed to the vendor driver** (#338, thanks @LemonPG for the detailed analysis): with every register reading `0xffffffff`, the radio used to restart again and again and the card then went back to Windows' driver, after which the reported PC froze and rebooted. nekodrop now stops and asks you to shut down and cut the power for a minute. It checks again after sleep, on Retry and after a restart, and gives the card back once it answers.
- **MT7921 / MT7922 接管网卡时的复位更稳妥**（[#338](https://github.com/zheznanohana/nekodrop/issues/338)）：复位前先关闭 PCIe L0s、DMA 和中断，等待复位完成的时间从 0.5 秒放宽到 2 秒。 / **Gentler reset when taking an MT7921 / MT7922** (#338): PCIe L0s, DMA and interrupts are turned off before the reset, and the reset gets 2 s instead of 0.5 s to finish.

## v2.7.11 (Preview / 预览版)

**修复 / Fixes**
- **按需模式下归还网卡后，Windows 又会自动连回 Wi-Fi 了**（[#334](https://github.com/zheznanohana/nekodrop/issues/334)，感谢 @Captain-Yi 提供日志）：在「同时上网和 AirDrop」模式里从 nekodrop 的 Wi-Fi 列表点过「断开」，再切到「传文件时临时接管网卡」或关闭模式后，这个「已断开」状态会一直留着，之后每次传完归还网卡都不让 Windows 重连（日志里是 `not reconnecting after AirDrop: Wi-Fi was disconnected in nekodrop`），要等服务重启才恢复。现在切换到其他模式时会清掉这个状态。 / **Windows reconnects to Wi-Fi again after On-Demand hand-backs** (#334, thanks @Captain-Yi for the logs): a "Disconnect" clicked in nekodrop's Wi-Fi list in Concurrent mode stayed in effect after switching to On-Demand or Off, so every later hand-back skipped reconnecting Windows' Wi-Fi (`not reconnecting after AirDrop: Wi-Fi was disconnected in nekodrop`) until the service restarted. Switching away from Concurrent now clears it.

## v2.7.10 (Preview / 预览版)

**性能与修复 / Performance & Fixes**
- **非 MLD Intel 网卡接收大文件不再跌速至 ~20 KB/s**（[#328](https://github.com/zheznanohana/nekodrop/pull/328)，感谢 @mihomoQ）：为非 MLD Intel 网卡（AX200 / AX201 / AX210 / AX211 / AX411 / 9560）启用主机侧 RX Block Ack 重排（`RxReorder`），并在 RX Block Ack 会话开启期间持续关闭混杂模式（单对端路径 60 秒无单播数据后自动关闭并恢复发现）。AX210 实测 815 MB 接收从 ~19–25 KB/s 恢复至 **26.4 MB/s**。 / **Non-MLD Intel cards no longer collapse to ~20 KB/s on large AirDrop receives** (#328, thanks @mihomoQ): enables host-side RX Block Ack reordering (`RxReorder`) on non-MLD Intel cards (AX200 / AX201 / AX210 / AX211 / AX411 / 9560) and keeps promiscuous mode off continuously while an RX BA session is open (retiring idle single-peer sessions after 60 s). Measured on AX210: 815 MB receive recovered from ~19–25 KB/s to **26.4 MB/s**.
- **Intel 网卡跨信道共存发送（Windows → iPhone）提速并消除时隙边界丢帧**（[#333](https://github.com/zheznanohana/nekodrop/pull/333)，感谢 @mihomoQ）：在 iPhone 切离 AWDL 信道前 9 ms 提前排空硬件聚合环，放宽用户态调度裕量。AX210 实测 11/16 跨信道共存发送从 5.5 MB/s（丢 384 帧）提升至 **38.3 MB/s（0 丢帧）**。 / **Faster cross-channel Windows → iPhone sends with zero slot-edge drops on Intel cards** (#333, thanks @mihomoQ): pre-drains the hardware aggregation ring 9 ms before peer away slots and widens user-mode schedule margins. Measured on AX210 (11/16 coex): 5.5 MB/s (384 drops) → **38.3 MB/s (0 drops)**.
- **修复 Intel 9462 等单天线（1×1）网卡在并发模式下触发固件致命错误**（[#336](https://github.com/zheznanohana/nekodrop/issues/336)，感谢 @FoureyedApple 的诊断日志）：HT/VHT 速率控制（`TLC_MNG_CONFIG_CMD`）仅在具备双发送天线且 AP 支持 RX STBC 时才启用 STBC 标志，避免单天线卡触发 UMAC `0x20101a0d` 断言（待真机验证）。 / **Fix Concurrent-mode firmware fatal error on 1×1 Intel cards such as Wireless-AC 9462** (#336, thanks @FoureyedApple for the logs): HT/VHT `TLC_MNG_CONFIG_CMD` now enables `STBC_MSK` only with two active TX chains and AP RX STBC support (unverified on 9462 hardware yet).

**实验性网卡支持 / Experimental hardware**
- **Meteor Lake 平台 Intel AX201（`8086:7E40`，Ma MAC + HR2 射频 `rf_id 0x0010a100`）**（[#331](https://github.com/zheznanohana/nekodrop/issues/331)，感谢 @ZongXu-Luo）：新增 `iwlwifi-ma-b0-hr-b0-89.ucode` 固件支持（API 89 MLD，无需外置 PNVM；尚未在真机实测，欢迎反馈诊断报告）。 / **Intel AX201 on Meteor Lake (`8086:7E40`, Ma MAC + HR2 radio `rf_id 0x0010a100`)** (#331, thanks @ZongXu-Luo): adds `iwlwifi-ma-b0-hr-b0-89.ucode` (API 89 MLD, no external PNVM; not yet verified on real hardware).

## v2.7.9 (Preview / 预览版)

**修复 / Fixes**
- **Intel 网卡空闲时不再被误判为发送卡死而重启 radio**（[#328](https://github.com/zheznanohana/nekodrop/pull/328) 的服务部分，感谢 @mihomoQ）：判断卡死时只算了「已完成」的帧，没算「发送失败」的帧，用久了累计 32 个以上失败帧，空闲 15 秒就会重启一次 radio（[#286](https://github.com/zheznanohana/nekodrop/issues/286) 的日志里能看到）。现在失败的帧也算已完成。 / **Intel cards are no longer restarted for a transmit stall while idle** (service part of #328, thanks @mihomoQ): the stall check counted only frames reported done, not failed ones, so a radio with 32 or more lifetime failures restarted after 15 idle seconds (seen in #286). Failed frames now count as completed.

## v2.7.8 (Preview / 预览版)

**修复 / Fixes**
- **iPhone 发送时偶尔显示「已拒绝」**（[#325](https://github.com/zheznanohana/nekodrop/pull/325) 的一部分，感谢 @paynehe3023）：有的 iPhone 发完请求就直接断开、不写结束块，或者块尾只有换行符，以前会回 400，手机上显示成被拒绝。现在收下已经完整的内容。 / **iPhone sends sometimes showed "Declined"** (part of #325, thanks @paynehe3023): some iPhones close the connection after the request instead of writing the closing chunk, or end a chunk with a bare LF; that used to answer 400, which the phone shows as declined. The complete body is now accepted.
- **Apple ID 登录后令牌还没发下来时，不再提前显示「AirDrop 身份已生效」**（[#327](https://github.com/zheznanohana/nekodrop/pull/327)，感谢 @Futaoj）：设置页会提示正在等待令牌，已有的证书不会被标成新账号的。 / **Apple ID sign-in no longer says the AirDrop identity is in use before the token arrives** (#327, thanks @Futaoj): Settings says it is waiting for the token, and an existing certificate is not relabelled as the new account's.
- **开始菜单只占一个「nekodrop」文件夹**（[#326](https://github.com/zheznanohana/nekodrop/issues/326)，感谢 @Andepthy）：nekodrop、恢复 Windows Wi-Fi 和诊断报告三个快捷方式放进同一个文件夹，升级时旧位置的快捷方式会删掉。 / **One "nekodrop" folder in the Start menu** (#326, thanks @Andepthy): nekodrop, restore Windows Wi-Fi and the diagnostic report now share one folder; the old shortcuts are removed on upgrade.

## v2.7.7 (Preview / 预览版)

**新功能 / New**
- **MediaTek MT7927（Wi-Fi 7）实验性支持，按需模式**（[#322](https://github.com/zheznanohana/nekodrop/pull/322)，感谢 @Ptnan7）：`14C3:7927`、`14C3:6639` 和 AMD RZ738（`14C3:0738`）走 `mtradio --mt7927`，在 MT7925 路径上加入 Linux mt76 对 MT7927 的改动（CBInfra 复位、RX 4/6/7 环、DBDC、5 GHz 用 band 1），固件为 linux-firmware 的 `mediatek/mt7927/`。已在一张卡（`SUBSYS_E0FE105B`）上与 iPhone 双向 AirDrop 实测；暂不支持同时连 Wi-Fi。/ **Experimental MediaTek MT7927 (Wi-Fi 7) support, on demand** (#322, thanks @Ptnan7): `14C3:7927`, `14C3:6639` and AMD RZ738 (`14C3:0738`) run `mtradio --mt7927`, the MT7925 path with Linux mt76's MT7927 changes (CBInfra reset, RX rings 4/6/7, DBDC, band 1 on 5 GHz), on linux-firmware's `mediatek/mt7927/` firmware. Two-way AirDrop with an iPhone tested on one card (`SUBSYS_E0FE105B`); Concurrent Wi-Fi not yet.
- **商店里可以下载主题了**：「设置 → 商店」新增「主题」分类，卡片带预览图，点「安装」下载、核对签名目录里的 SHA-256 后装到当前用户（不需要管理员权限），装好的显示「使用 / 正在使用」。想分享主题，往 nekodrop-store 提 `themes/<id>/`，见 [THEMES.md](docs/THEMES.md)。/ **Themes in the store**: Settings → Store has a Themes category with previews; Install downloads the theme, checks its SHA-256 against the signed list and installs it for the current user (no administrator rights); installed themes show Use / In use. To share one, send `themes/<id>/` to nekodrop-store, see THEMES.md.
- **Quick Share 可以收文字和链接了**（[#323](https://github.com/zheznanohana/nekodrop/pull/323)，感谢 @charleszhang309）：安卓分享过来的文字或网址保存成「Quick Share text.txt / Quick Share link.txt」，不会自动打开链接；文件和文字混在一起发也能收。/ **Quick Share receives text and links** (#323, thanks @charleszhang309): shared text or URLs are saved as "Quick Share text.txt / link.txt" and never opened automatically; mixed file + text offers work too.

**修复 / Fixes**
- **收文件请求的通知写错协议**：LocalSend、华为、小米、互传联盟和第三方模块发来的请求，通知都写成「想通过 Quick Share 发送文件」；现在写的是请求实际走的协议。/ **The request notification named the wrong protocol**: requests over LocalSend, Huawei Share, Xiaomi Share, Android Share or a module all said "via Quick Share"; they now name the protocol they came in on.
- **Wi-Fi 窗口**：开关一个网络的「自动连接」时，其他开关不再跟着闪一下（以前每次刷新都重建整个列表，打开的密码框也会被清空）；已连接的那一行「自动连接」和开关与其他行对齐。/ **Wi-Fi window**: toggling one network's Auto switch no longer makes every switch flash (each refresh rebuilt the whole list and reset an open password box); the connected row's Auto column lines up with the others.
- **接收时托盘不再每秒重画十次**：进度事件最多每秒更新一次托盘提示，状态变化（等待、接收中、空闲）仍然立刻显示。/ **The tray no longer redraws ten times a second while receiving**: progress updates its tooltip at most once a second; state changes still show at once.
- **导入通讯录时美国、加拿大号码匹配不上**（[#314](https://github.com/zheznanohana/nekodrop/pull/314)，感谢 @charleszhang309）：10 位本地号码补上 `+1`，`tel:` 链接里的分机号不再算进号码。/ **US and Canadian numbers in imported contacts did not match** (#314, thanks @charleszhang309): 10-digit local numbers get `+1`, and `tel:` extensions are no longer part of the number.
- **收到的文件名统一清理**（#323）：LocalSend、小米互传、互传联盟收到的文件名用同一套规则，去掉 Windows 不允许的字符和 `CON`、`AUX` 这类设备名，过长时保留扩展名；LocalSend 同一个文件不会被两个上传同时写。/ **Received file names are cleaned the same way** (#323) across LocalSend, Xiaomi Share and Android Share: characters Windows refuses and device names like `CON` / `AUX` are replaced, long names keep their extension, and one LocalSend file has a single writer.
- **安装程序对没适配的 Intel Wi-Fi 7 网卡说明更准确**（[#321](https://github.com/zheznanohana/nekodrop/issues/321)）：不再说「没有 Wi-Fi 7 驱动」，而是说明目前只适配了 BE200 / BE201。/ **The installer explains unported Intel Wi-Fi 7 cards accurately** (#321): instead of "no Wi-Fi 7 driver", it says only the BE200 / BE201 are ported so far.

**界面文案 / Wording**
- 说整个程序的地方改说 nekodrop 或「附近的设备」：更新提示「nekodrop 会重启一会儿」、设备名称说明、主窗口和发送列表的查找提示、接收按钮的提示「接收」；只和 Apple 设备有关的地方仍写 AirDrop。「同时上网和 AirDrop」中英文统一。访达风格窗口左上角按钮的提示可以翻译了。/ Where the text means the whole app it now says nekodrop or "nearby devices" (update prompt, device-name hint, the looking lines, the receive button's tooltip); Apple-only places keep AirDrop. The Concurrent mode has one name in both languages, and the Finder window's traffic-light tooltips are translatable.

## v2.7.6 (Stable / 稳定版)

> 新的稳定版，替代 `v2.7.1`，包含 `v2.7.2`–`v2.7.6` 的全部改动；从 2.7.1 升级请一并看下面 2.7.4、2.7.3、2.7.2 的说明。/ New **Stable**, superseding `v2.7.1`, with everything from `v2.7.2`–`v2.7.6`; coming from 2.7.1, also read the 2.7.4, 2.7.3 and 2.7.2 notes below.

（2.7.5 被 2.7.5-beta-1 占用，跳过。/ 2.7.5 is taken by 2.7.5-beta-1 and skipped.）

**新语言 / New languages**
- **俄语和乌克兰语**：界面和安装程序都支持，按 Windows 语言自动选择，也可以在「设置 → 常规」里切换。/ **Russian and Ukrainian** in the app and the installer, picked from Windows' language or chosen in Settings → General.

**第三方模块更安全 / Safer third-party modules**
- **第三方模块运行在 Windows 沙盒（AppContainer）里**：只能写自己的数据文件夹、保存目录（申请了收文件时）和你在它设置里选的文件夹；网络按权限给，新增「访问互联网」权限，不申请就只有本地网络。沙盒建不起来时模块不运行。nekodrop 自带的功能不受影响。/ **Third-party modules run in a Windows sandbox (AppContainer)**: they can write only their own data folder, the save folder (if they receive files) and folders you pick in their settings; network follows their permissions, with a new "internet" permission. A module whose sandbox cannot be made does not run. nekodrop's own features are unaffected.
- 模块的设置按模块分文件保存，新增「密码」类设置项，用 Windows 加密保存（2.7.4 存在 settings.json 里的值会自动迁移）。/ Module settings are kept per module; a new "secret" type is stored encrypted by Windows (values 2.7.4 kept in settings.json move over by themselves).
- 商店目录信任两把签名密钥（一把离线备用），以后可以换密钥而不影响旧版本。/ The store list trusts two signing keys (one kept offline), so the key can be replaced without stranding older versions.

**修复 / Fixes**
- **AX210 等 Intel 网卡：发送卡死时自动重启 radio**（[#286](https://github.com/zheznanohana/nekodrop/issues/286)，感谢 @hq999999 的日志）：iPhone 出现后固件停止回报发送完成，之后一帧都发不出去，iPhone 能看到却连不上，只能手动切信道。现在有 32 帧以上等不到发送完成、15 秒没有进展时自动重启 radio（两分钟内最多一次）。/ **Intel cards (AX210): restart the radio when sending stalls** (#286, thanks @hq999999 for the logs): the firmware stopped reporting TX status once an iPhone appeared, so the phone was seen but could not connect until the channel was changed by hand. The service now restarts the radio when 32+ frames wait 15 s with no progress (at most every two minutes).
- **Windows 打开「在标题栏显示强调色」时标题栏按钮看不清**（[#298](https://github.com/zheznanohana/nekodrop/issues/298)，感谢 @Nsyt1）：这种情况下窗口改用实色背景。/ **Title-bar buttons unreadable with "Show accent colour on title bars"** (#298, thanks @Nsyt1): such windows now use the solid backdrop.
- **从 Mac 导入 AirDrop 证书终于能用了**（[#247](https://github.com/zheznanohana/nekodrop/pull/247)，感谢 @Zhanyuanium）：支持 airdrop-keychain-extractor 导出的传统加密 `key.pem`，一个窗口里选文件夹、输密码、可选导入通讯录，出错时说明原因，失败不会删掉原来的身份。/ **Importing a Mac's AirDrop identity works** (#247, thanks @Zhanyuanium): traditional encrypted `key.pem` from airdrop-keychain-extractor, one window for folder, passphrase and optional contacts, clear errors, and a failed import keeps the old identity.
- **Apple ID 登录可以干净地取消**，折行的 vCard（用 Tab 续行）也能正确导入（[#313](https://github.com/zheznanohana/nekodrop/pull/313)，感谢 @charleszhang309）。/ **Apple ID sign-in cancels cleanly**, and tab-folded vCard lines import correctly (#313, thanks @charleszhang309).

**内部 / Internal**
- 所有协议（含小米互传和第三方模块）走同一套路由；App.cs 和 Supervisor.cs 按职责拆成多个文件（只搬代码，不改逻辑）；模块名单由自测统一核对。所有网卡的启动命令行与 2.7.3 逐字节一致。/ One routing for every protocol (Xiaomi Share and third-party modules included); App.cs and Supervisor.cs split by responsibility (moves only); module names checked in one place. Every card's radio command line is byte-identical to 2.7.3.

俄语和乌克兰语译文由 AI 翻译，欢迎母语用户在 [Crowdin](https://crowdin.com/project/nekodrop) 上改进。/ The Russian and Ukrainian texts are machine-translated; native speakers are welcome to improve them on Crowdin.

## v2.7.4 (Preview / 预览版)

这一版把 Beta（模块化、插件商店）和 Alpha（后端重做）合进了预览版。/ This preview brings the beta (modules, plugin store) and the alpha (backend rework) into the preview line.

**模块和插件商店 / Modules and the plugin store**
- **只有一个安装包**：安装时不再选模块，也不再联网下载。全新安装只开 AirDrop，其他功能（Quick Share、华为互传、小米互传、LocalSend、互传联盟、中继、Clash TUN、主题、拖拽浮窗、访达风格窗口、列表 / 网格视图）在 设置 → 插件 里一键打开。**升级不会少任何功能**：从 2.7.3 及更早版本升级，原有功能全部保留并打开；从 2.7.5-beta-1 升级，原来开着的照旧开着。/ **One setup**: no module page and no downloads during setup. A new install turns on only AirDrop; everything else is one click away in Settings → Plugins. **An update never takes anything away**: from 2.7.3 or earlier everything stays on; from 2.7.5-beta-1 what was on stays on.
- **设置里新开「商店」页**：官方商店里的模块都经过维护者审核，目录带签名，镜像改不了；也可以添加别人的模块仓库（`owner/repo`）或从文件安装，这些标「未审核」。/ **A new Store page in Settings**: modules in the official store are reviewed by the maintainer and the list is signed, so a mirror cannot alter it; you can also add someone's module repository or install from a file, marked "not reviewed".
- **自带模块和第三方模块用同一个 `plugin.json` 格式**。第三方模块要声明权限（收发文件、本地网络端口、通知、打开链接、剪贴板），nekodrop 强制执行，安装前逐项告诉你。模块可以在 `plugin.json` 里声明自己的设置，协议类模块会和 Quick Share、LocalSend 一起出现在「互传与中继」页。/ **One `plugin.json` format for nekodrop's own modules and third-party ones**. Third-party modules declare permissions (send/receive files, local ports, notifications, links, clipboard), which nekodrop enforces and shows before installing. A module can declare its own settings; protocol modules show on the Sharing & relay page beside Quick Share and LocalSend.
- **模块制作指南**（中文 / English）：[docs/MODULE-GUIDE.md](docs/MODULE-GUIDE.md)。上架商店有三种方式：给商店仓库提源码 PR、提一条映射到自己仓库的 PR，或在 App 里点「上传到商店…」。/ **Module guide** (Chinese / English): docs/MODULE-GUIDE.md. Three ways into the store: a pull request with the source, one with a mapping to your own repository, or **Submit to the store…** in the app.

**后端 / Backend**
- **服务端按厂商统一 radio 后端**（Intel / 联发科 / 瑞昱），每种芯片的特殊处理集中在各自的芯片模块里，只加载本机网卡厂商的后端。所有网卡的启动命令行和 2.7.3 逐字节一致（67,628 行对比）。/ **One radio backend per vendor in the service** (Intel / MediaTek / Realtek), each chip's quirks in its own chip module; only the vendor of this PC's card is loaded. Every card's radio command line is byte-identical to 2.7.3 (67,628 lines compared).
- **客户端协议按需加载**：MTA、LocalSend、Quick Share、华为互传打开时才创建、关掉就释放，没开的协议不占蓝牙、端口和 Python 进程；启动时检测本机能不能跑某个协议（低功耗蓝牙、自带 Python），跑不了的跳过。/ **Protocols load on demand in the client**: MTA, LocalSend, Quick Share and Huawei Share are created when turned on and released when turned off, so a protocol that is off holds no Bluetooth, socket or Python worker; protocols this PC cannot run are skipped.

**修复 / Fixes**
- **小米互传的局域网自动发现又能用了**（[#310](https://github.com/zheznanohana/nekodrop/issues/310)，感谢 @sola97 定位并验证）：IPNetwork2 5.x 改了类型名，mDNS 库启动时找不到 `System.Net.IPNetwork`，发现功能每 6 秒报一次 `TypeInitializationException`。依赖换回 IPNetwork2 2.6.618（NuGet 无已知漏洞），自测会直接检查 mDNS 能否启动。稳定版 2.7.1 也有这个问题。/ **Xiaomi Share LAN discovery works again** (#310, thanks @sola97 for finding and verifying it): IPNetwork2 5.x renamed its type, so the mDNS library failed every 6 s with `TypeInitializationException`. Back to IPNetwork2 2.6.618 (no known vulnerability on NuGet); a self-test now checks that mDNS can start. Stable 2.7.1 has the same problem.
- **预览版检查更新不再因为发布说明里的控制字符失败**（[#305](https://github.com/zheznanohana/nekodrop/pull/305)，感谢 @GGBond-cer）：`releases.atom` 里混进 `0x0C` 时 XML 解析会失败，现在先去掉这些字符，再不行就从 Releases 页面读最新版本。/ **Preview update checks survive control characters in release notes** (#305, thanks @GGBond-cer): the atom feed is cleaned before parsing, with the Releases page as a last fallback.

以上改动经过编译、全部客户端 / 服务端自测、安装脚本自测和 CI，**没有在真机上验证**。如果升级后哪个功能不见了或不正常，请开 issue 并附诊断报告。/ These changes passed builds, every client and service self-test, the installer self-test and CI; **they are not verified on hardware**. If anything is missing or broken after updating, please open an issue with a diagnostic report.

## v2.7.3 (Preview / 预览版)

- **Clash Verge Rev 服务模式下自动绑定 nekodrop 出站网卡**（[#301](https://github.com/zheznanohana/nekodrop/issues/301)，感谢 @AHin16 的排查和补丁思路）：Clash Verge 以服务模式（`clash_verge_service`）运行时，核心是 SYSTEM 进程，普通用户看不到 `C:\ProgramData\clash-verge-service` 下的核心文件，联动程序因此丢弃了从服务注册信息推导出的核心路径，一直停在 `waiting`，TUN 模式下 `interface-name` 没被设成 `nekodrop`。现在命名管道连接仍可使用这个路径，并照旧校验管道服务端进程是该服务启动的核心；TCP 控制器的路径要求不变。只经过编译，未在真机上复测。/ **Clash Verge Rev in service mode: bind the outbound interface to nekodrop again** (#301, thanks @AHin16 for the analysis and the fix idea): with `clash_verge_service`, the core runs as SYSTEM and a standard user cannot see its file under `C:\ProgramData\clash-verge-service`, so the link discarded the core path derived from the registered service and stayed `waiting`. The named-pipe connection now uses that path and still verifies that the pipe server is the core started by that service; the TCP controller path is unchanged. Compiled only, not retested on hardware.

## v2.7.2 (Preview / 预览版)

- **MT7921 / MT7922：睡眠唤醒后网卡「卡死」时尝试自救**（[#66](https://github.com/zheznanohana/nekodrop/issues/66)，感谢 @RF8xRF8 的日志）：Windows 在 radio 启动到一半时进入睡眠，醒来后网卡停在 Wi-Fi 子系统被复位、所有权握手不响应的状态（`timeout waiting for driver own (LPCTL=0x00000004 WFSYS_RST=0x00000000)`），之后每次启动都失败，交还给厂商驱动也报错误代码 10。现在握手超时时会先解除子系统复位，再按上游驱动的顺序（先交给固件、再收回）重试一次；正常启动流程不变。/ **MT7921 / MT7922: try to recover a card left stuck after sleep** (#66, thanks @RF8xRF8 for the logs): when Windows slept in the middle of a radio start, the card woke with its Wi-Fi subsystem held in reset and the ownership handshake unanswered, so every later start failed and the vendor driver reported code 10. When the handshake times out, the radio now releases the subsystem reset and retries once in the upstream order (hand ownership to the firmware, then take it back). The normal start path is unchanged.

这项改动只经过编译、自测和 CI，未在真机上验证（只在原本就会失败的路径上生效）。/ This change passed builds, self-tests and CI only and is not verified on hardware (it only runs on a path that would otherwise fail).

## v2.7.1 (Stable / 稳定版)

- **小米互传（实验性，默认关闭）**（[#297](https://github.com/zheznanohana/nekodrop/pull/297)，感谢 @cute-aaa，对应 [#146](https://github.com/zheznanohana/nekodrop/issues/146)）：在 设置 → 互传与中继 里打开。
  - **小米澎湃 OS 互传支持原生电脑 → 手机发送**：首次在 NekoDrop 扫码登录小米账号一次后，通过 mDNS、KCP、同账号 Lyra 认证和 MiShare `FileSendProtocol` 直接发送，不再需要逐次二维码、ADB 或小米电脑管家。已在 Xiaomi 12S Ultra 与 17 Pro Max 真机验证，关闭官方 `MiPcContinuity` 后仍可发送，手机文件与电脑 SHA-256 一致。手机 → 电脑的免二维码原生接收仍受澎湃 OS Wi-Fi Direct 要求限制，现有扫码接收继续保留。/ **Native PC → phone Xiaomi HyperOS transfers**: after a one-time Xiaomi account QR sign-in, NekoDrop now sends directly through mDNS, KCP, same-account Lyra authentication and MiShare `FileSendProtocol`, without per-transfer QR codes, ADB or Xiaomi PC Manager. Verified with Xiaomi 12S Ultra and 17 Pro Max while `MiPcContinuity` was stopped and the phone file matched the PC SHA-256. Dependency-free phone → PC receive remains limited by HyperOS's Wi-Fi Direct requirement; QR receive remains available.
  - **小米互传稳定性改进**：修复 mDNS `TXT` 字段混入导致设备偶尔找不到、错误使用 mDNS 的 5353 端口而不是设备实际 Lyra 端口的问题；只在设备变化时刷新列表，防止界面重复抖动。发送端加入安全的一次连接重试、可中断的 KCP 等待和 120 秒无进展超时，并移除每个 UDP 包同步写日志的热路径开销；连续发送已在本机真机环境重复验证。/ **Xiaomi Share reliability improvements**: fixed intermittent discovery failures caused by mixing non-`AppData` TXT fields and by using mDNS port 5353 instead of the advertised Lyra port. Peer events now update only when a device changes. Sending adds one safe pre-transfer connection retry, cancellable KCP waits, and a 120-second no-progress timeout; per-packet synchronous logging was removed from the hot path. Repeated real-device sends were verified.
  - 手机 → 电脑：扫码接收，接收端校验大小和 MD5 后才保存文件。/ Phone → PC: QR receive; files are saved only after their size and MD5 check out.
  - 合并时的调整：小米账号移到 设置 →「账号」（原「Apple ID」页，改名为「账号」）；配对二维码不再自动读取 Windows 里保存的 Wi-Fi 密码，需要时自己填。/ Changed while merging: the Xiaomi account moved to Settings → Accounts (the Apple ID tab, renamed); the pairing QR no longer reads the saved Wi-Fi password from Windows, type it in when needed.
- **RTL8922AE：发送时打包 A-MSDU**（[#278](https://github.com/zheznanohana/nekodrop/pull/278)，感谢 @dddd-zdf）：对端在 Block Ack 协商里接受 A-MSDU 时，排队的 AirDrop 数据会两个一组打进一个 MPDU。@xiaohei2333 在 [#265](https://github.com/zheznanohana/nekodrop/issues/265) 的 1 GiB 对照：电脑 → iPhone 从 10.7 / 9.7 MB/s 提到 11.7 / 12.2 MB/s。只影响 RTL8922AE。/ **RTL8922AE: transmit A-MSDU** (#278, thanks @dddd-zdf): when the peer accepts A-MSDU in the Block Ack agreement, queued AirDrop data is packed two to an MPDU. @xiaohei2333's 1 GiB A/B in #265: PC → iPhone went from 10.7 / 9.7 to 11.7 / 12.2 MB/s. RTL8922AE only.
- **「完全模仿访达」保持默认关闭**：截图自测会临时打开它来画窗口，访达窗口关闭时又把设置存了下来，导致在跑过截图自测的电脑上它被意外打开。现在截图自测不会保存任何设置。/ **"Completely like Finder" stays off by default**: the snapshot self-test turned it on to draw the window and the window saved settings on close, so it could end up on. Snapshots no longer save settings.

小米互传由贡献者在 Xiaomi 12S Ultra、17 Pro Max 上实测；RTL8922AE 改动由 @xiaohei2333 实测；其余改动只经过编译、自测和 CI。/ Xiaomi Share was tested by its contributor on a Xiaomi 12S Ultra and 17 Pro Max, and the RTL8922AE change by @xiaohei2333; the rest passed builds, self-tests and CI only.

## v2.6.11 (Stable / 稳定版)

- **安全性提升**：整体加固客户端、后台服务、安装脚本、诊断日志脱敏与无线传输的安全性；「收到纯文本时自动复制到剪贴板」改为可在「设置 → 网络与接收」中手动开启的选项（默认关闭）。/ **Security improvements**: general security hardening across the client, background service, installer scripts, diagnostic log redaction, and radio/transfer handling; automatic clipboard copying for received text is now an opt-in setting in Settings → Network & receive (off by default).

## v2.6.10 (Preview / 预览版)

- **Theme Pack v2 通用化主题引擎（内置主题统一 + ZIP 美术资源包 + 白名单 `styles.xaml` + 拖入即装）**：
  - 全部 9 套内置外观（跟随系统、多彩、海蓝、靛蓝、青绿、玫瑰、墨色漫画、美漫以及新增的 **仿 macOS · Glass**）全部走同一套 `.nekotheme` 接口（`app/client/Themes/*.nekotheme` + 可选 `*.styles.xaml`），彻底移除窗口代码里的硬编码主题判断。
  - `.nekotheme` 同时支持**单 JSON 文件**与 **ZIP 主题包**（最大 16 MB），包内可携带 `theme.json`、自定义美术资源 `assets/`（替换窗口背景、雷达叠层、品牌图标、本机中心图标以及各类型设备图标 `phone`/`tablet`/`laptop`/`desktop`）、自定义字体 `fonts/`（`.ttf`/`.otf`）和受严格 XML AST 白名单沙箱保护的 `styles.xaml`（可完整重写按钮、开关、卡片、选项卡、下拉框、右键菜单、托盘菜单 `TrayMenuPanel`/`TrayMenuItem` 等任意控件模板）。
  - 支持窗口级 `chrome` 配置（全局 `macos` 红黄绿三键标题栏与居中标题、`mica`/`acrylic` 毛玻璃/`tabbed`/`solid` 背景材质、`round`/`roundSmall`/`square` 窗口圆角）及全参数化控件几何 `geometry`。
  - 直接将 `.nekotheme` 文件拖入「设置 → 常规」（立即安装生效）或主面板 / 访达窗口（确认后安装），也可通过「导入主题…」「主题目录」「移除主题」管理；仓库内同步提供升级版 `create-theme` 主题适配 skill（`.agents/skills/create-theme/`）及 `--validate-theme` / `--snapshot --theme` 离线校验和截图预览（见 [docs/THEMES.md](docs/THEMES.md)）。
  - / **Theme Pack v2 engine (unified built-in themes + ZIP art packs + sandboxed `styles.xaml` + drag-to-install)**: all 9 built-in themes (including the new **macOS Glass** theme) and custom themes share one `.nekotheme` pipeline (single JSON or ZIP archive with `theme.json`, `assets/` for custom backgrounds/brand/hub/per-device art, `fonts/`, and XML-AST-sandboxed `styles.xaml` that can redesign any control or menu including `TrayMenuPanel`/`TrayMenuItem`). Supports window `chrome` (`macos` traffic lights, Acrylic/Mica/Tabbed/Solid backdrop, round/square corners), parametric `geometry`, drag-to-install in Settings/Main/Finder, the `create-theme` skill, `--validate-theme`, and `--snapshot --theme` (see [docs/THEMES.md](docs/THEMES.md)).
- **清空传输历史改用应用内确认卡**（[#294](https://github.com/zheznanohana/nekodrop/pull/294)，感谢 @GGBond-cer）：替换掉旧的 Win32 系统弹窗，确认卡跟随所有内置与自定义主题，取消按钮保持默认避免误删。/ **Clear-history confirmation now uses an in-app card** (#294, thanks @GGBond-cer): replaces the Win32 message box, follows all built-in and custom themes, and keeps Cancel as the default button.
- **GitHub API 限流时自动更新仍可校验 SHA-256**（[#291](https://github.com/zheznanohana/nekodrop/pull/291)，感谢 @GGBond-cer）：匿名 API 配额用尽后，网页回退路径改为从 `/releases/expanded_assets/<tag>` 读取安装包摘要，避免镜像源因拿不到 SHA-256 而无法下载。/ **Updates still verify SHA-256 when the GitHub API is rate-limited** (#291, thanks @GGBond-cer): when the 60/hr anonymous quota runs out, the web fallback now reads the installer digest from `/releases/expanded_assets/<tag>` so automatic downloads and mirrors continue to work.
- **安装与诊断报告处理冲突的 Windows 防火墙拦截规则**（[#277](https://github.com/zheznanohana/nekodrop/issues/277)，感谢 @Hiliangaling 定位根因）：以前在 Windows 防火墙弹窗里误点取消会留下针对 `python.exe` 的 `Block` 规则，优先级高于端口放行规则，导致 IPv6 mDNS 回环被静默丢弃、出现「电脑能搜到手机但手机搜不到电脑」。现在安装/修复流程会自动清理指向 nekodrop 可执行文件的 `Block` 规则并补上本地链路/局域网程序放行规则；诊断报告也会直接检出并提示此类拦截规则。/ **Installer and diagnostics handle conflicting Windows Firewall block rules** (#277, thanks @Hiliangaling for finding the root cause): dismissing a Windows Firewall prompt could leave an explicit `Block` rule for `python.exe` that overrode port-based `Allow` rules and silently broke IPv6 mDNS loopback discovery. Setup now removes conflicting `Block` rules targeting nekodrop executables and adds a link-local/subnet rule for the engine, and diagnostic reports now flag any remaining `Block` rules.
- **诊断报告正确显示 MediaTek 发送统计**（[#293](https://github.com/zheznanohana/nekodrop/pull/293)，关联 [#292](https://github.com/zheznanohana/nekodrop/issues/292)，感谢 @GGBond-cer）：Bring-up 表的 `Transmitting` 行现在能识别 `mtkradio` 的 `tx: N acked, M failed` 输出。/ **Diagnostic reports now show MediaTek radio TX counters** (#293, refs #292, thanks @GGBond-cer): the Bring-up table's `Transmitting` row now parses `mtkradio`'s `tx: N acked, M failed` statistics.
- **FAQ 补充管理员权限拖放与访达重复设备说明**（[#290](https://github.com/zheznanohana/nekodrop/pull/290)，感谢 @sh17632）。/ **FAQ additions for elevated drag-and-drop (UIPI) and temporary duplicate Finder entries** (#290, thanks @sh17632).

以上改动只经过编译、自测、UI 截图检查和 CI，未在真机上验证。/ These changes passed builds, self-tests, UI snapshot checks and CI only; not verified on hardware.

## v2.6.9 (Preview / 预览版)

- **「完全模仿访达」窗口（默认关闭）**（[#288](https://github.com/zheznanohana/nekodrop/pull/288)，感谢 @sh17632）：设置 → 常规 里打开后，nekodrop 的各个入口（托盘、快捷方式、资源管理器「用 nekodrop 发送」、全局快捷键、有人发来文件时）都改为打开一个访达风格的隔空投送窗口：设备按网格排列，把文件拖到设备上直接发送，标题栏小三角可以添加或清空要发的文件，收到请求时在设备下方直接「接受 / 拒绝」。窗口会记住位置和大小；这个模式下不显示屏幕边上的拖放胶囊。以管理员身份运行 nekodrop 时，Windows 会屏蔽从资源管理器拖进来的文件，设置里会提示。还在打磨中（见 [#287](https://github.com/zheznanohana/nekodrop/issues/287)）。合并时顺带修了：关掉这个窗口后不再一直搜索附近设备，拖放日志里不再记录设备名。/ **"Completely like Finder" window (off by default)** (#288, thanks @sh17632): turned on in Settings → General, every way into nekodrop (tray, shortcut, Explorer's Send with nekodrop, the global hotkey, an incoming request) opens one Finder-style AirDrop window instead of the panel: devices in a grid, files dropped on a device are sent straight away, the triangle by the title adds or clears staged files, and incoming requests get Accept / Decline under the device. The window remembers its place and size, and the edge drop capsule stays hidden in this mode. When nekodrop runs as administrator, Windows blocks drags from Explorer, and Settings says so. Still being polished (#287). Fixed while merging: looking for devices now stops after the window closes, and the drag log no longer records device names.
- **托盘图标显示接收状态**（[#285](https://github.com/zheznanohana/nekodrop/pull/285)，感谢 @puppywang）：有人发文件等你确认时托盘图标变成琥珀色猫头加感叹号，正在接收时变成青绿色猫头加下箭头，鼠标悬停能看到接收进度（单个传输且知道总大小时显示百分比）；结束后恢复原来的图标。单色托盘图标模式下用镂空符号区分。/ **The tray icon shows incoming transfers** (#285, thanks @puppywang): an amber cat with an exclamation mark while a request waits for you, a teal cat with a down arrow while receiving, and the tooltip shows the progress (a percentage for a single transfer of known size); the usual icon comes back afterwards. The monochrome tray icon uses cut-out symbols instead.

以上改动只经过编译、自测和 CI，未在真机上验证。/ These changes passed builds, self-tests and CI only; not verified on hardware.

## v2.6.8 (Preview / 预览版)

- **MT7921/MT7922：停止时不再打断正在进行的 Wi-Fi 扫描**（[#284](https://github.com/zheznanohana/nekodrop/issues/284)、[#66](https://github.com/zheznanohana/nekodrop/issues/66)，感谢 @AdisonLin、@RF8xRF8 的日志）：两份日志里，无线都是在后台扫描切信道的途中被停掉（连接 Wi-Fi 或手动断开），随后做了 WFSYS 复位；此后每次启动都收不到任何帧，#284 里连 Windows 自带驱动也连不上网。现在停止 MediaTek 无线前会先等正在进行的扫描结束（最多 15 秒）再关。只经过编译和自测，未在真机上验证；已经处于这种状态的网卡可能需要彻底断电一次才能恢复。/ **MT7921/MT7922: stopping no longer cuts a Wi-Fi scan in half** (#284, #66, thanks @AdisonLin and @RF8xRF8 for the logs): in both logs the radio was stopped (joining Wi-Fi, or a manual disconnect) while the background scan was switching channels, then WFSYS was reset; after that every start received no frames at all, and in #284 even Windows' own driver could not connect. The service now waits for a running scan to finish (up to 15 s) before closing a MediaTek radio. Build and self-tests only; not verified on hardware. A card already in that state may need a full power-off to recover.
- **RTL8922AE CV2 能正常启动了**（[#255](https://github.com/zheznanohana/nekodrop/issues/255)，感谢 @dddd-zdf 的修复、@1000thSummer 的测试）：关闭 PCIe ASPM / L1SS / CLKREQ，按 BE 芯片的流程做 NCTL 预初始化和 CV2 的 SER 初始化，HWSI / NCTL 轮询更稳，失败时日志会指出是哪一步、哪条射频通路。@1000thSummer 在 CV2 上、@dddd-zdf 在 CV1 上实测可用。只影响 RTL8922AE。/ **RTL8922AE CV2 now starts** (#255, thanks @dddd-zdf for the fix and @1000thSummer for testing): PCIe ASPM / L1SS / CLKREQ are disabled, NCTL pre-init follows the BE flow with CV2 SER init, HWSI / NCTL polling is sturdier, and failures name the step and RF path. Tested on a CV2 by @1000thSummer and on a CV1 by @dddd-zdf. Only the RTL8922AE is affected.
- **再点一次当前模式不再重启无线**（[#227](https://github.com/zheznanohana/nekodrop/pull/227)，感谢 @sh17632）：本来就是「并发」又点「并发」时，以前会把网卡还给 Windows、Wi-Fi 断十几秒；现在无线正常工作时什么也不做。无线出错、按需模式已还卡等情况下再点，仍然会重新启动。/ **Picking the current mode again no longer restarts the radio** (#227, thanks @sh17632): it used to hand the card back to Windows and drop Wi-Fi for a dozen seconds; now nothing happens while the radio is working in that mode. Clicking it still restarts a failed radio or one that On demand gave back.
- **停止寻找后设备列表保留，显示「等待中…」**（[#252](https://github.com/zheznanohana/nekodrop/pull/252)，感谢 @sh17632）：重新打开面板时不再先闪成空列表。/ **The device list stays, marked "Waiting…", when looking stops** (#252, thanks @sh17632), so reopening the panel no longer flashes an empty list.
- **改「此电脑」的图标后，雷达中心立即更新**（[#205](https://github.com/zheznanohana/nekodrop/issues/205)）：以前要关掉主面板再打开才会变。漫画主题下雷达中心固定显示猫，不受这个设置影响。/ **Changing This PC's icon updates the radar centre right away** (#205); it used to need the panel reopened. The Manga themes always show the cat there.
- **诊断报告少漏一种 Wi-Fi 名称**：服务日志里「preferring the last used …」这类行里的网络名之前没被脱敏，现在会替换掉。/ **Diagnostic reports hide one more kind of Wi-Fi name**: network names in lines such as "preferring the last used …" were not redacted before.
- **界面翻译接入 Crowdin**（[#259](https://github.com/zheznanohana/nekodrop/issues/259)，感谢 @Benson5650 的建议）：繁体中文、日语、韩语、法语、西班牙语可以在 [crowdin.com/project/nekodrop](https://crowdin.com/project/nekodrop) 上直接校对和改译。新文案仍由 AI 先补齐，上传后标为待审核，社群审核通过的译法优先；每天同步一次回仓库。/ **UI translations are on Crowdin** (#259, thanks @Benson5650 for the idea): Traditional Chinese, Japanese, Korean, French and Spanish can be reviewed and improved at [crowdin.com/project/nekodrop](https://crowdin.com/project/nekodrop). New strings are still filled in by AI and uploaded unapproved, approved community wording wins, and changes come back to the repository daily.

除 RTL8922AE 外，以上改动只经过编译、自测和 CI，未在真机上验证。/ Apart from the RTL8922AE fix, these changes passed builds, self-tests and CI only; not verified on hardware.

## v2.6.7 (Preview / 预览版)

- **点托盘图标再次打开主面板时不再崩溃**（[#272](https://github.com/zheznanohana/nekodrop/issues/272)，感谢 @cmhaoso 报告、@GGBond-cer 修复 [#273](https://github.com/zheznanohana/nekodrop/pull/273)）：关闭面板到托盘后再点图标，偶尔会弹出 .NET 异常「VisualTarget 的根 Visual 不能具有父级」，托盘图标也跟着没了。现在面板窗口失效时会自动重建，托盘点击里的异常只记日志、不再让程序崩溃。新增离线自测，原问题未能在本地完全复现，未在报告者机器上验证。/ **Opening the panel again from the tray no longer crashes** (#272, thanks @cmhaoso for the report and @GGBond-cer for the fix in #273): after closing the panel to the tray, a click could throw "the root Visual of a VisualTarget cannot have a parent" and take the tray app down. A panel window that lost its HwndSource is now rebuilt, and a failing tray click is logged instead of crashing. New offline self-test; the exact crash was not reproduced locally.
- **更新可以从镜像下载**（[#274](https://github.com/zheznanohana/nekodrop/pull/274)，感谢 @GGBond-cer）：「设置 → 关于与更新」新增「更新下载源」：自动（默认，先 GitHub，下载失败再依次试 gh-proxy.com、ghfast.top 两个公共镜像）/ 官方源 / 镜像源 1 / 镜像源 2。镜像只负责传文件，安装前仍按 GitHub 发布的 SHA-256 校验，镜像换不掉安装包；不想让第三方镜像看到你的 IP，选「官方源」即可。/ **Updates can come from a mirror** (#274, thanks @GGBond-cer): Settings → About & updates has a download source: Automatic (default: GitHub, then the public mirrors gh-proxy.com and ghfast.top if that fails), GitHub only, Mirror 1 or Mirror 2. Mirrors only carry the bytes; the installer is still checked against the SHA-256 GitHub publishes. Choose GitHub only to keep third-party mirrors out entirely.
- **从浏览器拖网页图片会发送图片本身**（[#275](https://github.com/zheznanohana/nekodrop/pull/275)，感谢 @Benson5650）：从 Edge / Chrome 把图片拖到悬浮窗、主面板、发送窗口或雷达上时，直接取浏览器已缓存的图片（不再额外联网下载），而不是只发图片链接；拖网址仍按链接发送。四个拖放入口改用同一套解析。/ **Dragging a web image from a browser sends the image** (#275, thanks @Benson5650): images dragged from Edge / Chrome onto the drop window, panel, send window or radar are taken from the browser's cache (no extra download) instead of being sent as a link; dragged URLs still go as links. All four drop targets share one parser.
- **粘贴发送**（[#276](https://github.com/zheznanohana/nekodrop/pull/276)，感谢 @Benson5650）：主面板和发送窗口新增「粘贴」按钮，也可以按 Ctrl+V（悬浮窗暂存时同样可用），能粘贴复制的文件、截图 / 复制的图片、单个网址（按链接发送）或一段文字（存成 .txt）。只在你点按钮或按 Ctrl+V 时读取剪贴板，不在后台监听。/ **Paste to send** (#276, thanks @Benson5650): a Paste button (or Ctrl+V) on the panel and send window, and Ctrl+V in the drop window's staging area, adds copied files, screenshots / copied images, a single URL (sent as a link) or text (saved as .txt). The clipboard is read only when you paste.

以上改动只经过编译、自测和 CI，未在真机上验证。/ These changes passed builds, self-tests and CI only; not verified on hardware.

## v2.6.6 (Stable / 稳定版)

- **Intel AX201 SoF/HR2（`8086:7AF0`，子系统 `00748086`）自动使用 149 信道 20 MHz**（[#230](https://github.com/zheznanohana/nekodrop/pull/230) 的后续，感谢 @ZyphrZero）：以前要手动改 `service.json` 才能打开，不开时这款网卡在默认的 149 / 80 MHz 下发送会停住。现在识别到这款网卡就自动启用，只影响它在 149 信道时的带宽；想对照 80 MHz 可以在 `service.json` 里设 `"Ax201SofChannel149Test20MHz": false`（见 [AX201-SOF.md](docs/AX201-SOF.md#channel-149-20-mhz)）。其他网卡不受影响。只经过自测，这次改动本身未在真机上验证。/ **Intel AX201 SoF/HR2 (`8086:7AF0`, subsystem `00748086`) uses 20 MHz on channel 149 automatically** (follow-up to #230, thanks @ZyphrZero): this used to need a manual `service.json` edit, and without it sending stalled at the default 149 / 80 MHz. It is now on as soon as this card is recognized and only changes its bandwidth on channel 149; set `"Ax201SofChannel149Test20MHz": false` to compare with 80 MHz. No other card is affected. Self-tests only; this change itself is not verified on hardware.

## v2.6.5 (Stable / 稳定版)

- **拖文件时悬浮窗不出来**（#260 的后续修复）：桌面在前台时（例如刚点过桌面上的文件），Windows 会报告「全屏忙碌」，nekodrop 把它当成全屏游戏，就不弹出悬浮窗；现在桌面在前台时照常弹出。同时修正了「安静时段」被误当成全屏、拖动窗口后偶尔一直不弹的问题。已在真机上验证。/ **The drop window did not appear when the desktop was in front** (follow-up to #260): Windows reports "busy" (as for a full-screen app) whenever the desktop has focus, so the window was suppressed. It now shows over the desktop; Quiet Hours is no longer treated as full screen, and a stuck window-move state can no longer hide it for good. Verified on hardware.
- **拖到屏幕边上发送**（[#260](https://github.com/zheznanohana/nekodrop/pull/260)，感谢 @ZyphrZero）：从资源管理器拖文件、或从浏览器拖网页链接时，屏幕边缘会浮出一个小胶囊；拖上去可以直接发给某台设备，或者先放进暂存区，再选几台设备同时发。悬浮窗可以拖到任意位置并记住，也可以置顶。在「设置 → 常规」里可以关掉或换停靠的边（默认开启）。/ **Drag to the screen edge to send** ([#260](https://github.com/zheznanohana/nekodrop/pull/260), thanks @ZyphrZero): while you drag files from Explorer or a link from a browser, a small capsule appears at the screen edge. Drop on a device to send right away, or stage the items and send them to several devices at once. The window can be moved anywhere (the position is remembered) and pinned on top. Turn it off or choose its edge in Settings → General (on by default).
- **默认发送设备**（#260）：在雷达或列表里右键设备即可设为默认（「设置 → 常规」里也能管理），资源管理器右键发送和全局快捷键会直接发给这些设备，不在线的最多等 12 秒，全部成功后窗口自动关闭。五种协议都支持。没设默认设备时行为不变。/ **Default send devices** (#260): right-click a device on the radar or list to make it a default (or manage them in Settings → General). Explorer's Send and the global shortcut then send straight to them, waiting up to 12 s for ones that are offline, and close when all succeed. Works for all five protocols; nothing changes until you pick one.
- **漫画主题统一样式**（[#261](https://github.com/zheznanohana/nekodrop/pull/261)，感谢 @ZyphrZero）：墨色漫画和美漫主题下所有窗口、菜单和控件风格一致；Windows 11 上不再被 Mica 染成桌面壁纸的蓝色；修好了猫头图标右上角的缺口。/ **Consistent Manga themes** (#261, thanks @ZyphrZero): every window, menu and control follows the Ink and Comic themes, Windows 11 Mica no longer tints the paper blue, and the cat mark lost its notch.
- **右键菜单不再出现两个「用 nekodrop 发送」**（[#264](https://github.com/zheznanohana/nekodrop/pull/264)，感谢 @ZyphrZero）：Windows 10 和 Windows 11 经典菜单里只留一项。/ **No more duplicate "Send with nekodrop" in the context menu** (#264, thanks @ZyphrZero) on Windows 10 and the Windows 11 classic menu.
- **安装器在 32 位宿主下调用 64 位 PowerShell 和 pnputil**，构建脚本能找到装在其他盘的 Windows SDK（[#262](https://github.com/zheznanohana/nekodrop/pull/262)，感谢 @ZyphrZero）。/ **The installer runs the 64-bit PowerShell and pnputil from its 32-bit host**, and the build scripts find a Windows SDK on another drive (#262, thanks @ZyphrZero).
- **从睡眠（现代待机）醒来后 iPhone 搜不到电脑**（[#263](https://github.com/zheznanohana/nekodrop/issues/263)，感谢 @Blossom-star）：唤醒后引擎的 mDNS 一直发送失败（WinError 10065），电脑还能发给 iPhone，但 iPhone 看不到电脑。现在连续发送失败时会重新打开 mDNS 连接。只经过离线测试，未在真机上验证。/ **iPhones could not find the PC after it woke from Modern Standby** (#263, thanks @Blossom-star): every mDNS send failed with WinError 10065, so the PC could still send but was never listed. Repeated send failures now reopen the mDNS socket. Offline test only; not verified on hardware.
- **二合一平板模式下，主面板不再被展开的触控任务栏挡住**（[#255](https://github.com/zheznanohana/nekodrop/issues/255)，感谢 @loikuan）。只经过编译，未在真机上验证。/ **The panel keeps clear of the expanded touch taskbar on 2-in-1s in tablet posture** (#255, thanks @loikuan). Build only; not verified on hardware.
- **自己适配网卡的指南**（[#266](https://github.com/zheznanohana/nekodrop/pull/266)，感谢 @Futaoj）：兼容表下面新增快速上手，`add-wifi-card` 指南可以手动照着做，也可以交给 Codex / Claude Code。/ **A guide to adapting your own Wi-Fi card** (#266, thanks @Futaoj): a quick start below the compatibility table and an `add-wifi-card` guide to follow by hand or with Codex / Claude Code.
- **固定 AirDrop 信道后不再被自动回退切走**（[#267](https://github.com/zheznanohana/nekodrop/pull/267)，感谢 @Futaoj）：例如固定在 44 信道时，自动回退不会再把无线切到 149；排队中的自动换信道遇到无线已经重启时会作废。只经过自测，未在真机上验证。/ **A fixed AirDrop channel is no longer overridden by the automatic fallback** (#267, thanks @Futaoj): with channel 44 fixed, the fallback no longer moves the radio to 149, and a queued channel change is dropped if the radio restarted meanwhile. Self-tests only; not verified on hardware.
- **取消 LocalSend 链接上传时会通知接收端**（[#268](https://github.com/zheznanohana/nekodrop/pull/268)，感谢 @Futaoj），接收端不用等到超时才释放会话。/ **Cancelling a LocalSend link upload now tells the receiver** (#268, thanks @Futaoj), so it frees the session instead of waiting for a timeout.
- **PR 也会跑 AirDrop 引擎回归测试**（[#269](https://github.com/zheznanohana/nekodrop/pull/269)，感谢 @Futaoj）。/ **Pull requests now run the AirDrop engine regression tests** (#269, thanks @Futaoj).
- **繁体中文用语按苹果官方译法调整**（[#259](https://github.com/zheznanohana/nekodrop/issues/259)，感谢 @a3619453-cell）：檔案、憑證、清單、記錄等。/ **Traditional Chinese follows Apple's wording** (#259, thanks @a3619453-cell).

## v2.6.4 (Preview / 预览版)

- **MT7921/MT7922 少重启几次网卡**（#239，感谢 @cmhaoso 的详细时间线）：在 nekodrop 里对同一个 Wi-Fi 连续点「连接」时，不再每点一次就重启一次无线（那次日志 5 秒内 4 次请求，导致两次 WFSYS 复位，其中一次离就绪只有 44 ms）；无线在启动阶段就退出时（例如锁不到足够的低 4 GiB 内存页），服务马上就能发现，不再干等 60 秒；其中 MT7921/7922 的「低 4 GiB 内存页不够」按内存紧张处理，隔 5 s、10 s、20 s…递增重试（同一次开机里几秒后往往就够了）。只经过编译和自测，未在真机上验证。/ **Fewer MT7921/MT7922 radio resets** (#239, thanks @cmhaoso): asking to join the same Wi-Fi again no longer restarts the radio each time (four requests in 5 s caused two WFSYS resets, one 44 ms after "ready"); a radio that exits during start-up is noticed at once instead of after 60 s, and the MT7921/7922 "not enough lockable pages below 4 GiB" error is retried after 5, 10, 20 s… like other DMA shortages. Build and self-tests only.
- **自动隐藏任务栏时，主面板不再被任务栏挡住下半部分**（#255，感谢 @loikuan）。/ **The main panel no longer goes under an auto-hidden taskbar** (#255, thanks @loikuan).
- **诊断日志保留更久**：AirDrop 传输进度原来每秒约 10 行写进 `engine.log`，一次大文件传输就占满 1 MB、把之前的日志挤掉（9:53 起的 2000 行里约 1600 行是进度）。现在每个传输每 2 秒只记一行进度，开始和结束照常记录。/ **Diagnostic logs last longer**: AirDrop progress used to write about ten lines a second to `engine.log`, so one large transfer filled the 1 MB log and pushed earlier lines out; it now logs one progress line every 2 seconds per transfer, plus the start and the end.

## v2.6.3 (Preview / 预览版)

- **RTL8922AE：AirDrop 速度大幅提升（实验性）**（[#256](https://github.com/zheznanohana/nekodrop/pull/256)，感谢 @dddd-zdf）：RTL8922AE 收发大文件时启用了 Block Ack / A-MPDU 聚合（移植自 Linux `rtw89`），发送也会用 iPhone 声明的 VHT 速率。作者在 RTL8922AE + iPhone（信道 149、80 MHz、按需模式）实测 176 MB：电脑 → iPhone 从约 0.4 MB/s 提到 **26.8 MB/s**，iPhone → 电脑从约 4.5 MB/s 提到 **33.1 MB/s**。只影响 RTL8922AE；Intel 网卡共用的速率代码只是挪了位置，行为不变（本地 Intel 自测通过）。其它 RTL8922AE 机器尚未验证。/ **RTL8922AE: much faster AirDrop (experimental)** ([#256](https://github.com/zheznanohana/nekodrop/pull/256), thanks @dddd-zdf): bulk transfers on the RTL8922AE now use Block Ack / A-MPDU aggregation (ported from Linux `rtw89`), and sends use the iPhone's advertised VHT rates. On the author's RTL8922AE with an iPhone (channel 149, 80 MHz, on demand), a 176 MB file went from about 0.4 MB/s to **26.8 MB/s** sending and from about 4.5 MB/s to **33.1 MB/s** receiving. Only the RTL8922AE is affected; the rate code shared with Intel cards was moved without behaviour changes (Intel self-tests pass). Not yet verified on other RTL8922AE machines.

## v2.6.2 (Preview / 预览版)

- **网页链接按原生链接发送**（[#254](https://github.com/zheznanohana/nekodrop/pull/254)，感谢 @Benson5650，对应 [#167](https://github.com/zheznanohana/nekodrop/issues/167)）：从浏览器的 Windows 分享菜单（或 `--send https://…`）把网页分享给 nekodrop 时，发往 **AirDrop、LocalSend、Quick Share** 的设备会收到真正的链接，不再是一个 `.txt` 文件：iPhone / iPad 收到后直接用浏览器打开。互传联盟、华为分享不支持原生链接，仍会自动转成 `.txt` 发送；链接和文件混在一起时也照旧转 `.txt`。发过的链接会出现在历史里，可以再次发送。作者已在 MT7925 上用 iPad、Android（LocalSend / Quick Share）实测。/ **Web links are sent as native links** ([#254](https://github.com/zheznanohana/nekodrop/pull/254), thanks @Benson5650; see [#167](https://github.com/zheznanohana/nekodrop/issues/167)): sharing a web page to nekodrop from the Windows share menu (or `--send https://…`) now reaches **AirDrop, LocalSend and Quick Share** devices as a real link instead of a `.txt` file; an iPhone or iPad opens it straight in the browser. Android Share and Huawei Share have no native links, so they still get a `.txt`, as do mixed link-and-file batches. Sent links show up in History and can be sent again. Tested by the author on an MT7925 with an iPad and Android phones (LocalSend, Quick Share).
- **用 Apple ID 登录后也能导入通讯录**（[#253](https://github.com/zheznanohana/nekodrop/pull/253)，感谢 @sh17632）：设置里「导入通讯录」按钮以前在 Apple ID 登录后被隐藏，现在只要有身份就显示，导入后「联系人哈希」数量会更新。/ **Contacts import with an Apple ID sign-in** ([#253](https://github.com/zheznanohana/nekodrop/pull/253), thanks @sh17632): the "Import contacts" button was hidden after signing in with an Apple ID; it now shows whenever an identity exists, and the contact hash count updates after an import.

## v2.6.1 (Preview / 预览版)

- **AirDrop 固定信道（实验性设置，默认关闭）**（[#251](https://github.com/zheznanohana/nekodrop/pull/251)，感谢 @sh17632，对应 [#234](https://github.com/zheznanohana/nekodrop/issues/234)）：设置 → 实验性设置里新增「AirDrop 固定信道」，可选 自动 / 6 / 44 / 149。默认「自动」，行为和以前完全一样；选了某个信道后，AirDrop 一直待在这个信道，不再跟着 iPhone 跑到别的信道。适合 Mac 的 AWDL 停在 6、iPhone 一直要求 149 的情况：作者在 AX211 上固定到 6 之后，Mac 出现在了雷达里。切换时 AirDrop 会重启几秒。/ **Pin AirDrop to a channel (experimental, off by default)** ([#251](https://github.com/zheznanohana/nekodrop/pull/251), thanks @sh17632; see [#234](https://github.com/zheznanohana/nekodrop/issues/234)): a new "Pin AirDrop to a channel" setting under the experimental options: Automatic / 6 / 44 / 149. Automatic is the default and behaves exactly as before; a pinned channel stops AirDrop from following an iPhone elsewhere. Meant for a Mac whose AWDL sits on 6 while an iPhone keeps asking for 149: pinned to 6 on the author's AX211, the Mac showed up. AirDrop restarts for a few seconds when it changes.
- **漫画主题：墨色漫画、美漫**（[#249](https://github.com/zheznanohana/nekodrop/pull/249)，感谢 @GGBond-cer）：设置 → 常规 → 主题色一行的最后新增两个整套外观——白底黑线的「墨色漫画」和米色纸、藏青细线的「美漫」，标题栏和雷达中心换成黑猫。原有主题色不变。切到或切走漫画主题后，已打开窗口的控件外形要重启 nekodrop 才会换，颜色立即生效；两个主题名暂未翻译成其它语言。/ **Manga themes: ink and comic** ([#249](https://github.com/zheznanohana/nekodrop/pull/249), thanks @GGBond-cer): two whole-look themes at the end of the accent row in Settings → General: black-and-white "ink" and cream-paper "comic", with the black cat in the title bar and at the radar centre. The existing accents are unchanged. Control shapes switch after a restart of nekodrop; colours change at once. The two theme names are not translated yet.
- **按需模式：空闲计时从射频就绪时算起**（[#239](https://github.com/zheznanohana/nekodrop/issues/239)，感谢 @cmhaoso 的详细时间线）：以前空闲计时从「唤醒」开始算。MT7922 在低 4 GiB 内存不足时要重试几轮、两分多钟才起来，结果射频刚就绪 2 秒就因为「空闲」把网卡还给了 Windows，前面等的时间全白费。现在从射频就绪才开始计时（对所有网卡都一样，正常启动只有几秒，影响很小）。只经过编译和自测，未在真机上验证。/ **On demand: the idle clock starts when the radio is ready** ([#239](https://github.com/zheznanohana/nekodrop/issues/239), thanks @cmhaoso for the detailed timeline): the idle time used to count from the wake. An MT7922 short of memory below 4 GiB took over two minutes and three tries to come up, then handed the card back to Windows 2 s after it was ready. The clock now starts when the radio is ready (on every card; a normal start takes a few seconds, so little changes there). Build and self-tests only; not verified on hardware.
- **触屏支持**：所有列表和设置页现在可以用手指上下滑动（之前触屏拖动没反应），快速一划会带惯性；滑到头时整个窗口不再跟着弹。鼠标滚轮和触控板改为平滑滚动，每格滚动距离略小于原来（40 px，原为 48 px），不再一下跳很远；系统关闭了「动画效果」时直接跳到位。只经过编译和自测，未在触屏真机上验证。/ **Touch support**: every list and settings page now scrolls with a finger drag (touch drags did nothing before), with inertia on a flick, and the window no longer bounces at the end. Mouse wheel and touchpad scrolling now glide smoothly with a slightly shorter step (40 px per notch instead of 48); with Windows animations turned off it jumps straight there. Build and self-tests only; not verified on a touch screen.

## v2.6.0 (Stable / 稳定版)

汇总 v2.5.0 稳定版之后（v2.5.1–v2.5.11 预览版）的改动，另有本版新增的两项。/ Everything since the v2.5.0 stable release (previews v2.5.1–v2.5.11), plus two changes new in this release.

### 中文

**本版新增**
- **Apple ID：陈旧的 ADI 导致 -22410 时自动处理**（[#244](https://github.com/zheznanohana/nekodrop/issues/244)，感谢 @GUOLTAI 的排查和时间线）：装过旧 iTunes 的电脑会留下一年前的 `adi.pb`，Apple 会在 1 秒内回 -22410、连密码都不校验。现在遇到 -22410 时，会把 10 分钟内没有更新过的 ADI 文件移到旁边的备份文件夹（不删除），让这台电脑重新注册后自动重试一次；登录日志会写明移到了哪里。
- **收到的 AirDrop 文字和备忘录自动复制到剪贴板**（[#248](https://github.com/zheznanohana/nekodrop/pull/248)，感谢 @jebhi）：整批都是纯文本或 Apple 备忘录时，正文会写入剪贴板，可以直接粘贴；通知和历史里的「复制」也优先复制正文。原文件照常保留。

**新增网卡（均为实验性）**
- Intel AX211（Meteor Lake，`8086:7E40`）（[#246](https://github.com/zheznanohana/nekodrop/pull/246)，感谢 @leod86）、Realtek RTL8852BE（[#242](https://github.com/zheznanohana/nekodrop/pull/242)，感谢 @xiaoyueRX）、Realtek RTL8922AE（[#233](https://github.com/zheznanohana/nekodrop/pull/233)，感谢 @dddd-zdf）、Intel AX201 的 SoF/HR2 变体（[#230](https://github.com/zheznanohana/nekodrop/pull/230)，感谢 @ZyphrZero）；Intel BE201 可以「同时上网」，重连不再让固件崩溃（[#241](https://github.com/zheznanohana/nekodrop/pull/241)、[#243](https://github.com/zheznanohana/nekodrop/pull/243)，感谢 @Zhanyuanium）。

**AirDrop 与网络**
- 修复重启后互相发现不了、跟着 iPhone 切到 44 信道后再也找不到它（[#186](https://github.com/zheznanohana/nekodrop/issues/186)）；同一台 iPhone 在雷达上出现两行（[#235](https://github.com/zheznanohana/nekodrop/pull/235)）；向 iPhone 发送偶尔立刻失败（[#193](https://github.com/zheznanohana/nekodrop/issues/193)）；MT7925 发大文件卡住（[#193](https://github.com/zheznanohana/nekodrop/issues/193)）。
- iPhone 设成「仅限联系人」时明确提示原因（[#205](https://github.com/zheznanohana/nekodrop/issues/205)）。
- 按需模式：网卡迟迟不还给 Windows（[#212](https://github.com/zheznanohana/nekodrop/pull/212)）；托盘退出时把 Wi-Fi 还给 Windows（[#237](https://github.com/zheznanohana/nekodrop/pull/237)）；Wi-Fi 的静态 IP 在交还网卡后保留，「同时上网」模式也沿用（[#225](https://github.com/zheznanohana/nekodrop/issues/225)）。
- AX200 等网卡接管时报 code 12 的问题（[#236](https://github.com/zheznanohana/nekodrop/issues/236)）；蓝牙广播意外停止后自动恢复。
- 「登录 Windows 时自动启动」被安全软件拦掉时改用「启动」文件夹（[#239](https://github.com/zheznanohana/nekodrop/issues/239)）。

**华为分享、快速分享、互传**
- 华为分享向平板/手机发送的多处失败（[#172](https://github.com/zheznanohana/nekodrop/issues/172)）；中文设备名乱码（[#208](https://github.com/zheznanohana/nekodrop/issues/208)）。
- 快速分享支持多网卡局域网、BLE 发现和蓝牙 RFCOMM 传输（实验性，[#226](https://github.com/zheznanohana/nekodrop/pull/226)，感谢 @Benson5650）。
- 互传联盟能认出只发 v1 广播的手机（只能接收，[#223](https://github.com/zheznanohana/nekodrop/pull/223)）；接收中断不再留下残缺文件（[#200](https://github.com/zheznanohana/nekodrop/pull/200)）。

**界面与其他**
- 托盘图标可选彩色或单色（[#207](https://github.com/zheznanohana/nekodrop/issues/207)）；Windows 分享里的链接、文字、图片也能发送（[#167](https://github.com/zheznanohana/nekodrop/issues/167)）。
- Apple ID 登录可以自定义 Client Info / User-Agent，填得不匹配时给出提示（[#166](https://github.com/zheznanohana/nekodrop/issues/166)、[#244](https://github.com/zheznanohana/nekodrop/issues/244)）。
- 可选让 Clash 客户端跟随 nekodrop 的 Wi-Fi（[#196](https://github.com/zheznanohana/nekodrop/pull/196)）；安装包瘦身（共享 .NET 运行时、去掉内核驱动目录）；诊断报告更好地隐藏用户名和设备名。

### English

**New in this release**
- **Apple ID: a stale ADI behind -22410 is handled** ([#244](https://github.com/zheznanohana/nekodrop/issues/244), thanks @GUOLTAI for the timeline): an `adi.pb` left by an old iTunes made Apple answer -22410 within a second. On -22410 the ADI files (if none changed in the last 10 minutes) are moved to a backup folder next to them, not deleted, and sign-in is retried once with a fresh registration; the sign-in log says where they went.
- **Received AirDrop text and Notes go to the clipboard** ([#248](https://github.com/zheznanohana/nekodrop/pull/248), thanks @jebhi): when a batch is all plain text or Apple Notes, the text is put on the clipboard, and "Copy" in notifications and history copies the text first. The files are kept.

**New cards (all experimental)**
- Intel AX211 on Meteor Lake (`8086:7E40`) ([#246](https://github.com/zheznanohana/nekodrop/pull/246), thanks @leod86), Realtek RTL8852BE ([#242](https://github.com/zheznanohana/nekodrop/pull/242), thanks @xiaoyueRX), Realtek RTL8922AE ([#233](https://github.com/zheznanohana/nekodrop/pull/233), thanks @dddd-zdf), the Intel AX201 SoF/HR2 variant ([#230](https://github.com/zheznanohana/nekodrop/pull/230), thanks @ZyphrZero); the Intel BE201 runs Concurrent and a reconnect no longer crashes its firmware ([#241](https://github.com/zheznanohana/nekodrop/pull/241), [#243](https://github.com/zheznanohana/nekodrop/pull/243), thanks @Zhanyuanium).

**AirDrop and networking**
- Fixed: no discovery after a reboot, and losing the iPhone for good after following it to channel 44 ([#186](https://github.com/zheznanohana/nekodrop/issues/186)); one iPhone shown twice on the radar ([#235](https://github.com/zheznanohana/nekodrop/pull/235)); sends to an iPhone failing at once now and then, and MT7925 large sends stalling ([#193](https://github.com/zheznanohana/nekodrop/issues/193)).
- An iPhone set to Contacts Only is now named as the reason ([#205](https://github.com/zheznanohana/nekodrop/issues/205)).
- On demand: the card not going back to Windows ([#212](https://github.com/zheznanohana/nekodrop/pull/212)); quitting from the tray gives Wi-Fi back ([#237](https://github.com/zheznanohana/nekodrop/pull/237)); a static Wi-Fi IP survives the hand-back and is used in Concurrent mode too ([#225](https://github.com/zheznanohana/nekodrop/issues/225)).
- Code 12 when taking AX200-class cards ([#236](https://github.com/zheznanohana/nekodrop/issues/236)); the Bluetooth advertisement restarts if it stops.
- "Start with Windows" falls back to the Startup folder when security software blocks the Run key ([#239](https://github.com/zheznanohana/nekodrop/issues/239)).

**Huawei Share, Quick Share, MTA**
- Several Huawei Share send failures to tablets and phones ([#172](https://github.com/zheznanohana/nekodrop/issues/172)); garbled Chinese device names ([#208](https://github.com/zheznanohana/nekodrop/issues/208)).
- Quick Share over several adapters, BLE discovery and Bluetooth RFCOMM (experimental, [#226](https://github.com/zheznanohana/nekodrop/pull/226), thanks @Benson5650).
- MTA recognises phones that only send v1 advertisements (receive only, [#223](https://github.com/zheznanohana/nekodrop/pull/223)); an interrupted receive no longer leaves a partial file ([#200](https://github.com/zheznanohana/nekodrop/pull/200)).

**UI and other**
- Colour or monochrome tray icon ([#207](https://github.com/zheznanohana/nekodrop/issues/207)); links, text and pictures from the Windows Share sheet can be sent ([#167](https://github.com/zheznanohana/nekodrop/issues/167)).
- Custom Apple ID sign-in headers, with a hint when they don't match ([#166](https://github.com/zheznanohana/nekodrop/issues/166), [#244](https://github.com/zheznanohana/nekodrop/issues/244)).
- Optional: let a Clash client follow nekodrop's Wi-Fi ([#196](https://github.com/zheznanohana/nekodrop/pull/196)); a smaller installer (shared .NET runtime, no kernel-driver folder); the diagnostic report hides user and device names better.

本版新增的两项和实验性网卡只经过编译、自测和 CI，ADI 处理没有在真机上复现过 / The two new changes and the experimental cards passed build, self-tests and CI only; the ADI handling was not reproduced on real hardware.

---

## v2.5.11 (Preview / 预览版)

### 中文

- **新增 Realtek RTL8852BE（`10EC:B852` / `B85B`）支持（实验性，只有按需模式）**（[#242](https://github.com/zheznanohana/nekodrop/pull/242)，感谢 @xiaoyueRX）：走现有的 devourer 后端（`nekodrop-radio-rtl.exe`）。作者在 `10EC:B852` 真机上验证了接管网卡、固件和射频启动、149 信道的收发 DMA，以及按需空闲后和「关闭」时把网卡还给 Realtek 驱动；**和 iPhone / Mac 之间的 AirDrop 发现与传文件还没测过**，`B85B` 也未上真机。devourer 暂时固定在作者 fork 的提交 `5392cec`（上游 raph559/devourer 的后代，只多 3 个 RTL8852BE 驱动提交，等上游合并 raph559/devourer#2 后改回上游）。这些改动也落在 RTL8852CE 共用的 PCIe/DMA 代码上，并且停止 Realtek radio 时会多等最多 3 秒让它干净退出；RTL8852CE 上没有重新实测。
- **构建：** Intel Bz（AX203、Arrow Lake AX211）和 Ma（Meteor Lake AX211）的固件改为从固定的 linux-firmware 提交下载（文件内容和之前完全相同），上游 main 变动不会再让构建失败。

### English

- **Realtek RTL8852BE (`10EC:B852` / `B85B`), experimental, On demand only** ([#242](https://github.com/zheznanohana/nekodrop/pull/242), thanks @xiaoyueRX): it runs on the existing devourer backend (`nekodrop-radio-rtl.exe`). On a real `10EC:B852` the author verified taking the card, firmware and RF bring-up, RX/TX DMA on channel 149, and giving the card back to Realtek's driver after the on-demand idle time and when switched off. **AirDrop discovery and transfers with an iPhone or Mac are not tested yet**, and `B85B` has not been on hardware. devourer is pinned for now to commit `5392cec` on the author's fork (a descendant of upstream raph559/devourer with 3 RTL8852BE driver commits on top; it goes back to upstream once raph559/devourer#2 lands). The changes also touch the PCIe/DMA code RTL8852CE shares, and stopping the Realtek radio now waits up to 3 s for a clean exit; RTL8852CE has not been re-tested on hardware.
- **Build:** the Intel Bz (AX203, AX211 on Arrow Lake) and Ma (AX211 on Meteor Lake) firmware now comes from the pinned linux-firmware commit (byte-identical files), so a change on upstream main no longer breaks the build.

## v2.5.10 (Preview / 预览版)

### 中文

- **新增 Meteor Lake（`8086:7E40`）上的 Intel AX211 支持（实验性）**（[#194](https://github.com/zheznanohana/nekodrop/issues/194)）：Ma MAC 配 GF 射频，用 linux-firmware 的 `iwlwifi-ma-b0-gf-a0-89` 固件和 PNVM；传输层沿用 AX210 家族，命令走 Bz 已有的 MLD 路径。感谢 @leod86（[#246](https://github.com/zheznanohana/nekodrop/pull/246)）。已在真机上双向实测（同时连 Wi-Fi 模式，基于 v2.5.7 的构建）；合并进 v2.5.9 之后的版本只经过编译、自测和 CI，尚未在这张卡上重新实测，按需模式也未测。已知限制：iPhone 连着非 149 信道的家庭 Wi-Fi（如 161）时，电脑 → iPhone 只有约 0.3 MB/s（iPhone 接收时只把 2/16 的时隙留在 149）；断开 iPhone 的 Wi-Fi 后约 4.3 MB/s。

### English

- **Intel AX211 on Meteor Lake (`8086:7E40`), experimental** ([#194](https://github.com/zheznanohana/nekodrop/issues/194)): the Ma MAC with the GF radio, on linux-firmware `iwlwifi-ma-b0-gf-a0-89` and its PNVM. It keeps the AX210-family transport and uses the MLD command path from Bz. Thanks @leod86 ([#246](https://github.com/zheznanohana/nekodrop/pull/246)). Tested on a real card in both directions (Concurrent mode, on a v2.5.7-based build); the build on top of v2.5.9 has only been compiled, self-tested and run through CI, not re-run on the card, and On demand mode is untested. Known limit: when the iPhone is on a home Wi-Fi channel other than 149 (e.g. 161), PC → iPhone runs at about 0.3 MB/s, because the receiving iPhone keeps only 2 of 16 slots on 149; with the iPhone's Wi-Fi off it reaches about 4.3 MB/s.

## v2.5.9 (Preview / 预览版)

### 中文

- **按需模式下 Wi-Fi 的静态 IP 仍会丢（v2.5.8 的修复没生效）**（[#225](https://github.com/zheznanohana/nekodrop/issues/225)，感谢 @braless 复测）：新版 Windows 可能只把手动设的地址存在自己的持久配置里，注册表的 TCP/IP 设置里只写着「不用 DHCP」、没有地址，v2.5.8 因此把它当成自动获取，什么都没记。现在这种情况会从网卡当前的配置读出地址、掩码和网关；每次接管网卡时服务日志都会写一行读到了什么。尚未在真机上验证。
- **「登录 Windows 时自动启动」可能悄悄失效**（[#239](https://github.com/zheznanohana/nekodrop/issues/239)，感谢 @cmhaoso）：有的安全软件会静默拦掉写入 `HKCU\...\Run` 的操作。现在写完会读回检查，没写进去就改用「启动」文件夹里的快捷方式，并在 engine.log 里记下原因；关掉开关时两处都会清掉。
- **按需模式的说明改正**：以前写成「Intel 驱动」，也没提打开 nekodrop 主窗口同样会接管网卡、空闲一段时间后才交还。
- **Apple ID：自定义请求头不匹配时给出提示**（[#244](https://github.com/zheznanohana/nekodrop/issues/244)，感谢 @GUOLTAI）：填了自定义 Client Info / User-Agent 且登录被 -22410 或 HTTP 401 拒绝时，提示两项要对应同一个 macOS 版本，不确定就都清空用默认值。
- **Intel BE201 的「同时上网和传文件」不再因重连让固件崩溃**（[#243](https://github.com/zheznanohana/nekodrop/pull/243)，感谢 @Zhanyuanium）：固件在同一次启动里第二次创建 AWDL 监听端，就会在第一个发送命令上崩溃（一台真机上 10 次服务重启有 3 次崩，崩的都是「第一次连接被路由器拒绝、5 秒后重试成功」；网关探测重连、被路由器踢掉后的重连同理）。现在 radio 每次固件启动最多创建一次监听端：Wi-Fi 还没连上时不建；需要重连时 radio 干净退出，由服务按现有的重启逻辑（最多连续重启 5 次，之后才把网卡还给 Windows）换一个全新的 radio 进程。同一台真机上 12 次服务重启全部正常（其中 6 次第一次连接被拒后自行重试成功），2 次强制重连都在约 13 秒后重新连上。代价：重连需要重启固件，Wi-Fi 和 AirDrop 会中断约 13–25 秒；Wi-Fi 一直连不上期间没有 AirDrop；监听端创建后不再支持在线切换 AWDL 信道。重连后的 AirDrop 传文件尚未测试。固件为什么不能重建监听端仍未查清，详见 [docs/BE200.md](docs/BE200.md)。
- **快速分享：多网卡局域网、BLE 发现和蓝牙 RFCOMM 传输（实验性）**（[#226](https://github.com/zheznanohana/nekodrop/pull/226)，感谢 @Benson5650）：快速分享会用所有可用的有线 / 无线网卡（优先有线），网络变化时不打断正在进行的传输；新增 BLE 双向发现和蓝牙 RFCOMM 传输，没有局域网时也能慢速传。快速分享默认关闭，只影响主动打开它的用户；蓝牙部分未在维护者的真机上测试。

### English

- **On demand: a static Wi-Fi IP was still lost (the v2.5.8 fix did not take effect)** ([#225](https://github.com/zheznanohana/nekodrop/issues/225), thanks @braless for retesting): newer Windows can keep a manual address only in its persistent store, leaving the registry TCP/IP settings with "no DHCP" and no address, so v2.5.8 read it as automatic and kept nothing. Such a setup is now read from the interface's live configuration (address, mask, gateway), and every take of the card logs what was found. Not yet tested on hardware.
- **"Start with Windows" could stop working silently** ([#239](https://github.com/zheznanohana/nekodrop/issues/239), thanks @cmhaoso): some security software drops writes to `HKCU\...\Run` without an error. The value is now read back; when it is missing, a shortcut in the Startup folder is used instead and engine.log says why. Turning the option off removes both.
- **The on-demand mode description is corrected**: it named Intel's driver and left out that opening the nekodrop window also takes the card, which goes back after a while idle.
- **Apple ID: a hint when custom headers don't match** ([#244](https://github.com/zheznanohana/nekodrop/issues/244), thanks @GUOLTAI): when custom Client Info / User-Agent are set and Apple refuses with -22410 or HTTP 401, the error says both must describe one macOS version, or to clear both for the defaults.
- **Intel BE201 Concurrent no longer crashes the firmware on a reconnect** ([#243](https://github.com/zheznanohana/nekodrop/pull/243), thanks @Zhanyuanium): creating the AWDL listener a second time within one firmware boot makes the firmware assert on the first TX command (3 of 10 service restarts on one real PC, every one after a first join the router refused and a retry 5 s later that succeeded; a gateway-probe rejoin or an AP disconnect did the same). The radio now creates the listener at most once per firmware boot: not while Wi-Fi has not connected yet, and when a reconnect would need a second one it exits cleanly and the service starts a fresh radio process like after any exit (the card goes back to Windows only after 5 restarts in a row). On the same PC 12 of 12 service restarts ended normally (6 of them after a refused first join that the retry fixed in place), and 2 forced rejoins each ended in a fresh process that joined again about 13 s later. Costs: a reconnect restarts the firmware, so Wi-Fi and AirDrop are gone for about 13 to 25 s; there is no AirDrop while Wi-Fi keeps failing to join; and the AWDL channel can no longer be changed live once the listener exists. AirDrop transfers after a reconnect are not tested yet. Why the firmware cannot rebuild the listener is still unknown, see [docs/BE200.md](docs/BE200.md).
- **Quick Share: several network adapters, BLE discovery and Bluetooth RFCOMM transfers (experimental)** ([#226](https://github.com/zheznanohana/nekodrop/pull/226), thanks @Benson5650): Quick Share uses every usable wired / wireless adapter (wired first) and keeps running transfers across network changes; BLE two-way discovery and Bluetooth RFCOMM transfers are added, so slow transfers work without a LAN. Quick Share is off by default and only affects users who turn it on; the Bluetooth part is not tested on the maintainer's hardware.

## v2.5.8 (Preview / 预览版)

### 中文

- **Apple ID 登录可以自己设置 Client Info 和 User-Agent**（[#166](https://github.com/zheznanohana/nekodrop/issues/166)，参考 [SideStore#1793](https://github.com/SideStore/SideStore/issues/1793)）：Apple 有时会用 HTTP 503、401 或 -22410 拒绝某些客户端身份。设置 → Apple ID 新增「登录请求头（高级）」：可以自己填 X-MMe-Client-Info 和 User-Agent，留空就用默认值（Client Info 自动在几种身份之间切换）。SideStore 用户报告可用的较新 macOS 身份也加进了自动切换列表的最后。登录日志会写明用了哪些自定义值。
- **按需模式归还网卡后，Wi-Fi 的静态 IP 变回了自动获取**（[#225](https://github.com/zheznanohana/nekodrop/issues/225)，感谢 @braless）：Windows 按网卡接口保存静态 IP，网卡还回去时接口可能换了新的，设置就丢了。现在接管前记下静态 IPv4（地址、掩码、网关、DNS），还回去后如果丢了就设回去。「同时上网」模式下，同样的静态设置也会用在 nekodrop 的虚拟网卡上。只处理 IPv4，尚未在真机上验证。

- **Intel BE201 的「同时上网和传文件」现在能用了（实验性）**（[#241](https://github.com/zheznanohana/nekodrop/pull/241)，感谢 @Zhanyuanium）：以前 BE201 被固定在按需模式，选了「同时上网」也会悄悄降级，设置里的 Wi-Fi 面板因此不让连接。现在先让 nekodrop 自己的 Wi-Fi 关联，再创建 AWDL 监听端（监听端先于站点创建会让固件崩溃，见 [docs/BE200.md](docs/BE200.md)）。已知问题：连着 Wi-Fi 时 iPhone 给电脑传大文件会卡住（测试中一次都没传完），需要传大文件请用按需模式；重连的处理见下一条。BE200 仍是按需模式。
- **高吞吐模式在没有 A-MPDU 发送的网卡（BE200、BE201）上不再半生效**：radio 本来就不会收到 --he80，但 awdld 仍会向对端宣告 HE80 并把 MTU 提到 1500。现在两边一致，都不启用（只涉及用户态 radio；走内核驱动 nekodrop-wlan.sys 时行为不变）。
- **设置页把当前网卡用不上的实验性选项置灰**：服务在状态里列出当前网卡生效的选项，其余（例如 BE201 的高吞吐模式、非 Intel 网卡的数据面加速和 Wi-Fi 6 上网）置灰并说明。已存的设置值不变，换回支持的网卡后继续生效。

### English

- **Apple ID sign-in: set the Client Info and User-Agent yourself** ([#166](https://github.com/zheznanohana/nekodrop/issues/166), after [SideStore#1793](https://github.com/SideStore/SideStore/issues/1793)): Apple sometimes refuses a client identity with HTTP 503, 401 or -22410. Settings > Apple ID gets "Sign-in headers (advanced)": set X-MMe-Client-Info and User-Agent, or leave them empty for the defaults (the Client Info then switches between several identities by itself). The newer macOS identity SideStore users report working joins the end of that list. The sign-in log says which custom values were used.
- **On demand: a static IP on Wi-Fi went back to automatic after the card was handed back** ([#225](https://github.com/zheznanohana/nekodrop/issues/225), thanks @braless): Windows keeps a static IP per interface, and the interface can come back as a new one. The static IPv4 setup (address, mask, gateway, DNS) is now kept before the card is taken and set again if it was lost. In Concurrent mode the same setup is used on nekodrop's virtual adapter. IPv4 only; not yet tested on hardware.

- **Intel BE201: Wi-Fi and AirDrop together now works (experimental)** ([#241](https://github.com/zheznanohana/nekodrop/pull/241), thanks @Zhanyuanium): the BE201 was pinned to on demand, so choosing "together" silently ran on demand and the Wi-Fi panel refused to connect. nekodrop's own Wi-Fi now associates first and the AWDL listener is created after it (a listener created before the station crashes the firmware, see [docs/BE200.md](docs/BE200.md)). Known problem: a large file from an iPhone stalls while Wi-Fi is connected (none finished in testing), so use on demand when you need big transfers; reconnects are covered by the next entry. The BE200 stays on demand.
- **High-throughput mode no longer applies half-way on cards without A-MPDU sending (BE200, BE201)**: the radio never got --he80, but awdld still advertised HE80 to peers and raised the MTU to 1500. Both sides now leave it off (user-mode radio only; with the nekodrop-wlan.sys kernel driver nothing changes).
- **Settings greys out the experimental options the current card does not act on**: the service lists the options that take effect on this card, and the rest (for example high-throughput on the BE201, or data-plane acceleration and Wi-Fi 6 on non-Intel cards) are greyed with a note. Stored values are kept and apply again on a card that supports them.

---

## v2.5.7 (Preview / 预览版)

### 中文

- **新增 Realtek RTL8922AE（`10EC:8922`，Wi-Fi 7）实验性按需模式支持**（[#233](https://github.com/zheznanohana/nekodrop/pull/233)，感谢 @dddd-zdf）：新增用户态驱动 `nekodrop-radio-rtw89.exe`，包含固件加载、PHY 表与射频校准、收发、分地区功率表和 5 GHz 蓝牙共存。作者在真机上与 iPhone 双向传输成功；目前电脑发 iPhone 明显慢（约 0.4 MB/s，iPhone 发电脑约 2 MB/s）。只在这张卡上生效。
- **从托盘退出 nekodrop 时把 Wi-Fi 还给 Windows**（[#237](https://github.com/zheznanohana/nekodrop/pull/237)，感谢 @dddd-zdf）：以前托盘「退出」只关掉界面，后台服务还占着网卡，「同时上网」模式下网卡一直不还。现在退出时会把网卡还给 Windows 并暂停服务，再次打开 nekodrop 时恢复；按需模式下还会恢复接管前 Windows 的 Wi-Fi 开关状态。「同时上网」模式尚未在真机上验证。
- **AX200 等网卡接管时报 code 12、之后连 Intel 驱动也起不来**（[#236](https://github.com/zheznanohana/nekodrop/issues/236)，感谢 @eliemiya）：nekodrop 的驱动没有申请 MSI 中断，Windows 只好给网卡分配传统线中断，个别主板没有把它接到 Wi-Fi 插槽，就会报「找不到足够的可用资源」（code 12），而且还回 Intel 驱动后也要重启才恢复。现在和 Intel 驱动一样申请 MSI，拿不到时 Windows 会自动退回原来的方式。尚未在出问题的机器上验证。
- **从 Edge 分享链接给 nekodrop 时，分享面板和 Edge 可能一起卡住**（[#167](https://github.com/zheznanohana/nekodrop/issues/167)，感谢 @mea0080）：读取分享内容改为在后台线程进行、最多等 20 秒，并且无论成败都会通知分享面板结束。
- **蓝牙广播意外停止后自动恢复**（[#233](https://github.com/zheznanohana/nekodrop/pull/233)）：AirDrop 的蓝牙广播状态不再是「已开始」时会重新启动。
- **「从 Mac 导入证书」输入密码后报「No supported key formats were found」**：airdrop-keychain-extractor 写出的 `key.pem` 是 OpenSSL 传统加密格式（`Proc-Type: 4,ENCRYPTED`），而之前的代码只认 PKCS#8 加密，这个功能从来没有成功过。现在支持传统加密（3DES / AES）、PKCS#8 和未加密的私钥；`certificate.pem` 里的中间证书也会一并保存。导入改为一个窗口（文件夹、密码、可选 `.vcf`），并先检查私钥与证书匹配、证书未过期、记录有效；失败时保留原来的身份，不再清掉登录日志和会话。新增 `--appleid-import-selftest`。真机上「仅限联系人」的可见性尚待验证。

### English

- **Experimental on-demand support for Realtek RTL8922AE (`10EC:8922`, Wi-Fi 7)** ([#233](https://github.com/zheznanohana/nekodrop/pull/233), thanks @dddd-zdf): a new user-mode radio, `nekodrop-radio-rtw89.exe`, with firmware download, PHY tables and RF calibration, TX/RX, regulatory power limits and 5 GHz Bluetooth coexistence. Two-way transfers with an iPhone worked on the author's hardware; sending to the iPhone is slow for now (about 0.4 MB/s, about 2 MB/s the other way). Applies to this card only.
- **Quitting from the tray gives Wi-Fi back to Windows** ([#237](https://github.com/zheznanohana/nekodrop/pull/237), thanks @dddd-zdf): Quit used to close only the window while the service kept the card, and in Concurrent mode it never gave it back. Quit now hands the card back and pauses the service until nekodrop is opened again; in On demand it also restores Windows' Wi-Fi switch as it was. Concurrent mode has not been tested on hardware.
- **AX200 and other cards: code 12 when taken, and the Intel driver stuck afterwards** ([#236](https://github.com/zheznanohana/nekodrop/issues/236), thanks @eliemiya): nekodrop's driver did not ask for an MSI interrupt, so Windows gave the card a line-based one, which some boards do not route to the Wi-Fi slot: "not enough free resources" (code 12), and the Intel driver needed a restart afterwards. It now asks for MSI like the Intel driver; Windows falls back where MSI cannot be had. Not yet tested on an affected PC.
- **Sharing a link from Edge to nekodrop could freeze the share sheet and Edge** ([#167](https://github.com/zheznanohana/nekodrop/issues/167), thanks @mea0080): the shared data is read on a worker thread for at most 20 s, and the sheet is always told the share finished.
- **A stalled Bluetooth beacon restarts itself** ([#233](https://github.com/zheznanohana/nekodrop/pull/233)): the AirDrop BLE publisher is restarted when its status is no longer Started.
- **"Import from a Mac" failed with "No supported key formats were found" after the passphrase**: the `key.pem` that airdrop-keychain-extractor writes is OpenSSL's traditional encrypted format (`Proc-Type: 4,ENCRYPTED`), but the code only understood PKCS#8 encryption, so the feature never worked. Traditional (3DES / AES), PKCS#8 and unencrypted keys are now read, and the intermediate certificate in `certificate.pem` is kept too. Import is one window (folder, passphrase, optional `.vcf`) that checks the key belongs to the certificate, the certificate has not expired and the record is valid; on failure the previous identity stays and the sign-in log and session are no longer wiped. Adds `--appleid-import-selftest`. Contacts Only visibility on a real iPhone is not yet verified.

---

## v2.5.6 (Preview / 预览版)

### 中文

- **同一台 iPhone 在雷达上出现两行**（[#235](https://github.com/zheznanohana/nekodrop/pull/235)，感谢 @Zhanyuanium）：iPhone 先发来接收请求、之后才被发现时，雷达上会多出一行重复的设备。现在请求按发送方的地址（其他协议按设备 id）对上真实的设备行，只显示一行；两台同名但不是同一台的设备也不会再被并成一台。LocalSend、Quick Share、华为分享和互传联盟行为不变。
- **重启电脑后互相发现不了，要等好几分钟**（[#186](https://github.com/zheznanohana/nekodrop/issues/186)，感谢 @lukaschan 的日志）：radio 启动时会回到上次记住的 44 信道，如果 iPhone 已经不在 44，电脑要等满 5 分钟没信号才回到每台 iPhone 都会经过的 149。现在启动后在 44 上**一帧 AirDrop 信号都没听到**时，90 秒就回 149；启动后听到过对端的情况仍按原来的 5 分钟。对所有网卡生效。

### English

- **The same iPhone showed twice on the radar** ([#235](https://github.com/zheznanohana/nekodrop/pull/235), thanks @Zhanyuanium): when an iPhone's request arrived before the iPhone itself was discovered, the radar showed a second row for it. Requests are now matched to the device row by the sender's address (or the engine's device id for other protocols), so it shows once, and two different devices with the same name are no longer merged. LocalSend, Quick Share, Huawei Share and Android Share behave as before.
- **After a reboot the PC and iPhone took minutes to find each other** ([#186](https://github.com/zheznanohana/nekodrop/issues/186), thanks @lukaschan for the logs): the radio starts on the remembered channel 44, and if the iPhone had moved on, the PC waited five silent minutes before going back to 149, which every iPhone visits. A start that hears no AirDrop frame at all on 44 now goes back to 149 after 90 seconds; once a peer was heard there, the five minutes stay. Applies to every card.

---

## v2.5.5 (Preview / 预览版)

### 中文

- **华为分享：平板点了接受后马上显示"对方取消发送"**（[#172](https://github.com/zheznanohana/nekodrop/issues/172)，感谢 @XKaiZzzz 复测）：电脑同时有多块网卡（比如有线 + Wi-Fi）时，华为分享告诉平板的本机地址和实际连接用的地址可能不一样，平板接受后一校验就断开。现在发送用的三条连接都固定从告诉平板的那个地址发出；万一还是中断，`engine.log` 里会记下停在哪一步（`huawei: send stopped: ...`），方便继续排查（[#228](https://github.com/zheznanohana/nekodrop/pull/228)，感谢 @Futaoj）。
- **向 iPhone 发送时偶尔立刻失败、手机上没有任何弹窗**（[#193](https://github.com/zheznanohana/nekodrop/issues/193)）：iPhone 刚被蓝牙唤醒的一两秒里，会先接受连接又马上断开。以前这一下就直接判定失败，现在在对方点接受之前遇到这种断开会自动重试（最多 3 次，仍在原来的 12 秒窗口内），已经开始传输后的断开不会重试（[#229](https://github.com/zheznanohana/nekodrop/pull/229)，感谢 @Benson5650）。
- **按需模式下网卡迟迟不还给 Windows**（[#212](https://github.com/zheznanohana/nekodrop/pull/212)，感谢 @LiGonghao3）：附近有设备一直在发蓝牙广播时，每次广播都会把"空闲计时"清零，网卡就一直不归还。现在广播只负责叫醒，不再续命；归还后如果广播一直不停，最多压 2 分钟就允许再次唤醒；Windows 的 Wi-Fi 接口晚出现时也会复查。对所有网卡的按需模式生效。
- **Intel AX201 SoF/HR2（`7AF0`，子系统 `00748086`）**（[#230](https://github.com/zheznanohana/nekodrop/pull/230)，感谢 @ZyphrZero）：按完整子系统 ID 识别这款网卡，修正它的固件 LTR 延迟字段，并在发送队列满时多记一行诊断。贡献者实测默认 149 / 80 MHz 会停发；电脑走有线、[手动打开 149 / 20 MHz](docs/AX201-SOF.md#channel-149-20-mhz) 后双向大文件都成功。这个开关默认关闭，其他网卡不受影响。
- **互传联盟：认识只发 v1 广播的手机**（[#221](https://github.com/zheznanohana/nekodrop/issues/221)、[#223](https://github.com/zheznanohana/nekodrop/pull/223)，感谢 @sh17632）：蔚来等只用 v1 协议的手机现在会出现在雷达里，标为「仅接收」（暂时还不能往它们发）。只在手机离得够近时才连一次读身份，尚未在 v1 手机上实测，欢迎 #221 的朋友帮忙验证。
- 文档：诊断与反馈 wiki 解释了报告里 `ports:` 和 `station: TX Block Ack ...` 这两行的意思（[#224](https://github.com/zheznanohana/nekodrop/pull/224)，感谢 @sh17632）。

### English

- **Huawei Share: the tablet showed "sender cancelled" right after accepting** ([#172](https://github.com/zheznanohana/nekodrop/issues/172), thanks @XKaiZzzz for retesting): on a PC with several network adapters (Ethernet + Wi-Fi, say), the address Huawei Share announced could differ from the one the connection actually came from, and the tablet dropped the transfer when it checked. The three send connections now leave from the announced address, and if a send still stops, `engine.log` records the last step reached (`huawei: send stopped: ...`) ([#228](https://github.com/zheznanohana/nekodrop/pull/228), thanks @Futaoj).
- **Sending to an iPhone sometimes failed at once with no prompt on the phone** ([#193](https://github.com/zheznanohana/nekodrop/issues/193)): for a second or two after Bluetooth wakes it, the iPhone may accept the connection and close it right away. That used to fail the send; such drops before the phone accepts are now retried (up to 3 times, within the existing 12 s window). Drops after the transfer has started are never retried ([#229](https://github.com/zheznanohana/nekodrop/pull/229), thanks @Benson5650).
- **On-demand mode kept the card from Windows for too long** ([#212](https://github.com/zheznanohana/nekodrop/pull/212), thanks @LiGonghao3): with a nearby device advertising over Bluetooth, every advertisement reset the idle timer, so the card was never handed back. Advertisements now only wake the radio; after a hand-back, continuous advertising is held off for at most 2 minutes, and a Windows Wi-Fi interface that appears late is checked again. Applies to on-demand mode on every card.
- **Intel AX201 SoF/HR2 (`7AF0`, subsystem `00748086`)** ([#230](https://github.com/zheznanohana/nekodrop/pull/230), thanks @ZyphrZero): the card is identified by its full subsystem ID, its firmware LTR delay field is corrected, and a full send queue logs one diagnostic line. The contributor saw sending stall at the default 149 / 80 MHz; with the PC on Ethernet and [149 / 20 MHz enabled manually](docs/AX201-SOF.md#channel-149-20-mhz), large transfers worked both ways. The switch is off by default and no other card is affected.
- **Android Share: phones that only send v1 advertisements** ([#221](https://github.com/zheznanohana/nekodrop/issues/221), [#223](https://github.com/zheznanohana/nekodrop/pull/223), thanks @sh17632): v1-only phones (NIO and others) now appear on the radar, marked "Receive only" (sending to them is not supported yet). The PC connects once to read the identity only when the phone is close. Not yet tested with a v1 phone; testers from #221 welcome.
- Docs: the Diagnostics and Feedback wiki explains the `ports:` and `station: TX Block Ack ...` lines in the report ([#224](https://github.com/zheznanohana/nekodrop/pull/224), thanks @sh17632).

这些改动只在 CI、本地自测和贡献者的测试中验证过，没有在真机上完整测试 / These changes have been checked in CI, local self-tests and the contributors' tests only, not fully on real hardware.

---

## v2.5.4 (Preview / 预览版)

### 中文

- **MT7925 向 iPhone 发大文件时卡住、越传越慢或中途失败**（[#193](https://github.com/zheznanohana/nekodrop/issues/193)，感谢 @XKaiZzzz 提供日志）：iPhone 回来的某种 Block Ack 会让网卡冻结这台手机的发送队列。以前只有积压很多帧时才会去清理，少量重传就一直卡着，直到 TLS 断开；清掉的帧还被当成已经送达。现在积压不多时也会及时清理、并按原顺序把没送达的帧重新发出去，不用重启网卡（[#210](https://github.com/zheznanohana/nekodrop/pull/210)，感谢 @Benson5650）。另外修正了 MT7925 接收时把硬件标记为丢弃的帧当正常帧处理、以及发命令前没及时归还接收缓冲区的问题（[#211](https://github.com/zheznanohana/nekodrop/pull/211)，感谢 @CaoLiang114）。
- **2.5.3 华为分享发送一点就失败、平板没有任何提示**（[#172](https://github.com/zheznanohana/nekodrop/issues/172)，感谢 @XKaiZzzz 复测）：2.5.2 把加密库挪到了共用目录，但每次发送启动的子进程没去那里找，一启动就因为缺少 cryptography 退出。现在子进程和主进程用同样的查找顺序，打包时也会单独检查发送子进程能不能启动（[#219](https://github.com/zheznanohana/nekodrop/pull/219)，感谢 @Futaoj）。
- **华为分享 / 快速分享里中文设备名显示成乱码**（[#208](https://github.com/zheznanohana/nekodrop/issues/208)，感谢 @zskingzhaosheng 反馈）：现在设备名和含中文的文件路径都按 UTF-8 传递。
- **电脑跟着 iPhone 切到 44 信道后，就再也发现不了它（重启后也一样）**（[#186](https://github.com/zheznanohana/nekodrop/issues/186)，感谢 @lukaschan 提供日志）：电脑只有听到对方说"换信道"才会换，iPhone 离开 44 后电脑就一直等在那儿。现在在 44 上连续 5 分钟听不到任何 AirDrop 信号、也没有传输时，会回到每台 iPhone 都会经过的 149，在那里还能再跟着它换回 44。只在之前确实见过 iPhone 使用 149 的环境里才会这样做。
- **升级时偶尔多出一个 nekodrop-tap 网卡**（[#213](https://github.com/zheznanohana/nekodrop/pull/213)，感谢 @LiGonghao3）：升级时会多等几秒让已有的 nekodrop 网卡出现，不再急着新建一个。
- **安装包再瘦身约 8.5 MB 以上**（感谢 @sh17632）：不再附带已放弃的内核驱动 `kdriver\`，升级时删掉旧版本留下的那份（[#214](https://github.com/zheznanohana/nekodrop/pull/214)）；去掉客户端不支持的 7 种语言的 WPF 资源（[#222](https://github.com/zheznanohana/nekodrop/pull/222)）。
- 文档和自测（感谢 @sh17632）：FAQ 新增「电脑只在 iPhone 发送的那一刻看到它」（[#218](https://github.com/zheznanohana/nekodrop/pull/218)）；补充 awdld 的 `-a` 参数说明和 usage（[#215](https://github.com/zheznanohana/nekodrop/pull/215)、[#216](https://github.com/zheznanohana/nekodrop/pull/216)）；新增 ADDBA 请求的自测（[#217](https://github.com/zheznanohana/nekodrop/pull/217)）。RTL8852CE 的日志现在会记下收到多少组播数据帧，方便排查（[#205](https://github.com/zheznanohana/nekodrop/issues/205)）。

### English

- **MT7925: big files to an iPhone stalled, slowed down or failed halfway** ([#193](https://github.com/zheznanohana/nekodrop/issues/193), thanks @XKaiZzzz for the logs): a kind of Block Ack from the iPhone freezes the card's send queue for that phone. It was only cleared when many frames were waiting, so a few retransmissions stayed stuck until TLS gave up, and the cleared frames were counted as delivered. Stalls are now cleared even with few frames waiting, and the undelivered frames are sent again in order, without restarting the card ([#210](https://github.com/zheznanohana/nekodrop/pull/210), thanks @Benson5650). Received frames the hardware marked as dropped are no longer handed on, and receive buffers are returned before a command is sent ([#211](https://github.com/zheznanohana/nekodrop/pull/211), thanks @CaoLiang114).
- **2.5.3: sending with Huawei Share failed at once and the tablet showed nothing** ([#172](https://github.com/zheznanohana/nekodrop/issues/172), thanks @XKaiZzzz for retesting): 2.5.2 moved the crypto libraries to a shared folder, but the process started for each send did not look there and exited without `cryptography`. It now looks in the same places as the main worker, and the build checks that the send process starts ([#219](https://github.com/zheznanohana/nekodrop/pull/219), thanks @Futaoj).
- **Chinese device names were garbled in Huawei Share and Quick Share** ([#208](https://github.com/zheznanohana/nekodrop/issues/208), thanks @zskingzhaosheng): names and non-ASCII file paths now pass as UTF-8.
- **After following an iPhone to channel 44, the PC never found it again, even after a reboot** ([#186](https://github.com/zheznanohana/nekodrop/issues/186), thanks @lukaschan for the logs): the PC only moves when it hears the phone name another channel, so once the phone left 44 the PC waited there for good. After five minutes on 44 with no AirDrop frame and no transfer, it now goes back to 149, which every iPhone visits, and can follow the phone to 44 again from there. Only where a phone has been seen using 149.
- **Upgrades sometimes added a second nekodrop-tap adapter** ([#213](https://github.com/zheznanohana/nekodrop/pull/213), thanks @LiGonghao3): the installer now waits a few seconds for the existing adapter before creating a new one.
- **A smaller install, by more than 8.5 MB** (thanks @sh17632): the abandoned kernel driver `kdriver\` is no longer shipped and an old copy is removed on upgrade ([#214](https://github.com/zheznanohana/nekodrop/pull/214)); WPF resources for 7 languages the client does not support are dropped ([#222](https://github.com/zheznanohana/nekodrop/pull/222)).
- Docs and self-tests (thanks @sh17632): a FAQ entry for "the PC only sees the iPhone while it is sending" ([#218](https://github.com/zheznanohana/nekodrop/pull/218)); awdld's `-a` documented and in its usage line ([#215](https://github.com/zheznanohana/nekodrop/pull/215), [#216](https://github.com/zheznanohana/nekodrop/pull/216)); a self-test for the ADDBA request ([#217](https://github.com/zheznanohana/nekodrop/pull/217)). The RTL8852CE log now counts group-addressed data frames, to tell where they are lost ([#205](https://github.com/zheznanohana/nekodrop/issues/205)).

这些改动只在 CI、本地自测和贡献者的离线测试中验证过，没有在真机上完整测试 / These changes have been checked in CI, local self-tests and the contributors' offline tests only, not fully on real hardware.

---

## v2.5.3 (Preview / 预览版)

### 中文

- **iPhone 设成「仅限联系人」时，电脑一直显示「正在寻找」却不说原因**（[#205](https://github.com/zheznanohana/nekodrop/issues/205)，感谢 @fxzxken 提供日志）：电脑其实找到了这台 iPhone，但它只告诉认识的设备自己的名字，所以不会出现在列表里。引擎知道原因，界面却没有显示。现在雷达下方会提示「附近有 Apple 设备只接收联系人的文件，请把它的隔空投送设为所有人（10 分钟）」。
- **诊断报告没有完全隐藏用户名和设备名**（[#205](https://github.com/zheznanohana/nekodrop/issues/205)）：用户文件夹名带空格时只隐藏了一半，引擎日志里 JSON 格式的路径和 8.3 短文件名完全没隐藏；附近设备的名字（通常带主人名字）也照原样写进了报告。现在整个文件夹名、账户名和设备名都会替换掉。**以前贴过诊断报告的用户，如果介意，可以检查并删掉附件。**
- **托盘图标可选彩色或单色（Windows 11 默认单色猫头）**（[#207](https://github.com/zheznanohana/nekodrop/issues/207)，感谢 @mhh996378373 建议）：和系统自带的托盘图标一样，任务栏是深色时为白色，浅色时为黑色，切换主题时自动跟着变。可以在 设置 → 常规 →「托盘图标」里选彩色或单色；默认 Windows 11 用单色、Windows 10 用彩色。

### English

- **With an iPhone set to Contacts Only, the PC kept "looking" and never said why** ([#205](https://github.com/zheznanohana/nekodrop/issues/205), thanks @fxzxken for the logs): the PC did find the iPhone, but it gives its name only to devices it knows, so it is never listed. The engine knew; the window did not say. The radar now asks to set that device's AirDrop to Everyone for 10 Minutes.
- **The diagnostic report did not fully hide user and device names** ([#205](https://github.com/zheznanohana/nekodrop/issues/205)): a user folder with a space was hidden only up to the space, the JSON-escaped paths and 8.3 short names in the engine log not at all, and nearby devices' names (usually their owners') were written as they are. The whole folder name, the account name and device names are now replaced. **If you have posted a report before, you may want to check it and remove the attachment.**
- **Tray icon in colour or one colour (Windows 11 defaults to a one-colour cat)** ([#207](https://github.com/zheznanohana/nekodrop/issues/207), thanks @mhh996378373 for the idea): like the system's own tray icons, white on a dark taskbar and black on a light one, following theme changes. Settings > General > Tray icon picks colour or one colour; by default Windows 11 gets the one-colour cat and Windows 10 the coloured icon.

这些改动只在 CI 和本地自测中验证过，没有在真机上测试 / These changes have been checked in CI and local self-tests only, not on real hardware.

---

## v2.5.2 (Preview / 预览版)

### 中文

- **安装包和内存瘦身**（[#185](https://github.com/zheznanohana/nekodrop/issues/185)，感谢 @fysdm）：
  - 服务和客户端共用一份 .NET 8 运行时，不再各自打包一份压缩的单文件程序；Windows 可以直接映射共用的程序集，不必解压进私有内存（[#191](https://github.com/zheznanohana/nekodrop/pull/191)）。
  - 快速分享和华为分享共用一份 cryptography/cffi/pycparser（[#188](https://github.com/zheznanohana/nekodrop/pull/188)），内置 Python 去掉了没用到的 sqlite3 等约 2.4 MB 文件（[#189](https://github.com/zheznanohana/nekodrop/pull/189)），签名工具只在安装时使用、不再留在安装目录（[#187](https://github.com/zheznanohana/nekodrop/pull/187)）。升级时会清理旧版本留下的这些文件。
  - 主面板隐藏后空闲一段时间（没有传输、没有打开的对话框），会释放窗口以归还内存，再次打开时重建（[#190](https://github.com/zheznanohana/nekodrop/pull/190)）。
- **执行过「恢复 Windows Wi-Fi」后，再升级安装报错**（[#199](https://github.com/zheznanohana/nekodrop/pull/199)，感谢 @LiGonghao3）：恢复脚本会把 nekodrop 服务设为禁用，之前升级时安装器强行启动它而失败。现在保持禁用、安装完成，并提示如何在 Windows「服务」里重新启用。顺带修复了重装到带空格的目录时服务路径缺少引号的问题。
- **新增可选：让 Clash 客户端跟随 nekodrop 的 Wi-Fi**（[#196](https://github.com/zheznanohana/nekodrop/pull/196)，感谢 @Futaoj）：「同时上网」模式下 Clash TUN 可能选错出口网卡，网卡还给 Windows 后又一直绑着旧网卡。安装时勾选「在 Clash 客户端中跟随 nekodrop Wi-Fi」后，会自动切换 FlClash、Clash Verge Rev 或 mihomo 的出口网卡，还回网卡时恢复原设置。**默认关闭**，开始菜单里也可以单独开关。它与服务、客户端共用运行时，安装包只多约 0.8 MB。

### English

- **A smaller install and less memory** ([#185](https://github.com/zheznanohana/nekodrop/issues/185), thanks @fysdm):
  - The service and the client share one .NET 8 runtime instead of each shipping a compressed single-file bundle, so Windows maps the shared assemblies instead of unpacking them into private memory ([#191](https://github.com/zheznanohana/nekodrop/pull/191)).
  - Quick Share and Huawei Share share one copy of cryptography/cffi/pycparser ([#188](https://github.com/zheznanohana/nekodrop/pull/188)), the embedded Python drops about 2.4 MB of unused files such as sqlite3 ([#189](https://github.com/zheznanohana/nekodrop/pull/189)), and the signing tools are used during setup only and no longer left in the install folder ([#187](https://github.com/zheznanohana/nekodrop/pull/187)). Updates remove what older versions left behind.
  - Once the hidden main panel has been idle (no transfer, no open dialog), its window is released to give memory back and rebuilt when opened again ([#190](https://github.com/zheznanohana/nekodrop/pull/190)).
- **Updating failed after "restore Windows Wi-Fi"** ([#199](https://github.com/zheznanohana/nekodrop/pull/199), thanks @LiGonghao3): the restore script disables the nekodrop service, and the installer then failed trying to start it. It now leaves the service disabled, finishes, and says how to enable it again in Windows Services. Also fixes a service path that lost its quotes when installed to a folder with spaces.
- **New, optional: Clash clients follow nekodrop's Wi-Fi** ([#196](https://github.com/zheznanohana/nekodrop/pull/196), thanks @Futaoj): in Concurrent mode Clash TUN could pick the wrong uplink, and stay bound to it after Windows took the card back. With "Follow nekodrop Wi-Fi in Clash clients" ticked in setup, FlClash, Clash Verge Rev or mihomo get their outbound interface switched automatically and restored when the card is handed back. **Off by default**; Start menu shortcuts turn it on or off. It shares the runtime with the service and client, adding about 0.8 MB.

这些改动只在 CI 和本地自测中验证过，没有在真机上完整测试安装和升级 / These changes have been checked in CI and local self-tests only, not with a full install and update on real hardware.

---

## v2.5.1 (Preview / 预览版)

### 中文

- **修复电脑往华为平板/手机发送时，对方一点「接收」电脑就显示失败**（[#172](https://github.com/zheznanohana/nekodrop/issues/172)，[#201](https://github.com/zheznanohana/nekodrop/pull/201)，感谢 @Futaoj 修复、@XKaiZzzz 反复提供日志）：发送前要把连接切到非阻塞模式，Windows 上这一步一直失败，连接随即断开，日志里只剩 `BrokenPipeError`。连不上对方时的原因（错误类型、地址类型，不含地址本身）现在也会写进日志。
- **修复安卓互传（MTA）接收中断后，下载目录里留下不完整的文件**（[#200](https://github.com/zheznanohana/nekodrop/pull/200)，感谢 @Futaoj）：文件先写到临时文件，收完并核对长度后再改成正式文件名。传输中断或取消时不再留下看起来完整、其实只收了一半的文件，也不会占用原文件名。
- **诊断：不再误报 AirDrop 接收端口全被占用**（[#197](https://github.com/zheznanohana/nekodrop/pull/197)，感谢 @Futaoj）：接收端会在 27 个端口里依次尝试，只有一部分被 Hyper-V/WinNAT 保留时，服务日志和诊断报告不再说「手机无法发送」，只说明占用了几个。
- **诊断：更准确地识别网卡**（[#198](https://github.com/zheznanohana/nekodrop/pull/198)，感谢 @Futaoj）：能认出 PCI ID 为 `14C3:6639` 的 MT7927（目前不支持），不再把 5G 蜂窝模块当成 Wi-Fi 网卡，诊断报告和安装器使用同一份支持列表（包括实验性支持的 BE200）。
- AMD RZ717（MT7925）经用户实测双向 AirDrop 正常（[#195](https://github.com/zheznanohana/nekodrop/issues/195)，感谢 @habadake）。

### English

- **Fix sending to a Huawei tablet or phone failing the moment it accepts** ([#172](https://github.com/zheznanohana/nekodrop/issues/172), [#201](https://github.com/zheznanohana/nekodrop/pull/201), thanks @Futaoj for the fix and @XKaiZzzz for the logs): the connection is switched to non-blocking mode before sending, and on Windows that step always failed, so the connection dropped and the log only showed `BrokenPipeError`. When the receiver can't be reached, the reason (error type and kind of address, never the address) is now logged.
- **Fix an interrupted Android Share (MTA) receive leaving a partial file in Downloads** ([#200](https://github.com/zheznanohana/nekodrop/pull/200), thanks @Futaoj): each file is written to a temporary file and renamed once its length checks out. A cancelled or broken transfer no longer leaves a half-received file that looks complete or takes the file's name.
- **Diagnostics: no more false "all AirDrop ports are taken" warning** ([#197](https://github.com/zheznanohana/nekodrop/pull/197), thanks @Futaoj): the receiver tries 27 ports in turn. When Hyper-V/WinNAT reserves only some of them, the service log and the report say how many, instead of saying phones can't send.
- **Diagnostics: better card detection** ([#198](https://github.com/zheznanohana/nekodrop/pull/198), thanks @Futaoj): the MT7927 with PCI ID `14C3:6639` is recognized (not supported yet), 5G cellular modems are no longer listed as Wi-Fi cards, and the report uses the installer's support list (including the experimental BE200).
- AMD RZ717 (MT7925) is confirmed working both ways by a user ([#195](https://github.com/zheznanohana/nekodrop/issues/195), thanks @habadake).

华为分享和 MTA 的修复只在本地回环和自测中验证过，没有在华为/安卓真机上测试 / The Huawei Share and MTA fixes have only been checked with loopback tests and self-tests, not on Huawei or Android devices.

---

## v2.5.0 (Stable / 稳定版)

### 中文

- 修复电脑上没有厂商 Wi-Fi 驱动时网卡还不回 Windows、只提示「run give-card.ps1」的 bug：现在会去驱动库里找厂商驱动，真的没有就直接说明要装驱动
- 修复 Windows 10 上「恢复 Windows Wi-Fi」和卸载找不到厂商驱动、删不掉 nekodrop 旧驱动的 bug
- 新增 AMD RZ717（MediaTek MT7925，14C3:0717）支持（[#195](https://github.com/zheznanohana/nekodrop/issues/195)）
- 诊断报告列出驱动库里这张网卡的厂商驱动
- MT7922 因内存完整性启动失败时，日志里给出提示（[#192](https://github.com/zheznanohana/nekodrop/issues/192)）
- 华为分享发送连不上对方时，日志写明原因（[#172](https://github.com/zheznanohana/nekodrop/issues/172)）

### English

- Fix the card not going back to Windows when the PC has no vendor Wi-Fi driver (it only said "run give-card.ps1"): the driver store is searched, and when there is no driver at all nekodrop says to install one
- Fix "restore Windows Wi-Fi" and uninstall on Windows 10 not finding the vendor driver or removing nekodrop's old driver packages
- Add AMD RZ717 (MediaTek MT7925, 14C3:0717) support ([#195](https://github.com/zheznanohana/nekodrop/issues/195))
- The diagnostic report lists the card's vendor driver packages in the driver store
- When MT7922 bring-up fails under Memory Integrity, the log says so ([#192](https://github.com/zheznanohana/nekodrop/issues/192))
- When Huawei Share cannot connect to the receiver, the log says why ([#172](https://github.com/zheznanohana/nekodrop/issues/172))

RZ717 和 Windows 10 驱动库部分没有在真机上测过 / RZ717 and the Windows 10 driver-store path are not yet run on real hardware.

---

## v2.4.11 (Preview / 预览版)

### 中文

- **Windows 分享里的链接、文字和图片也能用 nekodrop 发送**（[#167](https://github.com/zheznanohana/nekodrop/issues/167)，感谢 @mea0080 提议、@Benson5650 提供思路）：以前分享入口只接收文件，在 Edge 里右键 →「分享」选 nekodrop 什么也不会发生。现在链接存成一个 .txt（网页标题和网址），文字存成 .txt，图片按原格式存成文件，再按原来的方式发送。分享文件的行为不变。临时文件放在 `%TEMP%
ekodrop-share`，一天后清理。升级后首次启动会重新注册分享入口。
- **诊断：华为分享拒绝设备时写明地址类型**（[#146](https://github.com/zheznanohana/nekodrop/issues/146)）：发送方的地址不是私有局域网地址（如 `100.64.x.x` 运营商/校园网地址或公网地址），或不在选中的局域网里时，以前日志只有 `discovery_address ValueError`。现在会写明是哪一类，不含地址本身。

### English

- **Links, text and pictures from Windows' Share sheet can be sent with nekodrop** ([#167](https://github.com/zheznanohana/nekodrop/issues/167), thanks @mea0080 for the idea and @Benson5650 for the approach): the share target took only files, so Edge's right-click → Share → nekodrop did nothing. A link is now written to a .txt (page title and URL), text to a .txt, and a picture to a file in its own format, then sent the usual way. Sharing files works as before. The files go to `%TEMP%
ekodrop-share` and are cleared after a day. The share target is registered again on the first start after the update.
- **Diagnostics: Huawei Share says what kind of address it refused** ([#146](https://github.com/zheznanohana/nekodrop/issues/146)): when a sender is not on a private LAN address (a `100.64.x.x` carrier/campus address or a public one) or not on the selected LAN, the log said only `discovery_address ValueError`. It now names the kind, without the address.

---

## v2.4.10 (Preview / 预览版)

### 中文

- **iPhone 在 44 / 149 信道间来回报告时，电脑跟着换信道，把正在等待的传输弄丢**（[#122](https://github.com/zheznanohana/nekodrop/issues/122)）：iPhone 的 AWDL 本来就轮流使用 44 和 149，电脑在当前信道上一直能听到它，但只要它连续 15 秒报告另一个信道，电脑就重启无线跳过去。结果 iPhone 显示「等待中」而电脑没有弹出接收提醒，换过去后还要等几十秒才重新找到对方。现在只要当前信道上还持续收到 AWDL 帧就不跳；当前信道安静 10 秒、或对方连续 2 分钟都在另一个信道时才跳。
- **MT7925 空闲时 CPU 占用高**（[#181](https://github.com/zheznanohana/nekodrop/pull/181)，感谢 @Benson5650）：没有传输时，radio 和 awdld 各自一直占着一个线程忙等。现在空闲时会休眠，作者实测待机 CPU 从约 7.3% 降到约 0.14%；主面板或发送窗口打开、或正在传输和切信道时仍保持快速响应。省电轮询只对 MT7925 生效。
- **新增 Intel BE201（`8086:A840`，Wi-Fi 7，CNVi）实验性支持，按需模式**（[#165](https://github.com/zheznanohana/nekodrop/issues/165)，感谢 @Zhanyuanium，[#182](https://github.com/zheznanohana/nekodrop/pull/182)）：沿用 AX203 的集成 CNVi 启动流程和 BE200 的 FM 射频 / MLD 路径，固件为 linux-firmware 的 `iwlwifi-bz-b0-fm-c0-100`（内嵌 PNVM）。只有 `A840` 走新路径，其他网卡不受影响。同一 ID 的 BE211（WH 射频）固件不同，安装器会按设备名拒绝。已在一台真机上验证与 iPhone、Mac 双向 AirDrop 可用（发送约 2–4 MB/s，接收最高约 8 MB/s，MLD 路径还没有 A-MPDU）；同时连 Wi-Fi 还没有试，欢迎提交诊断报告。

### English

- **The PC followed the iPhone back and forth between channels 44 and 149 and lost a pending transfer** ([#122](https://github.com/zheznanohana/nekodrop/issues/122)): an iPhone's AWDL visits both 44 and 149, and the PC kept hearing it on its own channel, yet whenever the iPhone named the other channel for 15 s the PC restarted its radio to follow. The iPhone then showed "Waiting" with no prompt on the PC, and after the move it took tens of seconds to find the iPhone again. The PC now stays while AWDL frames keep arriving on its channel, and hops only once its channel has been quiet for 10 s or the peer has named the other channel for 2 minutes.
- **High idle CPU on MT7925** ([#181](https://github.com/zheznanohana/nekodrop/pull/181), thanks @Benson5650): with no transfer, the radio and awdld each kept a thread busy. They now sleep when idle (measured idle CPU fell from about 7.3% to about 0.14%) and stay fully responsive while the main panel or share sheet is open, during transfers and around channel switches. The idle polling change applies to MT7925 only.
- **Experimental Intel BE201 (`8086:A840`, Wi-Fi 7, CNVi), on demand** ([#165](https://github.com/zheznanohana/nekodrop/issues/165), thanks @Zhanyuanium, [#182](https://github.com/zheznanohana/nekodrop/pull/182)): the AX203's integrated-CNVi boot with the BE200's FM radio / MLD path, using linux-firmware's `iwlwifi-bz-b0-fm-c0-100` (PNVM embedded). Only `A840` takes the new path; other cards are unchanged. BE211 (WH radio) shares the ID but needs other firmware, so the installer refuses it by device name. AirDrop verified both ways with an iPhone and a Mac on one real PC (sending about 2–4 MB/s, receiving up to about 8 MB/s; the MLD path has no A-MPDU yet); Concurrent has not been tried; diagnostic reports welcome.

---

## v2.4.9 (Preview / 预览版)

### 中文

- **网络模式菜单点一下就关、切换时界面卡住**（[#173](https://github.com/zheznanohana/nekodrop/pull/173)，感谢 @Futaoj）：主界面的模式菜单现在点选后保持打开，立即显示选中的模式，底部实时显示服务的进度、就绪、回退或失败。切换请求在后台发送，旧的 AirDrop 引擎也在后台退出，界面不再卡最多 3 秒。托盘、设置、雷达和 Wi-Fi 窗口共用同一个待定选择，以最后一次为准。
- **任务栏在屏幕顶部时，面板仍从底部弹出**（[#176](https://github.com/zheznanohana/nekodrop/issues/176)）：主面板现在贴着任务栏所在的一侧弹出（顶部、底部、左右两侧，包括自动隐藏的任务栏），动画方向也跟着变；托盘右键菜单在任务栏在顶部时向下展开。
- **AWDL 地址每次启动都变，Mac 上出现多个同名电脑、电脑之间互传连不上**（[#168](https://github.com/zheznanohana/nekodrop/pull/168)，感谢 @sh17632，[#142](https://github.com/zheznanohana/nekodrop/issues/142)）：现在同一次开机内 AWDL 地址保持不变，对方的邻居表和 mDNS 缓存不会指向已经失效的地址；重启 Windows 后地址会换，不会被长期追踪。
- **Hyper-V/WinNAT 占用了 AirDrop 端口时没有提示**（[#174](https://github.com/zheznanohana/nekodrop/pull/174)，感谢 @sh17632，[#170](https://github.com/zheznanohana/nekodrop/issues/170)）：服务启动时（在后台）检查系统保留的端口段，命中 AirDrop 的 8770–8779 时在日志和诊断报告里写明原因和管理员命令。不会自动改系统配置。
- **Intel 网卡可锁定内存不足时，DMA 传输环启动失败**（[#175](https://github.com/zheznanohana/nekodrop/pull/175)，感谢 @sh17632，#170）：剩余内存不够一整步时，先用剩下的（至少 4 MiB）再试一次才放弃。
- **保存无线配置失败时后台服务崩溃**（[#179](https://github.com/zheznanohana/nekodrop/pull/179)，感谢 @LiGonghao3）：配置文件暂时写不进去（拒绝访问或 I/O 错误）时只记日志，服务继续运行，下次再保存。
- **诊断：TX Block Ack 协商失败时记录双方的请求/应答次数**（[#177](https://github.com/zheznanohana/nekodrop/pull/177)，感谢 @sh17632，[#88](https://github.com/zheznanohana/nekodrop/issues/88)）。

### English

- **The network mode menu closed on every click and the UI froze while switching** ([#173](https://github.com/zheznanohana/nekodrop/pull/173), thanks @Futaoj): the main window's mode menu now stays open, shows the chosen mode at once, and its footer follows the service's progress, readiness, fallback or failure. Mode changes are sent in the background and the old AirDrop engine exits off the UI thread, so the window no longer stalls for up to 3 s. The tray, settings, radar and Wi-Fi window share one pending choice; the newest wins.
- **The panel opened from the bottom with the taskbar at the top** ([#176](https://github.com/zheznanohana/nekodrop/issues/176)): the main panel now opens next to the taskbar's side (top, bottom, left or right, auto-hide included) and animates from that side; the tray menu opens downwards under a top taskbar.
- **A new AWDL address on every start: Macs listed the PC several times and PC-to-PC transfers failed** ([#168](https://github.com/zheznanohana/nekodrop/pull/168), thanks @sh17632, [#142](https://github.com/zheznanohana/nekodrop/issues/142)): the AWDL address now stays the same for one Windows boot, so peers' neighbour and mDNS caches stay valid; it changes after a reboot, so the PC cannot be followed for long.
- **No hint when Hyper-V/WinNAT reserved AirDrop's ports** ([#174](https://github.com/zheznanohana/nekodrop/pull/174), thanks @sh17632, [#170](https://github.com/zheznanohana/nekodrop/issues/170)): the service checks Windows' excluded port ranges at start (in the background) and, when one covers 8770–8779, says why and gives the administrator commands in the log and the diagnostic report. It changes nothing on its own.
- **Intel DMA ring start-up failed when little memory could be locked** ([#175](https://github.com/zheznanohana/nekodrop/pull/175), thanks @sh17632, #170): when less than a full step is left, the radio takes what remains (at least 4 MiB) and tries once more before giving up.
- **The service crashed when the config file could not be saved** ([#179](https://github.com/zheznanohana/nekodrop/pull/179), thanks @LiGonghao3): an access-denied or I/O error while saving is now logged and the service keeps running; the next save tries again.
- **Diagnostics: TX Block Ack failures now log both sides' request/answer counts** ([#177](https://github.com/zheznanohana/nekodrop/pull/177), thanks @sh17632, [#88](https://github.com/zheznanohana/nekodrop/issues/88)).

---

## v2.4.8 (Preview / 预览版)

### 中文

- **Apple ID 登录到最后一步报「key.pk8.der: 拒绝访问 (os error 5)」**（[#166](https://github.com/zheznanohana/nekodrop/issues/166)）：登录成功、证书也签好了，保存身份时却失败，每次重试都一样。原因是保存前要把身份文件夹限制为只有当前用户和系统能读，之前按 Windows 用户名授权；如果用户名和电脑名相同（或和别的账户、组重名），权限就给错了对象，你自己反而被锁在文件夹外。现在按账户 SID 授权，万一还写不进去就恢复文件夹的默认权限再保存。再登录一次即可，已经被锁住的文件夹也会自动修好。
- **接收大文件时，链路短暂停顿 30 秒就整个作废**（[#169](https://github.com/zheznanohana/nekodrop/pull/169)，感谢 @sh17632）：一个 184 MB 的上传收到一大半后静默了 30 秒，接收端就放弃了，已收到的全部丢掉。现在等待改为 120 秒，AWDL 链路偶尔卡一下不再毁掉整个大文件。

### English

- **Apple ID sign-in failed at the very end with "key.pk8.der: Access is denied (os error 5)"** ([#166](https://github.com/zheznanohana/nekodrop/issues/166)): the sign-in and the certificate went through, then saving the identity failed, every time. Before saving, the identity folder is limited to the current user and SYSTEM; that used to be granted by the Windows user name, and when the user name equals the computer name (or another account's or group's), the grant went to the wrong principal and locked the user out. It is now granted by the account's SID, and if the folder still can't be written its default permissions are restored before saving. Signing in again is enough; an already locked folder is repaired.
- **A large incoming file was thrown away after a 30 s stall** ([#169](https://github.com/zheznanohana/nekodrop/pull/169), thanks @sh17632): a 184 MB upload went quiet for 30 s most of the way through, and the receiver gave up and dropped everything it had. The receiver now waits 120 s, so a brief AWDL hiccup no longer ruins a big transfer.

---

## v2.4.7 (Preview / 预览版)

### 中文

- **MT7925 暂停/恢复 AirDrop 时不再断网**（[#163](https://github.com/zheznanohana/nekodrop/pull/163)，感谢 @Futaoj）：以前暂停 AirDrop 会把网卡交还 Windows，重新联网要十几秒；现在同时连 Wi-Fi 模式下暂停只停 AirDrop，Wi-Fi 一直在线，恢复也只要几十毫秒。选「按需」才会把网卡交还 Windows。
- **电脑上插着 USB 无线网卡等其他网卡时，同时连 Wi-Fi 模式连不上网**（#163）：现在按 PCI 设备找 Windows 的 Wi-Fi 接口，按设备身份找 nekodrop 自己的 TAP 适配器，不再被其他虚拟网卡或 USB 网卡的名字、MAC 地址弄混；还原已保存的 Wi-Fi 时也只还原到这张网卡上。
- **AWDL 网卡偶尔初始化失败，iPhone 发现不了电脑**（[#164](https://github.com/zheznanohana/nekodrop/pull/164)，感谢 @CaoLiang114）：Windows 给新建的 awdl0 接口挂 IPv6 协议栈时可能晚一点，期间返回错误 1168，之前直接失败。现在整个 IPv6 配置在 10 秒内重试，并记录日志。
- **网卡只能连 5 GHz、而 Windows 连的是只有 2.4 GHz 的网络时，电脑直接断网**（[#162](https://github.com/zheznanohana/nekodrop/issues/162)）：MT7922 等网卡在同时连 Wi-Fi 模式下只能连 5 GHz。如果找不到同名的 5 GHz 热点，现在会把网卡交还 Windows、改用按需模式，主界面显示原因，电脑保持联网。

### English

- **MT7925 stays online when AirDrop is paused or resumed** ([#163](https://github.com/zheznanohana/nekodrop/pull/163), thanks @Futaoj): pausing used to hand the card back to Windows, and getting online again took over ten seconds. In Concurrent mode pausing now stops only AirDrop and the Wi-Fi station stays up; resuming takes tens of milliseconds. Choosing On demand hands the card back.
- **Concurrent mode offline with a second (e.g. USB) Wi-Fi adapter present** (#163): Windows' Wi-Fi interface is now found by the card's PCI instance and nekodrop's TAP adapter by device identity, so other virtual or USB adapters' names and MAC addresses no longer confuse it; saved networks are restored to this card's interface only.
- **The AWDL interface sometimes failed to come up, so the iPhone couldn't see the PC** ([#164](https://github.com/zheznanohana/nekodrop/pull/164), thanks @CaoLiang114): Windows can attach IPv6 to the new awdl0 adapter a moment late and answer error 1168 meanwhile, which used to fail at once. The whole IPv6 setup now retries for up to 10 s, with log lines.
- **A 5 GHz-only card left the PC offline on a 2.4 GHz-only network** ([#162](https://github.com/zheznanohana/nekodrop/issues/162)): in Concurrent mode cards such as the MT7922 join 5 GHz only. When Windows' network has no 5 GHz access point, nekodrop now gives the card back to Windows and runs AirDrop on demand, shows why in the main window, and the PC stays online.

---

## v2.4.6 (Preview / 预览版)

### 中文

- **安装包开始做代码签名**：发布版的安装程序由 [SignPath Foundation](https://signpath.org) 签名（目前用测试证书，正式证书到位后切换）。以后推送版本 tag 就会自动构建、签名并发布。
- **Apple ID 登录：等待 Apple 签发证书时断网不再导致登录失败**（[#155](https://github.com/zheznanohana/nekodrop/issues/155)）：此前在等待证书签发的这一两分钟里网络中断一下，整个登录就失败了，需要从头再来。现在取证书遇到网络错误或 Apple 服务器 5xx 时，会每 15 秒再试一次，最多再试 4 次。
- **网卡交还 Windows 后保存的 Wi-Fi 密码丢失**（[#157](https://github.com/zheznanohana/nekodrop/issues/157)）：恢复已保存网络时，Windows 有时拒收加密保存的密码（错误 50，KEY_MISMATCH），这个网络就恢复不回来，只能重新输入密码。现在会在服务里把密码解密后重新交给 Windows，由 Windows 重新加密保存。
- **iPhone 能看到电脑、却怎么也传不过去**（[#30](https://github.com/zheznanohana/nekodrop/issues/30)）：电脑发往 iPhone 的数据，目标 MAC 是从 iPhone 的 IPv6 本地链路地址推出来的；如果 iPhone 实际用的 AWDL MAC 跟地址对不上，这些数据就全被丢掉，表现是互相能发现，但每次连接都超时。现在会记住 iPhone 实际发包用的 MAC，回包发到那里，并在日志里记一行。
- **按需模式下 iPhone 在旁边时网卡一直不还给 Windows**（[#153](https://github.com/zheznanohana/nekodrop/issues/153)、[#157](https://github.com/zheznanohana/nekodrop/issues/157)）：iPhone 的 AWDL 开着时会不停发 mDNS 等组播包，之前这些包被当成正在传输，空闲计时一直被重置。现在只有发给本机的数据才算传输。

### English

- **The installer is now code-signed**: release installers are signed through [SignPath Foundation](https://signpath.org) (a test certificate for now, the real one once it is issued). Pushing a version tag now builds, signs and publishes the release on its own.
- **Apple ID sign-in no longer fails over a network blip while Apple signs the certificate** ([#155](https://github.com/zheznanohana/nekodrop/issues/155)): a short drop during the minute or two of waiting used to end the sign-in, and it had to start over. Fetching the certificate now retries network errors and 5xx answers every 15 s, up to 4 more times.
- **Saved Wi-Fi passwords lost after the card goes back to Windows** ([#157](https://github.com/zheznanohana/nekodrop/issues/157)): when restoring saved networks, Windows sometimes refused a network's protected key (error 50, KEY_MISMATCH), and the password had to be typed again. The service now decrypts the key and hands it to Windows, which encrypts it again.
- **An iPhone that sees the PC but can't send anything** ([#30](https://github.com/zheznanohana/nekodrop/issues/30)): the destination MAC for frames to an iPhone was taken from its IPv6 link-local address, so when the AWDL MAC the iPhone actually uses didn't match it, every frame was dropped: the two found each other, but every connection timed out. The MAC each iPhone really sends from is now learned and replies go there, with one log line when it differs.
- **On demand kept the card from Windows while an iPhone was nearby** ([#153](https://github.com/zheznanohana/nekodrop/issues/153), [#157](https://github.com/zheznanohana/nekodrop/issues/157)): an iPhone with AWDL up keeps sending mDNS and other multicast, which was taken as a transfer and kept resetting the idle timer. Only data addressed to this PC counts now.

---

## v2.4.5 (Preview / 预览版)

> v2.4.4 未单独发布，内容并入本版。 / v2.4.4 was not released on its own; its changes are in this release.

### 中文

- **Intel BE200**（[#153](https://github.com/zheznanohana/nekodrop/issues/153)，感谢 [@hongshisama](https://github.com/hongshisama) 的第一份 BE200 真卡日志）：
  - 按需模式下 iPhone 发给电脑只有约 6 KB/s：和 AX203 一样，BE200 固件的接收聚合会话会卡住。现在整个 Bz 系列都拒绝对方的聚合请求，改为单帧接收。
  - 同时模式下建立上网连接会让固件崩溃：修好之前，BE200 改为按需方式运行（选「同时」也按需工作）。
  - 固件出错后切换模式也无法恢复、只能重启服务：现在切换模式就能重新开始。
- **MT7925（E138）启动更稳**：下载 ROM 补丁前先检查整张分段表，查询网卡能力时只认对应的数据回复（[#150](https://github.com/zheznanohana/nekodrop/pull/150)、[#152](https://github.com/zheznanohana/nekodrop/pull/152)，感谢 [@Futaoj](https://github.com/Futaoj)）。只影响 MT7925，尚待实机验证。
- **代理软件（FlClash / mihomo）排障说明**：只靠 nekodrop 上网时如何把出口设为 nekodrop 网卡（[#151](https://github.com/zheznanohana/nekodrop/pull/151)，感谢 [@Futaoj](https://github.com/Futaoj)）。
- **AX210 / AX211 并发模式下 AirDrop 反复中断**（[#122](https://github.com/zheznanohana/nekodrop/issues/122)）：iPhone 的 AWDL 信道在 44 和 149 之间来回切时，服务每切一次就重启一次 radio，传输中途断掉、端口 8771 也会短暂绑定失败。现在对端信道要稳定 15 秒、radio 启动满 45 秒后才会跟着换信道。
- **Arrow Lake（`8086:7740`）上的 Intel AX211 可以用了（实验性）**（[#30](https://github.com/zheznanohana/nekodrop/issues/30)）：这一代 CNVi 的 Bz MAC 配 GF 射频，以前只移植了 HR（AX203），现在加上 `iwlwifi-bz-b0-gf-a0-100` 固件和 PNVM。同一 ID 下的 Intel Wi-Fi 7（CNVi）网卡仍不支持，安装器会直接说明。
- **诊断报告里纯数字的 Wi-Fi 名称不再误伤日期**：SSID 是「202」这类数字或符号时，以前会把日志里的日期、时间一起换成占位符，现在只替换引号里或行尾冒号后的名称；其他 SSID 只在前后不是字母数字时替换。
- **一键回退在安全模式下可用**（[#72](https://github.com/zheznanohana/nekodrop/issues/72)）：`restore.cmd` 改用 `fltmc` 判断管理员权限，没有参数时不再给 PowerShell 传空的 `-ArgumentList`；`restore.ps1` 在找不到网卡时也会删掉 nekodrop 的驱动包。
- **RTL8852CE：4 GiB 以下内存不够时 radio 起不来**（[#148](https://github.com/zheznanohana/nekodrop/issues/148)）：低地址 DMA 页改为成批申请（256 MiB 起逐步减半到 4 MiB），凑够为止，同时给系统保留 256 MiB 空闲内存，最多试 2 次，和 MediaTek 后端的做法一致。
- **华为分享**（[#146](https://github.com/zheznanohana/nekodrop/issues/146)）：被拒绝的发现记录现在会在日志里写明原因（业务类型、IP 是否一致等，不含地址），方便判断对方是不是华为分享设备。Quick Share 选择本机地址时跳过 Hyper-V、VMware、VirtualBox、WSL 虚拟网卡。
- **Intel 联网 Block Ack、MediaTek DMA 与发送修复**（[#149](https://github.com/zheznanohana/nekodrop/pull/149)，感谢 [@Benson5650](https://github.com/Benson5650)）：Intel 后端没有可用聚合队列时不再协商发送聚合，AP 已答应的会补发 DELBA；MediaTek 大内存电脑上 4 GiB 以下 DMA 页的搜索更可靠；MT7925 等待 MCU 回复期间的 TX-free 报告走正常处理路径，队列卡住时重启 radio；MediaTek 联网 QoS 帧统一走固件速率路径；并发模式切信道前先暂停联网发送并等待发完。对 MT7902（[#94](https://github.com/zheznanohana/nekodrop/issues/94)）和 MT7922（[#66](https://github.com/zheznanohana/nekodrop/issues/66)）的断流问题可能有帮助，等待实机反馈。
- **受限 TEMP 目录下蓝牙信标编译失败**（[#140](https://github.com/zheznanohana/nekodrop/pull/140)，感谢 [@CaoLiang114](https://github.com/CaoLiang114)）：信标辅助代码改在本用户 Local AppData 下的临时目录编译，`TEMP` 指向 `C:\WINDOWS\TEMP` 时也能正常广播。
- **已登录的校园网不再反复弹出登录页**（[#147](https://github.com/zheznanohana/nekodrop/pull/147)，感谢 [@Futaoj](https://github.com/Futaoj)）：改为在 Wi-Fi 窗口里提供「打开登录页」按钮，只有点了才打开浏览器；连接状态读取 Windows 对 nekodrop 网卡的判断。

### English

- **Intel BE200** ([#153](https://github.com/zheznanohana/nekodrop/issues/153), thanks to [@hongshisama](https://github.com/hongshisama) for the first BE200 hardware log):
  - iPhone to PC crawled at about 6 KB/s on demand: as on AX203, the BE200 firmware's receive aggregation sessions stall. Every Bz card now declines the peer's aggregation requests and receives single frames.
  - Setting up the Concurrent station crashed the firmware: until that is fixed, BE200 runs on demand (Concurrent works on demand).
  - After a firmware error, changing the mode did not recover and only restarting the service did: changing the mode now starts again.
- **MT7925 (E138) start-up:** the ROM patch section table is checked as a whole before download, and the NIC capability query waits for its own data reply ([#150](https://github.com/zheznanohana/nekodrop/pull/150), [#152](https://github.com/zheznanohana/nekodrop/pull/152), thanks to [@Futaoj](https://github.com/Futaoj)). MT7925 only; awaiting hardware confirmation.
- **Proxy clients (FlClash / mihomo):** how to make nekodrop's adapter the outbound interface when it is the only uplink ([#151](https://github.com/zheznanohana/nekodrop/pull/151), thanks to [@Futaoj](https://github.com/Futaoj)).
- **AirDrop kept dropping on AX210 / AX211 in Concurrent mode** ([#122](https://github.com/zheznanohana/nekodrop/issues/122)): when the iPhone's AWDL channel flipped between 44 and 149, the service restarted the radio on every flip, cutting transfers and briefly failing the bind on port 8771. It now follows a peer channel only after it has held for 15 s and the radio has been up for 45 s.
- **Intel AX211 on Arrow Lake (`8086:7740`) works, experimentally** ([#30](https://github.com/zheznanohana/nekodrop/issues/30)): this CNVi generation pairs the Bz MAC with the GF radio, and only HR (AX203) was ported. The `iwlwifi-bz-b0-gf-a0-100` firmware and its PNVM are now included. Intel Wi-Fi 7 (CNVi) cards on the same id are still unsupported, and the installer says so.
- **The diagnostic report no longer masks dates for numeric Wi-Fi names**: an SSID such as "202" used to replace parts of dates and times in the log. Numeric or punctuation-only names are now replaced only between quotes or after a colon at the end of a line, and other names only where no letter or digit touches them.
- **One-click restore works in Safe Mode** ([#72](https://github.com/zheznanohana/nekodrop/issues/72)): `restore.cmd` checks for admin rights with `fltmc` and no longer passes an empty `-ArgumentList`; `restore.ps1` removes nekodrop's driver packages even when no card is found.
- **RTL8852CE radio failing to start when memory below 4 GiB is scarce** ([#148](https://github.com/zheznanohana/nekodrop/issues/148)): low DMA pages are now taken in batches (256 MiB halving down to 4 MiB) until there are enough, keeping 256 MiB free for Windows, with up to 2 attempts, as the MediaTek backends do.
- **Huawei Share** ([#146](https://github.com/zheznanohana/nekodrop/issues/146)): refused discovery records now log why (business type, whether the IP matches; no addresses), to tell whether the other device speaks Huawei Share at all. Quick Share skips Hyper-V, VMware, VirtualBox and WSL adapters when picking the local address.
- **Intel station Block Ack, MediaTek DMA and TX fixes** ([#149](https://github.com/zheznanohana/nekodrop/pull/149), thanks [@Benson5650](https://github.com/Benson5650)): the Intel backend no longer negotiates TX aggregation without a free aggregation queue and sends a DELBA if the AP already agreed; MediaTek's search for pages below 4 GiB is reliable on high-RAM PCs; MT7925 TX-free reports that arrive while waiting for an MCU reply go through the normal handler, and a stuck queue restarts the radio; MediaTek station QoS data takes the firmware-rate path; Concurrent mode pauses station TX and lets it drain before leaving the AP channel. This may help the MT7902 ([#94](https://github.com/zheznanohana/nekodrop/issues/94)) and MT7922 ([#66](https://github.com/zheznanohana/nekodrop/issues/66)) stalls; waiting for reports from real hardware.
- **Bluetooth beacon failing to compile with a restricted TEMP** ([#140](https://github.com/zheznanohana/nekodrop/pull/140), thanks [@CaoLiang114](https://github.com/CaoLiang114)): the beacon helpers compile in a per-run folder under Local AppData, so advertising works when `TEMP` points at `C:\WINDOWS\TEMP`.
- **No more repeated sign-in pages on an already signed-in campus network** ([#147](https://github.com/zheznanohana/nekodrop/pull/147), thanks [@Futaoj](https://github.com/Futaoj)): the Wi-Fi window offers an **Open sign-in page** button and the browser opens only on a click; connectivity comes from Windows' status for the nekodrop adapter.

---

## v2.4.3 (Preview / 预览版)

### 中文

- **新增华为分享（Huawei Share，实验性）**：在「设置 → 互传与中继」开启，默认关闭。和华为、鸿蒙手机及平板在同一局域网里双向收发文件，手机不需要另装应用；首次传输请在手机的华为分享中选择「所有人可见」，之后「仅分享过的设备可见」也可以。协议部分直接使用 [anDrop](https://github.com/TakeruF/androp)（GPL-3.0，作者在华为 Pura 70 / 鸿蒙 7 上实测双向传输）的华为分享代码，原样打包，由 nekodrop 新写的 Windows 适配层在独立进程里运行；感谢 anDrop 的作者。适配中修正了三处只在 Windows 上出现的问题（接收时对只读文件 fsync 失败、发送前文件快照永远判为"已改动"、子进程导入 asyncio 崩溃），anDrop 的协议测试在 Windows 上 61 项通过 60 项（剩下 1 项需要创建符号链接的权限）。**尚未在 Windows 上用华为设备实机验证**，有华为或鸿蒙设备的朋友欢迎反馈。新增防火墙规则：UDP 5684、TCP 38790–38819（仅本地子网）。
- 内部：Quick Share 和华为分享共用同一套局域网工作进程框架。

### English

- **New: Huawei Share (experimental)**, in Settings → Sharing & Relay, off by default. Send and receive files with Huawei and HarmonyOS phones and tablets on the same LAN, no phone app needed; set Huawei Share on the phone to Everyone for the first transfer, after that "Devices shared with" works too. The protocol code is [anDrop](https://github.com/TakeruF/androp)'s Huawei Share implementation (GPL-3.0; its author tested both directions on a Huawei Pura 70 with HarmonyOS 7), shipped unchanged and run in its own process by a new Windows adaptation in nekodrop; thanks to anDrop's author. The adaptation fixes three Windows-only problems (fsync on a read-only handle when receiving, the pre-send snapshot always seeing the file as changed, the send worker crashing on importing asyncio); anDrop's protocol tests pass 60 of 61 on Windows (the last one needs the right to create symlinks). **Not yet tested with a Huawei device on Windows**; reports from Huawei/HarmonyOS owners are welcome. New firewall rules: UDP 5684 and TCP 38790–38819, local subnet only.
- Internal: Quick Share and Huawei Share share one LAN worker framework.

---

## v2.4.2 (Stable / 稳定版)

### 中文

- **修复 Intel 网卡并发模式下长时间挂机后打不开网页（"找不到服务器 IP 地址"）**：radio 一直没把固件的组播过滤指向所连接的 AP，AP 发来的大部分组播帧（IPv6 路由通告、mDNS 等）都被固件丢掉了，只有 AWDL 监听处于混杂模式时才偶尔能收到一些。时间一长，Windows 从路由通告拿到的 IPv6 地址和 IPv6 DNS 就会过期；如果路由器的 IPv4 DNS 也不可用，网页就全部打不开，重连一次又暂时恢复。现在 Wi-Fi 连上后，组播过滤会指向这个 AP（和 Linux iwlwifi 的做法一致）。作者本机实测：收到的组播帧从每分钟约 4 个增加到约 56 个，周期性路由通告恢复正常。
- **数据面加速（实验性）收包重排不再永久丢包**：某个优先级（TID）的序号一旦跳回窗口之外（AP 重新编号，或在 AirDrop 信道上漏收了 DELBA），以前要等序号绕完一圈（4096 帧）才会恢复，对流量很少的 TID 来说可能是几个小时。现在会重新对齐窗口；一个会话空闲 5 秒以上，也会从下一帧重新开始。MT792x 的重排逻辑同步修复。
- 诊断：解密失败的帧会记录密钥索引和目标地址；健康日志新增收包重排的重复帧数和重新对齐次数。

### English

- **Fix web pages failing to load after a long idle on Intel cards in Concurrent mode ("server IP address could not be found")**: the radio never pointed the firmware's multicast filter at the joined AP, so most of the AP's group frames (IPv6 router advertisements, mDNS) were dropped and only some got through while the AWDL listener happened to be promiscuous. Over time Windows' IPv6 address and the IPv6 DNS server from the router advertisements expired, and when the router's IPv4 DNS was unusable too, nothing resolved until a reconnect. The filter now names the AP, as Linux iwlwifi does. On the author's PC multicast frames went from about 4 to about 56 a minute and periodic router advertisements arrive again.
- **Data-plane acceleration (experimental) receive reordering no longer drops a TID for good**: a frame far behind the window (the AP renumbered, or a DELBA was missed on the AWDL channel) used to be discarded as a duplicate for the next 4096 frames, hours on a quiet TID; the window now realigns, and a session idle for over 5 s restarts at its next frame. The MT792x reorder buffer gets the same fix.
- Diagnostics: undecryptable frames log their key id and destination; the health line counts reorder duplicates and realignments.

---

## v2.4.1 (Stable / 稳定版)

### 中文

- **Intel AX210 / AX211 / AX411 电脑 → iPhone 大幅提速**：A-MPDU 聚合发送此前在这一代网卡上从未真正生效（对端答应了聚合，但一个 Block Ack 都没收到，每帧单独等 ACK），根因是聚合发送环只有 128 项，固件攒不出聚合帧。现改为 256 项（与固件上限一致）。两台 AX211 真机实测：电脑 → iPhone 从 0.3–4 MB/s 提升到约 20 MB/s 和 **58 MB/s**。感谢 [@sh17632](https://github.com/sh17632) 定位并提交修复（[#133](https://github.com/zheznanohana/nekodrop/pull/133)，相关 [#132](https://github.com/zheznanohana/nekodrop/issues/132)、[#136](https://github.com/zheznanohana/nekodrop/issues/136)、[#109](https://github.com/zheznanohana/nekodrop/issues/109)）。只影响 AX210 家族的聚合发送环；其他 Intel 网卡原本就是 256，不受影响。内存紧张时聚合环分配失败会像以前一样退回单帧发送。
- **修复长时间挂机后断网、且一直恢复不了**（并发模式）：① Windows 睡眠唤醒后，服务会自动重启 radio（此前网卡已经丢了固件状态，radio 却还认为在连着，Wi-Fi 和 AirDrop 一直没反应，只能重启电脑）；② 网关以前回过 ping 的话，重新加入网络或重启 radio 之后会继续检测（此前重连后这个记录就被清掉，链路如果重连后还是坏的，就再也不会被发现）；③ radio 连续 20 秒收不到 AP 的任何帧就主动探测，60 秒仍没有就重新加入（例如路由器夜里自动换了信道，或在 AirDrop 信道上漏收了断开通知）。为 AirDrop 让出信道期间不计时。
- **MT7922 / MT792x：丢弃自己发出的 AWDL 帧**（[#137](https://github.com/zheznanohana/nekodrop/issues/137)）：网卡收到自己发出的帧时，此前会当成对端：节点同步到自己，并把自己的信道当成对端信道上报，每次都会触发完整的 WFSYS 重置。现在直接丢弃，并在 `rx:` 日志行里计数（`our own echoes`）。
- **MT7902 / MT7925 并发模式连上 Wi-Fi 约 1.5 秒后断流**：后端不支持聚合发送时不再向 AP 发起发送聚合协商；AP 已经答应但本地建不起来时补发 DELBA 撤销会话；单播 QoS 帧与广播帧统一序号和发送路径，加入网络时清零（[#139](https://github.com/zheznanohana/nekodrop/pull/139)，感谢 [@Futaoj](https://github.com/Futaoj)）。
- **MT7902 / MT7925 刚开机时 radio 起不来**（`DMA memory below 4 GiB: only N pages`）：查找 4 GiB 以下内存页时，搜索上限提高到可用内存的 85%，批次自适应，最多试 3 次（[#138](https://github.com/zheznanohana/nekodrop/pull/138)，感谢 [@Futaoj](https://github.com/Futaoj)）。
- **Intel Wi-Fi 联网数据面更稳**：Block Ack 拆除后，等待发送的队列会按顺序发完，不再让主循环空转；健康日志新增发送等待深度、丢弃数和重排超时计数（[#129](https://github.com/zheznanohana/nekodrop/pull/129)，感谢 [@GGBond-cer](https://github.com/GGBond-cer)）。
- **安装器**：从 PowerShell 7 启动时重置 PSModulePath，修复驱动签名和卸载证书失败；重装到新目录时同步更新服务的程序路径（[#131](https://github.com/zheznanohana/nekodrop/pull/131)，感谢 [@GGBond-cer](https://github.com/GGBond-cer)）。
- **自己编译的 awdld 不支持 `-H/-M` 时自动退回普通方式启动**，不再表现为"AirDrop 全坏"（[#134](https://github.com/zheznanohana/nekodrop/pull/134)，感谢 [@sh17632](https://github.com/sh17632)）。
- 设置里 Quick Share 一栏改成和其他互传选项一样的「实验性」标签样式。
- **使用说明新增「设备列表里看不到对方」排查顺序**：电脑能看到手机、手机也能发给电脑，但手机列表里没有电脑时，先重启那台苹果设备，再试关开蓝牙／Wi-Fi 等（[#135](https://github.com/zheznanohana/nekodrop/pull/135)，感谢 [@sh17632](https://github.com/sh17632)）。

### English

- **Much faster PC → iPhone on Intel AX210 / AX211 / AX411:** A-MPDU sending never actually worked on this family (the peer agreed to aggregation but no Block Ack ever came back, so every frame waited for its own ACK). The aggregation ring had only 128 entries, too shallow for the firmware to build an aggregate; it now has 256, the firmware maximum. On two AX211 machines PC → iPhone went from 0.3–4 MB/s to about 20 MB/s and **58 MB/s**. Thanks to [@sh17632](https://github.com/sh17632) for finding and fixing it ([#133](https://github.com/zheznanohana/nekodrop/pull/133); see also [#132](https://github.com/zheznanohana/nekodrop/issues/132), [#136](https://github.com/zheznanohana/nekodrop/issues/136), [#109](https://github.com/zheznanohana/nekodrop/issues/109)). Only the AX210 family's aggregation ring changes; other Intel cards already used 256. If memory is too tight for the larger ring, sending falls back to single frames as before.
- **Fix Wi-Fi going away after a long idle and never coming back** (Concurrent mode): (1) after Windows wakes from sleep the service restarts the radio, which used to keep believing it was connected while the card had lost its firmware state; (2) a gateway that once answered pings stays judged after a rejoin or radio restart, so a link that comes back broken is caught; (3) the radio probes the access point after 20 s without a single frame from it and rejoins after 60 s (an AP that moved channel overnight, or a deauthentication missed while on the AWDL channel). Time spent yielding to AirDrop does not count.
- **MT7922 / MT792x: drop our own AWDL frames heard back** ([#137](https://github.com/zheznanohana/nekodrop/issues/137)). Taken as a peer, they made the node sync to itself and report its own channel as the peer's, triggering a full WFSYS reset each time. They are now counted (`our own echoes` in the `rx:` line) and ignored.
- **MT7902 / MT7925 Concurrent mode lost all traffic about 1.5 s after joining:** no TX Block Ack request when the backend cannot aggregate, a DELBA when the AP accepted one we cannot set up, and one sequence counter and path for unicast QoS and broadcast data, reset on join ([#139](https://github.com/zheznanohana/nekodrop/pull/139), thanks [@Futaoj](https://github.com/Futaoj)).
- **MT7902 / MT7925 radio failing to start right after boot** (`DMA memory below 4 GiB: only N pages`): the search for low pages now scans up to 85% of available memory with adaptive batches and up to 3 attempts ([#138](https://github.com/zheznanohana/nekodrop/pull/138), thanks [@Futaoj](https://github.com/Futaoj)).
- **Steadier Intel station data path:** after Block Ack teardown the waiting TX queue drains in order instead of spinning the main loop, and the health line reports TX wait depth, drops and reorder timeouts ([#129](https://github.com/zheznanohana/nekodrop/pull/129), thanks [@GGBond-cer](https://github.com/GGBond-cer)).
- **Installer:** reset PSModulePath when started from PowerShell 7 (driver signing and certificate removal failed), and point the existing service at the new folder on reinstall ([#131](https://github.com/zheznanohana/nekodrop/pull/131), thanks [@GGBond-cer](https://github.com/GGBond-cer)).
- **A self-built awdld without `-H/-M` now starts on a single channel** instead of making AirDrop look completely broken ([#134](https://github.com/zheznanohana/nekodrop/pull/134), thanks [@sh17632](https://github.com/sh17632)).
- The Quick Share row in Settings now uses the same "experimental" badge layout as the other sharing options.
- **New troubleshooting steps for "a device does not appear in the list"** in the usage guide: when the PC sees the phone and the phone can send to the PC but never lists the PC, restart the Apple device first ([#135](https://github.com/zheznanohana/nekodrop/pull/135), thanks [@sh17632](https://github.com/sh17632)).

---

## v2.4.0 (Preview / 预览版)

### 中文

- **Android 快速分享（Quick Share，实验性）**：在「设置 → 分享与中继」开启；默认关闭。Windows 和 Android 接入同一局域网，在手机系统的快速分享中将接收范围设为「所有人」，即可尝试双向传文件，无需额外安装 Android 应用。接收时核对两端的配对码，再手动接受。不支持 Wi-Fi Direct、联系人模式或跨网中继。加密回环传输已通过；仍需不同 Android 机型真机互测，欢迎在 [#128](https://github.com/zheznanohana/nekodrop/issues/128) 提供机型、Android 版本及测试方向。
- **新增五种界面语言**：法语、西班牙语、韩语、日语、繁体中文。桌面应用可跟随系统或手动切换，安装程序也提供这五种语言。
- **改进并发模式的 Wi-Fi 自动重连**：正常连接不中断。需要重连时，优先选择信号可用的、用户曾手动选并连通或最近连通的已保存网络；同名双频网络优先选信号够用的 5 GHz，找不到可用的 5 GHz 时回退到 2.4 GHz。失败的接入点短暂跳过。连接历史在网关可达后才更新。
- **诊断报告新增 Windows 睡眠／唤醒时间线**，可用变慢时的时间对照。自动重连逻辑已做离线测试，闲置降速场景仍待真机验证。
- 修正 AirDrop mDNS 在本机 AWDL 接口上的回环过滤（[#126](https://github.com/zheznanohana/nekodrop/pull/126)），恢复 Windows WLAN 时避免重复发起连接（[#127](https://github.com/zheznanohana/nekodrop/pull/127)）。

### English

- **Android Quick Share (experimental):** enable it in Settings → Sharing & Relay. It is off by default. Connect both devices to the same LAN and set the Android system Quick Share visibility to Everyone to try sending files in both directions. No extra Android app is needed. Verify the pairing code on both devices before accepting. Wi-Fi Direct, contacts mode and cross-network relay are not supported. Encrypted loopback passed; Android device testing is still needed. Please report the phone model, Android version and transfer direction in [#128](https://github.com/zheznanohana/nekodrop/issues/128).
- **Five new UI languages:** French, Spanish, Korean, Japanese, and Traditional Chinese. The desktop app can follow Windows or use a language you choose; these languages are also available in setup.
- **Improve Wi-Fi reconnection in Concurrent mode**: keep working connections. When reconnecting, prefer viable saved networks that the user successfully selected or that recently worked. Within the same SSID, prefer a usable 5 GHz access point, fall back to 2.4 GHz, and briefly skip failed access points. Connection history is updated only after the gateway responds.
- **Add recent Windows sleep/wake transitions to the diagnostic report.** The reconnection policy has offline tests; the reported post-idle slowdown still needs hardware retesting.
- Filter local AWDL mDNS loopback in AirDrop ([#126](https://github.com/zheznanohana/nekodrop/pull/126)) and avoid a duplicate connection request when handing Wi-Fi back to Windows ([#127](https://github.com/zheznanohana/nekodrop/pull/127)).

---

## v2.3.11 (Preview / 预览版)

### 中文

- **新增纯用户态 MediaTek MT7925 (`14C3:7925`) 5 GHz AirDrop 与 5 GHz 并发 Wi-Fi 支持（PR #123，感谢 [@Benson5650](https://github.com/Benson5650)）**：
  - 零内核驱动、免测试签名，已在开启 VBS + HVCI 的 Windows 11 真机验证（`SUBSYS_60001A3B`，支持 5 GHz 双向大文件高速收发、A-MPDU 发送、HE80/A-MSDU 接收、跨信道时隙跟踪以及 5 GHz 并发上网）；所有新路径严格按 `is_mt7925()` 隔离，不影响现有 MT7902 / MT7921 / MT7922 / Intel / Realtek。
- **新增电脑端「二次点击取消传输」与 AirDrop 接收中途取消**：
  - 传输进行中（覆盖发送中 / 接收中、雷达视图 / 列表视图、主窗口 / 发送窗口，以及 AirDrop / 互传联盟 / LocalSend 三协议）：第 1 次点击设备图标变为红叉并提示「再点取消」，第 2 次点击立即取消；3 秒不操作、点击窗口空白处、按 `Esc` 或右键自动退回正常进度环，既防误触又无需额外按钮。
  - 补齐 AirDrop 接收端 `{"do": "cancel"}` 取消能力：中途取消立即断开上传 socket 并丢弃未完成临时文件，绝不落盘残缺文件。
- **修复 Intel AX211/AX210 在 RX Block Ack 关混杂模式后丢弃单播 AWDL 帧（[#30](https://github.com/zheznanohana/nekodrop/issues/30)、[#118](https://github.com/zheznanohana/nekodrop/pull/118)、[#122](https://github.com/zheznanohana/nekodrop/issues/122)）**：
  - 当 `BaFilter` 关闭 `IN_PROMISC` 且未开启 TX 聚合时，此前监听 MAC 上下文仍把 `bssid_addr` 留在广播地址且未设基础 ACK 速率，导致 AX211/AX210 固件滤掉对端单播帧（mDNS 单播回复、TCP ACK、ICMP，引发双向不可见或传输卡停）。现同步切到 `kAwdlBssid` 并设置基础 ACK 速率，同时保留 `IN_PROMISC=0` 以维持 50+ MiB/s 硬件 RX Block ACK 接收。
- **A-MPDU 发送卡死改为退避重试而非永久禁用（PR #121，感谢 [@sh17632](https://github.com/sh17632)）**：
  - 第 1 次无 BA 退避 60 秒，第 2 次及以后退避 5 分钟，不再永久锁死单帧队列；后续任意一次成功产生 Block Ack 的大文件发送完成即清零计数。

### English

- **Add pure user-mode MediaTek MT7925 (`14C3:7925`) 5 GHz AirDrop and 5 GHz Concurrent Wi-Fi support (PR #123, thanks [@Benson5650](https://github.com/Benson5650)):**
  - Zero kernel drivers, no test signing required, verified on Windows 11 with VBS + HVCI enabled (`SUBSYS_60001A3B`: bidirectional 5 GHz AirDrop, VHT80 TX A-MPDU, optional HE80 RX A-MSDU, cross-channel AWDL slot-following, and 5 GHz Concurrent Wi-Fi). Strictly gated on `is_mt7925()` to preserve MT7902 and all other cards.
- **Add two-click armed transfer cancellation on PC and AirDrop receive-side abort:**
  - Works for both sending and receiving across Radar/List views, Main/Send windows, and all three protocols (AirDrop, MTA, LocalSend): 1st click arms a red `×` ("Click again to cancel") while transfer continues; 2nd click cancels; 3 s timeout, clicking outside, `Esc`, or right-click disarms cleanly back to live progress.
  - AirDrop receiver now handles `{"do": "cancel"}` by aborting the active `/Upload` socket, discarding incomplete temporary files, and emitting `lost (reason='cancelled')`.
- **Fix Intel AX211/AX210 dropping unicast AWDL frames when `BaFilter` clears `IN_PROMISC` without TX aggregation ([#30](https://github.com/zheznanohana/nekodrop/issues/30), [#118](https://github.com/zheznanohana/nekodrop/pull/118), [#122](https://github.com/zheznanohana/nekodrop/issues/122)):**
  - Sets `bssid_addr = kAwdlBssid` and basic ACK rates whenever `!_promisc && _ba_station` on the listener MAC context, restoring unicast mDNS/TCP/ICMP reception while keeping `IN_PROMISC=0` so hardware RX Block ACKs stay at full 50+ MiB/s.
- **Back off A-MPDU stalls (60 s / 5 min) instead of permanently disabling aggregation for the session, resetting the stall count after a successful Block Ack send (PR #121, thanks [@sh17632](https://github.com/sh17632)).**

---

## v2.3.10 (Preview / 预览版)

### 中文

- **修复开启「互传联盟（MTA）」时 AirDrop 双向传输变慢（BT-Coex 共存抢占）**：
  - 在 Intel AX201 等 Wi-Fi / 蓝牙共用射频网卡上，互传联盟持续运行的 BLE 主动扫描（`Active`）与外设广播会在 AirDrop 传大文件期间抢占 BT-Coex 时间片（AX201 实测发送从 ~50 MiB/s 降至 43–45 MiB/s、接收降至 35 MiB/s）。
  - 现改为在 AirDrop 收发期间自动暂停互传联盟 BLE 扫描与外设广播（保留已发现设备且不打断进行中的安卓接收或 AirDrop→MTA 中继），传输结束立即恢复。
- **彻底修复关闭/还卡后 Windows Wi-Fi 假连接、弹窗重输密码或降速（PR #119，感谢 [@GGBond-cer](https://github.com/GGBond-cer)）**：
  - 还卡前并发释放 `nekodrop` TAP 虚拟网卡残留的 IPv4 地址与默认路由，避免 Windows Wi-Fi 回退到 169.254 APIPA 假连接。
  - 通过标准输入发送 `quit` 让 Intel radio 优雅执行 `IwxDevice::stop()`（停止 DMA 并复位固件），避免强杀进程把网卡留在降速状态。
  - 修复 `WlanConnect` 在 Windows 正在关联时重复触发导致的断连竞态，并在快速路径未连通 IPv4 时自动执行带会话代次保护的 PnP 设备重启兜底。
- **修复折叠托盘内右键菜单悬停导致托盘自动收起（PR #124，感谢 [@FaithAluten](https://github.com/FaithAluten)）**：
  - 菜单从 Windows 11/10 折叠托盘打开时启用 `WS_EX_NOACTIVATE` 并监视折叠托盘可见性，悬停「联网方式」等菜单项不再抢占焦点导致托盘消失。
- **增强 AWDL 诊断日志与抓包信道元数据（PR #120，感谢 [@sh17632](https://github.com/sh17632)）**：
  - 记录每个对端 TLV 18 信道序列变更（`event: peer-sequence`），并为可选 pcap 抓包的 Radiotap 头补充频率与信道标志字段。

### English

- **Fix AirDrop bidirectional throughput drop when Android MTA is enabled (BT-Coex contention):**
  - On combo Wi-Fi+BT adapters (e.g. Intel AX201), MTA's continuous BLE Active scanner and peripheral advertising contended with AWDL for BT-Coex airtime during large AirDrop transfers (measured drop from ~50 MiB/s to 43–45 MiB/s TX and ~35 MiB/s RX on AX201).
  - `MtaEngine` now automatically yields BLE active scanning and idle peripheral advertising while an AirDrop transfer is active (preserving discovered MTA peers and leaving active MTA receives / AirDrop→MTA relays untouched), resuming immediately after the transfer finishes.
- **Fix Windows Wi-Fi hand-back getting stuck without Internet, prompting for password, or running degraded (PR #119, thanks [@GGBond-cer](https://github.com/GGBond-cer)):**
  - Releases stale IPv4 addresses and default routes from the `nekodrop` TAP adapter concurrently with driver hand-back so Windows Wi-Fi acquires a real DHCP lease instead of APIPA.
  - Sends `quit` to `iwxradio` so `IwxDevice::stop()` cleanly halts DMA and resets firmware instead of hard-killing the radio.
  - Avoids cancelling in-progress Windows associations with redundant `WlanConnect` calls, verifies usable IPv4 connectivity, and falls back to an epoch-guarded PnP device restart when needed.
- **Fix Windows tray overflow flyout closing when hovering the context menu (PR #124, thanks [@FaithAluten](https://github.com/FaithAluten)):**
  - Uses `WS_EX_NOACTIVATE` only when opened from the Win11/Win10 overflow flyout and tracks flyout visibility so hovering menu items no longer steals focus and dismisses the tray.
- **Log peer AWDL TLV 18 channel sequences and include channel frequency in Radiotap captures (PR #120, thanks [@sh17632](https://github.com/sh17632)).**

---

## v2.3.9 (Preview / 预览版)

### 中文

- **修复 Windows 内置原厂驱动（如 `C:\Windows\INF\netwtw10.inf`）在还卡时被误拒、导致退出或 TKIP 降级后断网（[#116](https://github.com/zheznanohana/nekodrop/issues/116)）**：
  - 此前 `EnsureVendorDriver()` 的文件名校验只允许 `oemNN.inf`，会把 Windows 自带的内置无线驱动（`netwtw10.inf` / `netwtw14.inf` 等）当成不受信任路径拒绝绑定。现改为允许 `%SystemRoot%\INF` 下的安全标准 `.inf` 文件名（仍严格禁止目录穿越、符号链接与 nekodrop 自身代理 INF）。
- **新增「按需模式空闲超时时长」自定义（[#96](https://github.com/zheznanohana/nekodrop/issues/96)）**：
  - 在 *设置 → 网络与接收* 新增 `15s / 30s / 60s / 90s` 分段选择（默认仍为 `90s`），方便按需模式用户防止误触隔空投送菜单后长时间断网。
- **合并 6 个稳定性与安全加固 PR（感谢 [@Futaoj](https://github.com/Futaoj)）**：
  - **PR #113（防 DMA 释放顺序竞态与蓝屏风险）**：在 `iwxradio` 与 `mtkradio` 中调整成员析构顺序，确保先关闭 `RegProxy`（触发 UMDF 紧急停 DMA）再释放物理 DMA 页；并为 `MtkDevice::rx_ring_pop()` 增加环长上界防止异常描述符死循环。
  - **PR #114（服务停止与启动竞态加固）**：`Supervisor.Dispose()` 统一经由 `Stop()` 串行收尾，服务停止期间取消在途 radio 启动，避免竞态残留 `awdld.exe`。
  - **PR #112（修复静默自动更新重启旧版客户端）**：把静默更新后的客户端启动移至 `CurStepChanged(ssPostInstall)` 中 `install.ps1` 成功拷贝新文件之后执行。
  - **PR #111（`awdld` OWL RX A-MSDU 栈边界与内存安全加固）**：将未做边界检查的 16 项栈数组升级为带上下界校验的 512 项 `struct awdl_rx_frames`，精确分配以太网帧缓冲、补齐 `malloc` 空指针检查与局部失败时的无条件释放。
  - **PR #110（mDNS IPv6 单播跳数 255 与突发查询保护）**：按 RFC 6762 §11 设置 `IPV6_UNICAST_HOPS = 255`，并用 64 项独立缓存把单播 QU 回复从全局组播限流解耦。
  - **PR #106（MediaTek 固件 ROM Patch 分段预校验）**：在向 MCU 下载前完整校验描述符表与每段偏移边界（含 `mtk_patch_test` 单测）。

### English

- **Fix Windows in-box Wi-Fi drivers (e.g. `C:\Windows\INF\netwtw10.inf`) being rejected on card give-back ([#116](https://github.com/zheznanohana/nekodrop/issues/116)):**
  - `EnsureVendorDriver()` previously required `^oem\d+\.inf$`, rejecting built-in Windows drivers like `netwtw10.inf` / `netwtw14.inf` when returning the card on stop or TKIP fallback. Now accepts standard `.inf` basenames directly inside `%SystemRoot%\INF` while retaining path-containment, reparse-point, and proxy-INF checks.
- **Add configurable On-Demand idle timeout ([#96](https://github.com/zheznanohana/nekodrop/issues/96)):**
  - Added a `15s / 30s / 60s / 90s` selector (default `90s`) under *Settings → Network and receiving* so accidental AirDrop wake-ups do not hold the Wi-Fi card for 90 s.
- **Merged 6 stability and safety hardening PRs (thanks [@Futaoj](https://github.com/Futaoj)):**
  - **PR #113:** Close `RegProxy` (emergency DMA stop) before freeing `_dma` pools in both `iwxradio` and `mtkradio`, and bound `MtkDevice::rx_ring_pop()` scan loops.
  - **PR #114:** Serialize `Supervisor.Dispose()` through `Stop()` and abort in-flight launches cleanly when stopping.
  - **PR #112:** Launch silent auto-updates inside `CurStepChanged(ssPostInstall)` after `install.ps1` finishes copying new binaries.
  - **PR #111:** Guard `awdld` OWL RX A-MSDU output with a 512-entry bounded `struct awdl_rx_frames`, exact Ethernet allocations, `malloc` NULL checks, and unconditional cleanup on partial decode failure.
  - **PR #110:** Set `IPV6_UNICAST_HOPS = 255` (RFC 6762 §11) and decouple QU unicast mDNS replies from global multicast throttling with a bounded 64-entry cache.
  - **PR #106:** Validate MediaTek ROM patch section tables and bounds before MCU download (`mtk_patch.h` + `mtk_patch_test`).

---

## v2.3.8 (Preview / 预览版)

### 中文

- **合并 PR #104（[@Futaoj](https://github.com/Futaoj)）：AWDL 接收帧软件 CRC-32 提速 4.3–4.6×**：
  - 将 `strip_valid_fcs` 中的逐字节 IEEE CRC-32 查表升级为 slicing-by-8（`iwxradio/src/awdl_fcs.h`，由 `iwxradio` 与 `mtradio` 共用），不对齐输入安全，微基准吞吐由 ~660–820 MB/s 提升至 ~2.8–3.8 GB/s，降低高吞吐接收时的 CPU 占用，并补充非对齐与全部尾部长度回归单测。
- **合并 PR #105（[@Futaoj](https://github.com/Futaoj)）：大幅缩短 iPhone 省略 HTTP 结束块时的收尾等待（500 ms → 40 ms）**：
  - 部分 iPhone 发送视频或 Live Photo 时在完整传输 CPIO + DVZip / gzip 数据后保持连接不发零长度结束块；现仅在确认流完整后对下一 chunk 头首字节使用 40 ms 超时（收到首字节即恢复正常超时），小文件接收收尾由 ~508 ms 降至 ~45 ms，并新增完整边界回归测试。

### English

- **Merged PR #104 ([@Futaoj](https://github.com/Futaoj)): 4.3–4.6× faster software CRC-32 for AWDL RX FCS checks:**
  - Replaced byte-at-a-time IEEE CRC-32 in `strip_valid_fcs` with unaligned-safe slicing-by-8 (`iwxradio/src/awdl_fcs.h`, shared by `iwxradio` and `mtradio`), lifting microbenchmark throughput from ~660–820 MB/s to ~2.8–3.8 GB/s with full regression coverage.
- **Merged PR #105 ([@Futaoj](https://github.com/Futaoj)): Cut final wait for complete iPhone uploads missing the HTTP zero chunk (500 ms → 40 ms):**
  - After a complete CPIO + DVZip/gzip archive finishes at a chunk boundary, applies a 40 ms wait strictly to the first byte of the next chunk header (restoring normal timeout on partial headers or incomplete streams), cutting tail completion from ~508 ms to ~45 ms with full regression tests.

---

## v2.3.7 (Preview / 预览版)

### 中文

- **修复非 MLD Intel 网卡（AX211 / AX210 / AX201 / AX200 / 9560）连接 WPA3 路由器触发固件崩溃、导致 AirDrop 双端不可见（[#30](https://github.com/zheznanohana/nekodrop/issues/30)）**：
  - 此前 `sta_set_mfp()` 向非 MLD 固件发送了带 `bit 9` 的 `ADD_STA` 命令，在 AX211（`51F1`）等固件上立即引发 `LMAC error 0x00002b00` 致命断言，服务被迫还原驱动并退出 AirDrop。现改为遵循 Linux `iwlwifi` 做法，在 `ADD_STA_KEY` 中通过 `STA_KEY_MFP`（`BIT(15)`）启用 PMF，不再发送无效的 `ADD_STA` 修改命令。只经过编译和自测，待 WPA3 真机验证。
- **真正修好「同时连 Wi-Fi 时沿用电脑原来的 MAC 地址」并消除 15–20 秒启动卡顿（[#96](https://github.com/zheznanohana/nekodrop/issues/96)）**：
  - 定位到 `v2.3.5`–`v2.3.6` 写注册表 `NetworkAddress` 的方式会被 OpenVPN `tap-windows6` 驱动拒绝所有不含本地管理位（`0x02`）的真实出厂网卡 MAC，导致每次启动白等 10+ 秒后仍回退为 TAP 虚拟地址。
  - 现改为在 `sta.conf` 中传入原 Windows 无线网卡 MAC，并在无线电进程（`iwxradio` / `mtradio` / `mtkradio` 共用 `sta_mac_nat.h`）的 TAP 边界做透明二层与控制面 MAC 转换（Ethernet + ARP + DHCPv4 `chaddr` / Option 61 + IPv6 NDP），零重启延迟，路由器 802.11 站点表、ARP 表与 DHCP 固定 IP / 设备名均直接看到电脑原本的 MAC 地址（已通过离线单测，待真机验证）。
- **新增「按需模式传完文件后立即归还网卡」开关（默认关闭，[#96](https://github.com/zheznanohana/nekodrop/issues/96)）**：
  - 在 *设置 → 网络与接收* 新增开关：开启后，按需模式收发完成约 5 秒即归还网卡给 Windows（并在 15 秒内忽略旁边亮屏设备的被动蓝牙唤醒），无需干等默认 90 秒空闲超时。
- **完善 Apple ID 登录 `-22410` 错误提示（[#98](https://github.com/zheznanohana/nekodrop/issues/98)）**：
  - 明确说明开启 **高级数据保护（ADP）** 或 FIDO 硬件安全密钥均会触发 Apple 传统 GSA 协议拒绝（`-22410`），引导使用「从 Mac 导入」。

### English

- **Fix WPA3 / PMF firmware crash (`LMAC error 0x00002b00`) on non-MLD Intel cards (AX211 / AX210 / AX201 / AX200 / 9560) ([#30](https://github.com/zheznanohana/nekodrop/issues/30)):**
  - `sta_set_mfp()` previously sent an `ADD_STA` modify command with bit 9 set, immediately triggering a fatal `LMAC 0x00002b00` assert on non-MLD Intel firmware whenever joining a WPA3/PMF-required router, forcing the service to abort and leave AirDrop dead. Now follows Linux `iwlwifi` by enabling MFP via `STA_KEY_MFP` (`BIT(15)`) in `ADD_STA_KEY` instead. Compiled and self-tested; awaiting live WPA3 hardware confirmation.
- **Fix "Keep this PC's MAC address in Concurrent mode" for factory OUI MACs and remove the 15–20 s startup stall ([#96](https://github.com/zheznanohana/nekodrop/issues/96)):**
  - `tap-windows6` rejects any `NetworkAddress` registry override without the locally-administered bit (`0x02`), which rejected every real factory Wi-Fi MAC and made startup stall 10+ s before silently falling back to the TAP MAC.
  - Replaced registry overrides with transparent TAP-boundary MAC translation (`sta_mac_nat.h`, shared by Intel/MediaTek stations) covering 802.11, ARP, DHCPv4 (`chaddr` + Option 61), and IPv6 NDP with full checksum recalculation and zero adapter-restart delay. Unit-tested; awaiting live hardware confirmation.
- **Add opt-in "Release Wi-Fi card right after transfer (On demand)" toggle (default off, [#96](https://github.com/zheznanohana/nekodrop/issues/96)):**
  - When enabled in *Settings → Network and receiving*, On-Demand mode returns the Wi-Fi card to Windows ~5 s after a transfer finishes (with a 15 s passive-BLE cooldown so a nearby unlocked iPad does not re-take it immediately) instead of waiting the default 90 s idle timeout.
- **Clarify Apple ID `-22410` sign-in error hint ([#98](https://github.com/zheznanohana/nekodrop/issues/98)):**
  - Explicitly notes that both **Advanced Data Protection (ADP)** and FIDO/hardware security keys cause Apple's legacy GSA protocol to reject sign-in (`-22410`), guiding users to "Import from a Mac".

---

## v2.3.6 (Stable / 稳定版)

### 中文

- **LocalSend 发送失败**：发给 LocalSend 设备时会报「An error occurred while sending the request」。原因是 LocalSend 接收方要求发送方出示自己的证书，nekodrop 没带，对方就断开了连接。现在会带上证书，已在一加手机上的官方 LocalSend 实测发送成功。发送失败时的提示也改成了人话；如果对方没有回应，会自动换 HTTP / HTTPS 再试一次。
- **中继设置页**：还没有规则时，「还没有规则」几个字和中间的方框叠在一起，已修好。

### English

- **Sending to LocalSend failed** with "An error occurred while sending the request": LocalSend receivers demand the sender's own certificate and dropped the connection without one. nekodrop now presents it; tested sending to the official LocalSend app on a OnePlus phone. Failures now read as a plain sentence, and a receiver that does not answer is tried once more over the other of HTTP / HTTPS.
- **Relay settings:** with no rules, "No rules yet" no longer overlaps the box in the middle.

---

## v2.3.5 (Preview / 预览版)

### 中文

- **AX203 开了「实验性 Wi-Fi 6 上网」后发不出文件、网卡反复重启**：v2.3.4 里 AX203 传文件时会暂时让出上网连接，但在 Wi-Fi 6 连接上，传完恢复连接时固件会卡死并崩溃，导致发给 iPhone / iPad 失败（"no answer"）、网卡反复重启。这一版在 Wi-Fi 6 连接上不再让出连接，Wi-Fi 5 连接保持 v2.3.4 的做法不变。只影响开了实验性 Wi-Fi 6 的 AX203（[#96](https://github.com/zheznanohana/nekodrop/issues/96)，感谢 [@Aobing-code](https://github.com/Aobing-code) 的测试和日志）。只经过编译和自测，还没有真机验证。
- **LocalSend 互传（实验性，默认关闭）**：*设置 → 互传与中继* 新增「启用 LocalSend 互传」。打开后可以和装了 [LocalSend](https://localsend.org/) 的设备互传（安卓、iPhone、Mac、Windows、Linux），需要在同一个 Wi-Fi 或局域网里。设备出现在雷达上，收发和 AirDrop 用同一套界面。按 LocalSend 协议 v2 实现，使用 TCP / UDP 53317 端口，安装时会加上局域网防火墙规则。暂不支持对方要求 PIN 码。
- **中继改为按规则转发**：以前是「苹果发来的转给附近随便一台安卓，反过来也一样」，附近有多台设备时会转错，而且中继一开就会自动接收任何人的文件。现在在 *设置 → 互传与中继* 里添加规则，每条写明「谁发来的文件，转给谁」，iPhone、安卓、LocalSend 可以任意组合，也能一次添加双向规则。上方的流向图画出每台设备的文件转到哪里。只有规则里的来源会被自动接收并转发，其他人发来的照常接收。**从旧版升级后需要先添加规则，中继才会工作。**
- **路由器是 WPA/WPA2 混合加密时连不上网**（[#97](https://github.com/zheznanohana/nekodrop/issues/97)）：这类路由器的广播组密钥用 TKIP，nekodrop 自己的上网连接不支持，以前会每 5 秒重试一次，电脑一直断网。现在会说明原因（WPA/WPA2 混合、仅 TKIP、WEP 或旧版 WPA），把网卡还给 Windows 继续上网，AirDrop 改为按需使用；这个网络会被记住一周，期间不再尝试接管。把路由器改成 WPA2-PSK（AES）后，在托盘菜单重新选一次「同时」模式即可。
- **Windows 11 25H2 上安装失败**（[#73](https://github.com/zheznanohana/nekodrop/issues/73)）：给驱动 DLL 签名时，PowerShell 不是返回失败、而是直接报错「不支持哈希算法」，安装器没接住，跳过了改用 signtool 签名的备用方案，安装中止。现在两种失败都会改用 signtool，先从安装包里恢复原始文件再签名并验证。感谢 [@CarzyBilly](https://github.com/CarzyBilly) 的定位和补丁。
- **MT7902 内存不足时反复重启**（[#94](https://github.com/zheznanohana/nekodrop/issues/94)）：网卡需要的 4 GiB 以下内存一时不够时，本该等 5、10、20 秒再重试，但附近手机每次唤醒 AirDrop 都会绕过等待立即重试，一秒内重试好几次，反而更难凑够内存。现在唤醒会尊重等待时间；连续失败把网卡还给 Windows 后，60 秒内不会被自动唤醒重启。
- **发送窗口可以一键清空**：待发送文件旁边新增「清空」按钮，清掉已选的文件（不会删除电脑上的文件）（[#100](https://github.com/zheznanohana/nekodrop/pull/100)，感谢 [@GGBond-cer](https://github.com/GGBond-cer)）。
- **「不支持该类型文件」提示卡片**：背景改为不透明，多显示器时不会超出屏幕；新增可发送文件类型说明（[docs/FILE-TYPES.zh-CN.md](docs/FILE-TYPES.zh-CN.md)）（[#99](https://github.com/zheznanohana/nekodrop/pull/99)，感谢 [@GGBond-cer](https://github.com/GGBond-cer)）。
- **同时连 Wi-Fi 时沿用电脑原来的 MAC 地址**（[#96](https://github.com/zheznanohana/nekodrop/issues/96)）：以前路由器看到的是 nekodrop 虚拟网卡的地址，像一台新设备。现在默认沿用 Windows 无线网卡原来的地址，DHCP 固定 IP、MAC 过滤和设备名照常生效；*设置 → 网络与接收* 里可以关掉。

### English

- **AX203 with Experimental Wi-Fi 6 on: sending fails and the radio keeps restarting:** v2.3.4 lets the AX203 step away from its Wi-Fi connection during a transfer, but on a Wi-Fi 6 link the firmware hung and crashed when the link came back, so sending to an iPhone / iPad failed ("no answer") and the radio restarted over and over. On a Wi-Fi 6 link the connection is no longer paused; Wi-Fi 5 links keep the v2.3.4 behavior. Only affects AX203 with experimental Wi-Fi 6 on ([#96](https://github.com/zheznanohana/nekodrop/issues/96), thanks to [@Aobing-code](https://github.com/Aobing-code) for testing and logs). Build and self-tests only, not yet verified on hardware.
- **LocalSend (experimental, off by default):** A new **Enable LocalSend** switch in *Settings → Sharing & relay*. Send to and receive from devices running [LocalSend](https://localsend.org/) (Android, iPhone, Mac, Windows, Linux) on the same Wi-Fi or local network; they show up on the radar and use the same send and receive screens as AirDrop. Implements LocalSend protocol v2 on TCP / UDP port 53317, with local-network firewall rules added by the installer. Receivers that ask for a PIN are not supported yet.
- **Relay now works by rules:** It used to pass Apple files to whichever Android device was nearby and the other way round, which picked the wrong device when several were around, and it accepted anyone's files while on. Now you add rules in *Settings → Sharing & relay*, each saying whose files go on to which device, in any mix of iPhone, Android and LocalSend, optionally both ways at once; a diagram shows where each device's files go. Only the sources in the rules are accepted and passed on automatically; anyone else's files are received as usual. **After upgrading, add rules before the relay works.**
- **No internet on a WPA/WPA2 mixed router** ([#97](https://github.com/zheznanohana/nekodrop/issues/97)): such routers keep TKIP as their broadcast (group) cipher, which nekodrop's own connection does not support; it used to retry every 5 s and leave the PC offline. Now it says why (WPA/WPA2 mixed, TKIP only, WEP or the original WPA), gives the card back to Windows so the PC stays online, and runs AirDrop on demand; the network is remembered for a week. After setting the router to WPA2-PSK (AES), choose Concurrent again in the tray menu.
- **Install failing on Windows 11 25H2** ([#73](https://github.com/zheznanohana/nekodrop/issues/73)): signing the driver DLL, PowerShell threw "hash algorithm not supported" instead of returning a failure, the installer did not catch it, and skipped its signtool fallback. Both kinds of failure now go to signtool, which signs the shipped copy of the file and verifies it. Thanks to [@CarzyBilly](https://github.com/CarzyBilly) for tracking it down and the patch.
- **MT7902 restarting over and over when memory is short** ([#94](https://github.com/zheznanohana/nekodrop/issues/94)): when the card's memory below 4 GiB ran short, the radio was meant to wait 5, 10, then 20 s before trying again, but every AirDrop wake-up from a phone nearby skipped the wait and retried at once, several times a second, which made the shortage worse. Wake-ups now respect the wait, and after the card is given back for repeated failures they do not restart it for 60 s.
- **Clear the send window in one click:** a new **Clear** button next to the staged files removes them all (nothing on disk is deleted) ([#100](https://github.com/zheznanohana/nekodrop/pull/100), thanks to [@GGBond-cer](https://github.com/GGBond-cer)).
- **"File type cannot be sent" card:** now opaque and kept on the right monitor, plus a guide to which files can be sent ([docs/FILE-TYPES.md](docs/FILE-TYPES.md)) ([#99](https://github.com/zheznanohana/nekodrop/pull/99), thanks to [@GGBond-cer](https://github.com/GGBond-cer)).
- **Concurrent mode keeps this PC's MAC address** ([#96](https://github.com/zheznanohana/nekodrop/issues/96)): routers used to see the nekodrop adapter's own address, like a new device. Now it uses the address Windows' Wi-Fi adapter had, so DHCP reservations, MAC filters and device names still apply; it can be turned off in *Settings → Network*.

---

## v2.3.4 (Preview / 预览版)

### 中文

- **iPad / iPhone 发给电脑时卡住或收不到**：开了高吞吐模式后，iPad 和新版 iOS 会把数据打包成一种特殊格式发过来，nekodrop 一直没能正确拆开，数据被直接丢掉，表现为接收窗口迟迟不弹出、电脑连不上 iPhone、传输卡住或 408 超时。v2.2.14 曾经修过一次，但判断条件写错了，其实没有生效。这一版改正了解包；如果还有解不开的数据帧，日志会记录它开头的原始字节，方便继续排查。还需要遇到问题的用户复测确认（[#30](https://github.com/zheznanohana/nekodrop/issues/30)；可能也影响 [#54](https://github.com/zheznanohana/nekodrop/issues/54)、[#66](https://github.com/zheznanohana/nekodrop/issues/66)、[#88](https://github.com/zheznanohana/nekodrop/issues/88)）。
- **AX203 同时连 Wi-Fi 时接收慢**：合并 [#95](https://github.com/zheznanohana/nekodrop/pull/95)（感谢 [@lincoo2019](https://github.com/lincoo2019) 的实机定位）。iPhone 传文件期间，nekodrop 会短暂让出上网连接（每次最多 20 秒），并改用不聚合的方式接收。实测同一个 174 MB 文件从 1.6 KB/s 提到 8.2 MB/s。只对 AX203 生效，BE200 和其他网卡不变。
- **实验性 Wi-Fi 6 上网（默认关闭）**：*设置 → 实验性功能* 新增「实验性 Wi-Fi 6 上网」。打开后，nekodrop 自己连的 Wi-Fi 遇到 Wi-Fi 6 路由器时会用 Wi-Fi 6（802.11ax）连接，不支持的路由器照旧用 Wi-Fi 5。仅限 Intel 网卡（9560 除外）。这一版只在编译和自测里验证过，还没有真机测试；连不上或断流请关掉它，并附上诊断报告反馈。
- **MT7902**：发送卡住时，日志会多记录发送队列和接收报告的计数，方便排查 iPhone 出现后电脑反复重启网卡的问题（[#94](https://github.com/zheznanohana/nekodrop/issues/94)）。只加日志，行为不变。

### English

- **iPad / iPhone to PC stalls or never arrives:** With high-throughput mode on, iPads and recent iOS versions wrap their data in a format nekodrop failed to unpack, so it was dropped: the accept window came late or not at all, the PC could not reach the iPhone, and transfers stalled or ended in a 408 timeout. v2.2.14 tried to fix this, but its check was wrong and never took effect. This release corrects the unwrapping, and logs the first bytes of any data frame it still cannot read. Still to be confirmed by the users who hit it ([#30](https://github.com/zheznanohana/nekodrop/issues/30); possibly also [#54](https://github.com/zheznanohana/nekodrop/issues/54), [#66](https://github.com/zheznanohana/nekodrop/issues/66), [#88](https://github.com/zheznanohana/nekodrop/issues/88)).
- **AX203 receiving slowly in Concurrent mode:** Merged [#95](https://github.com/zheznanohana/nekodrop/pull/95) (thanks to [@lincoo2019](https://github.com/lincoo2019) for tracking it down on hardware). While an iPhone is sending, nekodrop briefly steps away from its Wi-Fi connection (at most 20 s at a time) and receives unaggregated. The same 174 MB file went from 1.6 KB/s to 8.2 MB/s. AX203 only; BE200 and other cards are unchanged.
- **Experimental Wi-Fi 6 internet (off by default):** A new **Experimental Wi-Fi 6 internet** switch in *Settings → Experimental*. When on, nekodrop's own Wi-Fi connection joins a Wi-Fi 6 router with Wi-Fi 6 (802.11ax); other routers are joined with Wi-Fi 5 as before. Intel cards only (not the 9560). Checked only by the build and self-tests so far, not yet on hardware; if the network won't connect or drops, turn it off and send a diagnostic report.
- **MT7902:** When sending stalls, the log now records the send-queue and receive-report counters, to track down the radio restarting over and over once an iPhone appears ([#94](https://github.com/zheznanohana/nekodrop/issues/94)). Logging only; no behavior change.

---

## v2.3.3 (Preview / 预览版)

### 中文

- **新增安卓互传联盟支持（MTA v2 LAN，实验性，默认关闭）**：
  - 设置页新增「安卓互传（实验性，默认关闭）」开关，纯用户态、零新增运行时依赖，支持与同一局域网 Wi-Fi 下的互传联盟 v2 机型（一加 / OPPO / 小米 / vivo / 荣耀 / 真我等）双向收发文件：BLE 雷达自动发现、流式 `ZIP_STORED` 实时解包保存、并行 Slicing-by-8 CRC32 校验，并在安装时自动配置局域网防火墙规则。
  - **速度说明**：单网卡处于「并发模式（Concurrent）」时，安卓 → 电脑接收可跑满高速聚合，电脑 → 安卓上传受单卡分时及部分路由器 TX 聚合兼容限制约 ~2 MB/s；如需电脑向安卓高速传输大文件（50–80 MB/s），可切换至「按需模式（On Demand）」或使用有线/副网卡。
- **新增跨生态中转模式（Apple AirDrop ⇄ 安卓互传，默认关闭）**：
  - 开启后以本机作为桥接中转，支持在 iPhone / Mac（AirDrop）与安卓手机（互传联盟）之间自动转发文件。
- **新增 BLE 隐私脱敏诊断扫描器**：
  - 设置页内置一键 BLE 诊断扫描，自动脱敏 MAC 地址等隐私字段，便于不同品牌安卓机型排查互传广播兼容性。
- **Intel 并发模式 STA 数据面增强（随 `DataPlaneAccel` 默认关闭）**：
  - 为 Intel 并发模式新增 Station QoS Data（`0x88`）与 TID 0 TX Block Ack（A-MPDU）协商框架及 `txRate` 速率日志；遇到不响应 `ADDBA` 的路由器时自动平滑回退，关闭开关时零影响。

### English

- **Experimental Android Mutual Transmission Alliance support (MTA v2 over LAN, default off):**
  - Added an opt-in **Android Share (Experimental)** toggle in Settings (pure user-mode, zero new runtime dependencies) for bidirectional file transfers with MTA v2 Android devices (OnePlus / OPPO / Xiaomi / vivo / Honor / realme, etc.) on the same Wi-Fi LAN: BLE radar discovery, streaming `ZIP_STORED` unpack, parallel Slicing-by-8 CRC32 verification, and automatic LAN firewall rules during installation.
  - **Speed note:** In single-card **Concurrent** mode, Android → PC downloads run fast with RX aggregation, while PC → Android uploads are capped around ~2 MB/s on routers that ignore STA TX `ADDBA` requests; switch to **On Demand** mode (or use Ethernet / a secondary NIC) for full 50–80 MB/s PC → Android upload speeds.
- **Cross-ecosystem Relay Mode (Apple AirDrop ⇄ Android MTA, default off):**
  - Optional bridge mode using the Windows PC to relay files between Apple AirDrop devices and Android MTA devices.
- **Privacy-redacted BLE diagnostic scanner:**
  - Built-in one-click BLE scanner in Settings with automatic MAC/PII redaction to help diagnose vendor-specific MTA advertising packets.
- **Intel Concurrent STA TX data-plane foundation (gated behind `DataPlaneAccel`, default off):**
  - Added Station QoS Data (`0x88`) and TID 0 TX Block Ack (A-MPDU) negotiation plus `txRate` telemetry, with automatic clean fallback when an AP does not answer `ADDBA`.

---

## v2.3.2 (Preview / 预览版)

### 中文

- **合并 PR #93（@GGBond-cer，经安全与协议审查修订）**：
  - **实验性 Concurrent Wi-Fi 数据面加速（默认关闭）**：新增设置开关 `DataPlaneAccel`（「实验性数据面加速（默认关闭）」），开启后在 Intel 并发模式下启用主机侧 64 槽位 **STA RX Block Ack 重排**（`iwx_rx_ba.h`，下行 ~20 → ~45 Mbps）与**双线程异步 TAP 写入器**（多线程下行实测 156–200 Mbps）；合入时修复了原 PR 中 802.11ac VHT 能力位误报 160 MHz、无条件通告 7935 B A-MSDU、TAP 统计无锁数据竞争及取消等待死锁问题，关闭时零影响。
  - **发送文件夹明确提示卡片**：新增 `SendRules` 预检与应用内 `WarningWindow` 卡片，拦截文件夹/缺失文件并给出「进文件夹选文件 / 压缩为 ZIP / 分批发送」三种替代方案，取代旧版 `发送失败 · not_a_file` 弹窗。
  - **还卡后自动重连 Windows Wi-Fi**：停止服务/还卡给原厂驱动后自动请求 Windows 重连默认已保存 Wi-Fi（若用户在 nekodrop 中主动断开则保持断开）。

### English

- **Merged PR #93 (@GGBond-cer, with review fixes):**
  - **Experimental Concurrent Wi-Fi data-plane acceleration (default off):** single `DataPlaneAccel` toggle enabling host-side 64-slot **STA RX Block Ack reordering** (`iwx_rx_ba.h`, ~20 → ~45 Mbps) and **two async TAP writer threads** (156–200 Mbps multi-connection); fixed the VHT 160 MHz capability bit bug, unconditional 7935-byte A-MSDU bit, lock-free TAP stats race, and unbounded `CancelIoEx` wait before merging.
  - **Clear folder-send warning card:** preflight `SendRules` + in-app `WarningWindow` explaining why folders cannot be sent directly and offering concrete alternatives instead of bare `not_a_file`.
  - **Automatic Windows Wi-Fi reconnect on card give-back:** asks Windows to rejoin the default saved Wi-Fi profile when returning the adapter to its vendor driver.

---

## v2.3.1 (Stable / 稳定版)

### 中文

> 综合 `v2.2.14`–`v2.2.17` 全部实测验证改动的新稳定基线版本（替代 `v2.2.13`）。注：历史上曾短暂发布后回退的 `v2.3.0` Tag 予以保留不覆盖，因此正式稳定版编号为 **`v2.3.1`**，方便所有用户无缝升级。

- **彻底修复亮屏 iPhone 被后台/挂机 BLE 唤醒拉断网**：
  - 移除设置中的「待机 BLE 广播（`BleStandby`）」开关与后台 60 秒循环重脉冲（AirDrop BLE `0x05 0x12` 本质是发件方唤醒包，待机收件无需发送；后台定时重脉冲会反复把亮屏 iPhone 拉离路由器信道）；
  - 移除发送窗口空闲挂机时 `peer_gone` 每 35 秒自动重脉冲，仅在打开发送窗口、连发预唤醒（`post_send`）及发送遇 `WinError 10061` 重试时触发精准唤醒，彻底杜绝干扰手机正常 Wi-Fi。
- **传输提速与连发稳定性（AX201 实测连发 45.5 MB/s、零失败）**：
  - 修复连发文件报 `WinError 10061` 发送失败（发送完成主动预唤醒 + 遇 10061 自动 12 秒内静默重试）；
  - 单播速率阶梯（`RateLadder`）窗口减半至 16 帧，80 MHz 近距离高信号（`>= -54 / -46 dBm`）直接 VHT80 2SS 起步，TX A-MPDU 在收到 6 个大包（~9 KB）时立即触发，空闲保活 2.5 s（保留完整 `DELBA` 清理）；
  - 修复 Intel 接收文件 30% 停滞 / HTTP 408（#91）：新增单播数据帧重传降速（降 2 档 → Legacy 24 Mb/s）及连续 4 帧失败/超时放弃立即降档。
- **硬件与跨设备兼容性大幅增强**：
  - **Intel AX203（`8086:7740`，Arrow Lake）** 正式支持并经实测双向收发正常（#84 / PR #90），严格隔离 Bz 与非 Bz 路径保护 AX200/AX201/AX210/AX211 零回归；
  - **Intel 9462（1×1 SISO）** 自动识别单天线并关闭 2SS（#79）；
  - **MT7922 / RZ616**：合入 PR #86（`MCU_UNI_CMD_SNIFFER 0x24` 修复并发扫描 0 beacon）、活跃传输期间后台扫描让渡至 15 秒（#54/#66/#87），以及 `<4 GiB` DMA 自适应分批重试与紧凑环回退（#87）；
  - **`awdld` 协议兼容**：新增 `+HTC` 剥离与 Apple RFC 1042 封装 802.3 A-MSDU 解包，修复 iOS / iPadOS 26.x 大包 `PID 0x05ec`/`0x05df` 丢帧（#30/#66/#87/#88）；
  - **合并 PR #92（@sh17632）**：支持可选环境变量 `NEKODROP_PIN_CHANNEL=<信道>` 用于固定信道/黑苹果 macOS 场景（#67）；
  - **UI 与 Apple ID**：修复深色模式状态胶囊文字对比度；Apple ID 登录返回 `-22410` 时提示 FIDO 安全密钥改用「从 Mac 导入」（#89）。

### English

> New **Stable** baseline superseding `v2.2.13`, consolidating all live-verified fixes from `v2.2.14`–`v2.2.17` plus the BLE interference fix. (Versioned `v2.3.1` to preserve the historical `v2.3.0` tag untouched and guarantee seamless upgrades for everyone.)

- **Stop pulling unlocked iPhones off Wi-Fi:**
  - Removed the `BleStandby` UI toggle and its 60 s background BLE re-pulse loop (AirDrop BLE `0x05 0x12` is a sender wake packet, not needed for receiving in standby, and periodic rising edges repeatedly pulled nearby unlocked iPhones off their router channel);
  - Removed idle `peer_gone` every-35 s BLE re-pulses while leaving intentional wake pulses for Send open, `post_send` back-to-back readiness, and `WinError 10061` send retries.
- **Speed & back-to-back reliability (verified 45.5 MB/s back-to-back, 0 failures on AX201):**
  - Fixed back-to-back send `WinError 10061` failures (`post_send` wake + 12 s auto-retry);
  - Faster cold-start TX ramp (16-frame `RateLadder`, RSSI-seeded VHT80 2SS start at strong close-range RSSI, immediate TX A-MPDU entry at 6 payload frames / ~9 KB, 2.5 s idle DELBA grace);
  - Fixed Intel RX 30% stall / HTTP 408 (#91) with per-retry TX rate fallback and immediate step-down on 4 consecutive failures or abandoned frames.
- **Hardware & protocol compatibility:**
  - Verified **Intel AX203 (`8086:7740`)** support with strict non-Bz fast-path isolation (#84 / PR #90) and **Intel 9462** 1×1 SISO detection (#79);
  - **MT7922 / RZ616:** PR #86 (`MCU_UNI_CMD_SNIFFER 0x24`), 15 s background scan yield (#54/#66/#87), and `<4 GiB` DMA adaptive batch retry + compact-ring fallback (#87);
  - **`awdld`:** `+HTC` stripping & RFC 1042 802.3 A-MSDU unwrapping (#30/#66/#87/#88);
  - **PR #92 (@sh17632):** opt-in `NEKODROP_PIN_CHANNEL=<n>` (#67);
  - **UI & Apple ID:** dark-mode status pill text contrast fix and localized `-22410` FIDO security-key guidance (#89).

---

## v2.2.17 (Preview / 预览版)

### 中文

- **修复 Intel 接收文件 30% 停滞 / HTTP 408（#91）**：新增单播数据帧重传降速（第 2 次重试降两档、第 3 次起回退至稳健的 Legacy 24 Mb/s），同时在连续 4 帧首传失败或出现帧超时放弃时立刻触发 `RateLadder` 降档，避免弱信号/干扰波动时 TCP ACK 死磕高阶 VHT80 MCS 8 导致传输卡死超时。
- **首传极速冷启动优化（类 Apple 预热）**：80 MHz 下若对端近距离信号足够强（`awdl_dbm >= -54 dBm` 直接从 VHT80 2SS MCS 4 起步，`>= -46 dBm` 从 MCS 7 起步，弱信号或 20/40 MHz 仍保持保守起步）；同时将 TX A-MPDU 聚合触发门槛下调至 **6 个大包（~9 KB，约 1–2 ms 立即触发，不再空等 100 ms 窗口）**，空闲保活微调至 2.5 s（仍完整发送 `DELBA` 清理）。
- **合并 PR #92（@sh17632）**：新增可选环境变量 `NEKODROP_PIN_CHANNEL=<信道>`，支持将 Intel 射频钉在指定监听信道（默认不设时行为完全不变），方便黑苹果/第三方无线驱动 macOS 场景与固定信道排查（#67）。
- **MT7922 / RZ616 `<4 GiB` DMA 分配加固（#87）**：AWE 低地址物理页探测新增自适应分批减半与 3 轮重试，并在 `<4 GiB` 内存紧张时自动回退至紧凑环配置（256 RX / 128 TX，仅需 720 页而非 1250 页），显著降低大内存机器重启后报 `only N lockable pages below 4 GiB` 的概率。
- **AX203 正式标记为已实测验证（#84 / PR #90）**：社区实测原版 v2.2.15 在 Arrow Lake AX203（`8086:7740`）上双向发现与收发均正常；同步在安装器支持网卡提示中补充列出 `AX203`。
- **Apple ID FIDO 安全密钥登录提示（#89）**：当 Apple ID 登录返回 `-22410` 时，客户端直接补充中文/英文提示说明 Apple 传统 GSA 协议不支持硬件安全密钥，引导改用「从 Mac 导入」。

### English

- **Fix Intel RX mid-transfer stall / HTTP 408 (#91):** added per-retry unicast data rate fallback (drop 2 steps on retry 1, fall back to robust Legacy 24 Mb/s on retry 2+) and immediate `RateLadder` step-down after 4 consecutive first-attempt failures or any abandoned frame, preventing TCP ACKs from getting stuck retrying at VHT80 2SS MCS 8 during SNR dips.
- **First-transfer instant max speed:** on 80 MHz, seed `RateLadder` initial step from peer AWDL RSSI (`>= -54 dBm` -> VHT80 2SS MCS 4; `>= -46 dBm` -> VHT80 2SS MCS 7; weak signal or 20/40 MHz stays conservative), and enter TX A-MPDU immediately once **6 payload frames (~9 KB)** arrive instead of waiting 100 ms; extended idle DELBA grace modestly from 1.5 s to 2.5 s.
- **Merged PR #92 (@sh17632):** opt-in `NEKODROP_PIN_CHANNEL=<n>` environment variable in `iwxradio` to keep the radio pinned to a specific peer listen channel (zero impact when unset; helps hackintosh / third-party macOS Wi-Fi drivers and channel debugging, #67).
- **MT7922 `<4 GiB` DMA hardening (#87):** adaptive batch halving + 3-attempt retry in `mtkradio`'s AWE allocator, plus automatic compact-ring fallback (256 RX / 128 TX, requiring 720 pages instead of 1250) when `<4 GiB` pages are tight.
- **AX203 marked verified (#84 / PR #90):** promoted Arrow Lake AX203 (`8086:7740`) to `tested = true` following community bidirectional verification on v2.2.15, and listed `AX203` in `install.ps1`'s supported-card message.
- **Apple ID FIDO security key hint (#89):** show a clear localized hint on `-22410` sign-in failures explaining that Apple's legacy GSA protocol does not support hardware security keys and directing users to "Import from a Mac".

---

## v2.2.16 (Preview / 预览版)

### 中文

- **修复连发文件报 `WinError 10061` 发送失败**：每次发送完成后立即主动触发一次 BLE 唤醒重脉冲（趁用户选下一个文件时提前唤醒 iPhone 已关闭的 8770 端口）；若连发撞上对端刚关端口（`10061`），自动重脉冲并每 1.5 秒静默重试（最多 12 秒）等待对端重开端口，不再直接秒报发送失败；真正失败时立即释放设备保活。
- **更激进的发送速率爬升曲线**：单播速率阶梯（`RateLadder`）升档窗口从 32 帧减半至 **16 帧**（爬升速度翻倍），TX A-MPDU 聚合触发阈值从 250 ms / 24 帧收紧至 **100 ms / 12 帧（~18 KB）**，小/中文件也能瞬间切入 80 MHz 聚帧高速发送。

### English

- **Fix back-to-back send `WinError 10061` failure:** proactively trigger a BLE wake re-pulse right after `sent` finishes (waking iOS `sharingd`'s closed port 8770 before the next send); if a back-to-back send hits `WinError 10061` before `/Ask`, trigger BLE re-pulse and retry every 1.5 s for up to 12 s instead of failing immediately, and release the peer hold immediately on genuine failure.
- **Faster TX ramp-up curve:** halved `RateLadder` step-up window from 32 to **16 frames** (2× faster climb to VHT80 2SS MCS 8) and tightened `BaTxBulk` A-MPDU entry from 250 ms / 24 frames to **100 ms / 12 frames (~18 KB)** so small and medium files enter A-MPDU almost immediately.

---

## v2.2.15 (Preview / 预览版)

### 中文

- **修复发完文件立刻断联**：批量发送结束后不再立即撤销设备保活，改为顺延 10 秒宽限期等待 mDNS 刷新，避免刚传完 0.15 秒就误报 `peer_gone`。
- **修复待机蓝牙广播下的重连慢 / 重脉冲失效**：统一全进程为**唯一一个** WinRT BLE 广播器（杜绝 `Receiving` 与 `Looking` 同时跑两个广播互相掩盖 2.5 秒静默间隔的问题）；打开发送窗口接入待机广播时立刻执行一次完整的 2.5 秒停播再重启（`OFF → ON` 上升沿），并在发送窗口打开期间暂停 60 秒后台定时重脉冲。

### English

- **Fix immediate disconnect after sending:** keep the peer alive for a 10 s grace window after a transfer completes instead of dropping the hold immediately, preventing false `peer_gone` right after large sends.
- **Fix slow rediscovery under Standby BLE:** coordinate a single process-wide WinRT BLE publisher so `repulse()` always creates a genuine 2.5 s silent gap over the air; attaching `Looking` to an existing standby beacon immediately triggers a fresh 2.5 s `OFF → ON` rising edge and pauses the 60 s background standby timer while the send window is open.

---

## v2.2.14 (Preview / 预览版)

### 中文

- **MT7922 / RZ616 并发扫描修复**：合并 [#86](https://github.com/zheznanohana/nekodrop/pull/86)（感谢 `@YiHoooong`），在 Connac2 固件开启 `MCU_UNI_CMD_SNIFFER (0x24)` 解决并发扫描 0 beacon 问题；同时在有 AirDrop 流量或活跃对端同步期间将后台扫描让渡 15 秒，避免中断传输触发 408 超时。([#54](https://github.com/zheznanohana/nekodrop/issues/54)、[#66](https://github.com/zheznanohana/nekodrop/issues/66)、[#87](https://github.com/zheznanohana/nekodrop/issues/87))
- **Intel AX203（8086:7740）实验性支持（完全隔离至 Bz 路径）**：基于 [#83](https://github.com/zheznanohana/nekodrop/pull/83) / [#85](https://github.com/zheznanohana/nekodrop/pull/85) 重新合入，并修复了 `keep_on_channel()` 在非 Bz 网卡上返回 `true` 导致主循环 CPU 空转的严重问题，补齐 Bz 监听链路的 `IWX_LINK_CONTEXT_MODIFY_QOS_PARAMS` EDCA 应用标志，同时将 `RxReorder`、STA Block Ack 和中断掩码严格限定在 Bz 分支内，确保 AX200/AX201/AX210/AX211 路径与 v2.2.13 完全一致，且独立 BE200（`8086:272B`）不再触碰 CNVi AUX 寄存器。([#84](https://github.com/zheznanohana/nekodrop/issues/84)、[#53](https://github.com/zheznanohana/nekodrop/issues/53))
- **新版 iOS / iPadOS 26.2 数据帧解包**：在 `awdld` 接收路径支持 `+HTC` 控制字段剥离及 Apple RFC 1042 封装的 802.3 A-MSDU 子帧解包（修复 `PID 0x05ec` / `0x05df` / `0x04c5` 大量 `unhandled frame` 丢帧问题）。([#30](https://github.com/zheznanohana/nekodrop/issues/30)、[#66](https://github.com/zheznanohana/nekodrop/issues/66)、[#87](https://github.com/zheznanohana/nekodrop/issues/87))
- **Intel 9462 与待机蓝牙唤醒**：1×1 网卡（如 9462 `8086:06F0`）建 BA 站不再强制置 `MIMO2`；待机蓝牙广播每 60 秒以完整 2.5 秒停顿重脉冲，并保留打开发送窗口时的独立新唤醒边沿，在遇到对端 8770 端口拒连（`WinError 10061`）时也会按冷却时间自动重脉冲唤醒。([#79](https://github.com/zheznanohana/nekodrop/issues/79))

### English

- **MT7922 / RZ616 concurrent scan fix:** merged [PR #86](https://github.com/zheznanohana/nekodrop/pull/86) (thanks `@YiHoooong`) enabling `MCU_UNI_CMD_SNIFFER (0x24)` to fix 0-beacon scans, and extended background-scan yielding to 15 s around active AirDrop traffic or fresh peer sync. ([#54](https://github.com/zheznanohana/nekodrop/issues/54), [#66](https://github.com/zheznanohana/nekodrop/issues/66), [#87](https://github.com/zheznanohana/nekodrop/issues/87))
- **Intel AX203 (8086:7740) experimental support (strictly Bz-isolated):** re-applied from [#83](https://github.com/zheznanohana/nekodrop/pull/83) / [#85](https://github.com/zheznanohana/nekodrop/pull/85) with critical isolation fixes: fixed `keep_on_channel()` busy-spinning non-Bz cards at 100% CPU, added missing `IWX_LINK_CONTEXT_MODIFY_QOS_PARAMS` for Bz listener EDCA, gated `RxReorder`, STA Block Ack, and Bz interrupt masks strictly to Bz so AX200/AX201/AX210/AX211 stay identical to v2.2.13, and guarded CNVi AUX access for discrete BE200 (`8086:272B`). ([#84](https://github.com/zheznanohana/nekodrop/issues/84), [#53](https://github.com/zheznanohana/nekodrop/issues/53))
- **iOS / iPadOS 26.2 frame parsing:** added `+HTC` stripping and RFC 1042-encapsulated 802.3 A-MSDU unwrapping in `awdld` (`PID 0x05ec` / `0x05df` / `0x04c5` unhandled frame drops). ([#30](https://github.com/zheznanohana/nekodrop/issues/30), [#66](https://github.com/zheznanohana/nekodrop/issues/66), [#87](https://github.com/zheznanohana/nekodrop/issues/87))
- **Intel 9462 & Standby BLE wake:** 1×1 cards (e.g. 9462 `8086:06F0`) no longer force `MIMO2` on BA stations; Standby BLE re-pulses every 60 s with a full 2.5 s stop gap while keeping independent fresh wake edges on send-window open and throttled re-pulses on `WinError 10061` refusal. ([#79](https://github.com/zheznanohana/nekodrop/issues/79))

---

## v2.2.13 (Preview / 预览版)

### 中文

- 深色主题下，窗口顶部的「已就绪，可收发」和其他状态文字会随主题变色，不再显示成难以辨认的黑字。 ([#80](https://github.com/zheznanohana/nekodrop/issues/80))

### English

- Fixed the title-bar status text staying black in dark mode. ([#80](https://github.com/zheznanohana/nekodrop/issues/80))

---

## v2.2.12 (Preview / 预览版) — 2026-11-26

### 中文

- **Apple ID 登录 `-27952` 与 `HTTP 503` 多配置回退与诊断（[#42](https://github.com/zheznanohana/nekodrop/issues/42)）**：
  - 保留 `iCloud/7.21` 默认配置不变；当账号收到 `-27952`（或回退阶段收到 `HTTP 503 / 403`、`-80045` 等头部/平台拒绝）时，按 Windows 平台优先顺序自动步进切换已校验的客户端标识：`7.21` → `icloud-15`（真实 `AuthKitWin/1` + `iCloud/15.3.149`）→ `itunes`（`iTunes/12.12.4.1`）→ `macos-akd`（`Mac OS X` + `akd/1.0`），并持久化有效配置名至 `client.txt`（兼容迁移旧 `15.10`）；
  - 回退配置下不再原地空等 45 秒，遇到 `HTTP 503` 快速切换下一配置，并在 `appleid.log` 中安全记录非 plist 响应的状态码、`Content-Type` 与前 120 字节错误摘要（不含任何凭据）。
- **安装器 `.cat` 签名 `0xC0000225` 回退与升级失败服务恢复（[#73](https://github.com/zheznanohana/nekodrop/issues/73)）**：
  - `installer/install.ps1` 在 `Set-AuthenticodeSignature` 对 `winawdl_regproxy.cat` / `winawdl_regproxy.dll` 签名失败（如 Windows 11 25H2 Build `26200.9974` 返回 `0xC0000225`）时，自动回退调用内置 `shell\signtool.exe` 签名并用 `Get-AuthenticodeSignature` / `signtool verify /pa` 验证；
  - 升级停止旧版 `NekoDropService` 前记录其运行状态，若后续步骤异常失败，自动尝试重启服务，避免原有可用服务停留在 `Stopped`。
- **界面优化与实验性开关**：
  - **雷达实时速度单行完整显示**：加宽节点状态行并禁止折行（悬停可看完整文案），微调上方节点最小轨道间距，避免第二行速度文字被中心电脑图标遮挡；
  - **待机 BLE 广播开关**：在 **设置 → 网卡与高级 → 实验性功能** 新增 **「待机 BLE 广播（后台持续可被发现）」** 开关（默认关闭，切换后自动重启引擎并下发 `NEKODROP_BLE_STANDBY`）。
- **MediaTek 驱动共享 32-bit KMDF 公共缓冲区辅助模块（[#74](https://github.com/zheznanohana/nekodrop/pull/74)，感谢 `@Yanlyn`）**：
  - 新增 `driver/common/` 共享分配器头文件与 `CTest` 单元测试。

### English

- **Apple ID `-27952` / `HTTP 503` multi-profile fallback & diagnostics ([#42](https://github.com/zheznanohana/nekodrop/issues/42)):**
  - Keeps `iCloud/7.21` unchanged by default; on `-27952` (or header/platform refusals such as `HTTP 503 / 403` and `-80045` on fallback), steps through Windows-first verified client profiles (`7.21` → `icloud-15` with `AuthKitWin/1` → `itunes` → `macos-akd`), persisting the working profile in `client.txt` (migrating legacy `15.10`);
  - Fails fast on fallback `HTTP 503` instead of sleeping 45 s per header and logs safe diagnostic snippets (status, `Content-Type`, 120-char excerpt, no secrets) on non-plist responses.
- **Installer `.cat` signing fallback & service recovery ([#73](https://github.com/zheznanohana/nekodrop/issues/73)):**
  - Falls back to bundled `shell\signtool.exe` (followed by signature verification) when `Set-AuthenticodeSignature` fails on `winawdl_regproxy.cat` / `.dll` (seen on Windows 11 25H2 build `26200.9974` with `0xC0000225`);
  - Records whether `NekoDropService` was running before stopping it and attempts to restart the service in `trap` if setup fails later.
- **UI refinements & experimental toggle:**
  - **Single-line radar transfer speed:** Widened node status text with `NoWrap` + tooltip and slightly raised `minOrbit` clearance so live speed stays readable clear of the center PC icon;
  - **Standby BLE beacon toggle:** Added **Standby BLE beacon (stay discoverable in background)** under **Settings → Card and advanced → Experimental** (`NEKODROP_BLE_STANDBY`, off by default, restarts engine on change).
- **Shared 32-bit KMDF common-buffer allocator for MediaTek queues ([#74](https://github.com/zheznanohana/nekodrop/pull/74), thanks `@Yanlyn`):**
  - Added `driver/common/` headers and `CTest` unit tests.

---

## v2.2.11 (Preview / 预览版) — 2026-11-26

### 中文

- **P0 严重修复：MediaTek MT7921 / RZ608（`14C3:7961`、`14C3:0608`）安全模式与 DMA 退出保护（[#72](https://github.com/zheznanohana/nekodrop/issues/72)）**：
  - **MT7921 强制按需模式（On-Demand Only）**：在 MT7921 真机重启稳定性充分验证之前，将 `14C3:7961` 与 `14C3:0608` 切换为仅按需接管（开机不自动接管、空闲自动交还原厂 `mtkwl6ex` 驱动、服务停止/系统关机时必定归还原厂驱动），避免系统重启后卡死在接管/蓝屏循环；已验证的 MT7922 / RZ616（`14C3:0616`、`14C3:7922`）保持支持 5 GHz 同时模式；
  - **加固 MT7921/MT7922 DMA 停止与关机时序**：`NekoDropService` 给 `nekodrop-radio-mtk.exe` 的优雅退出等待从 `2 秒` 延长至 `6 秒`；`mtkradio` 在收到 `quit`/关机信号时立即中断阻塞的 MCU 等待并在 join 工作线程前直接执行完整 `dma_disable(force=true)` + `wfsys_reset()`，确保 WFDMA 彻底停止（`TX/RX_DMA_BUSY == 0`）后再释放 AWE 物理内存页；
  - **增强 RegProxy 崩溃兜底 `close_ops`**：若进程异常终止，`RpEvtFileCleanup` 会自动关闭 WFDMA 与 PCIe MAC 中断、停用 TX/RX DMA、复位 WFDMA 逻辑并将 `WFSYS_SW_RST_B` 保持在复位态（正常 `close()` 完成后清除该兜底规则，保持 ROM 就绪态）。
- **MediaTek MT7921 切信道超时与收包卡死修复（[#72](https://github.com/zheznanohana/nekodrop/issues/72)）**：
  - 将 MT7921（`0x7961`）运行时 `CHANNEL_SWITCH` 超时从 `500 ms` 提升至 `1500 ms`（避免跨 80 MHz 子带校准时提前超时并触发重叠切换），并将 `SET_CHAN_DOMAIN` 5 GHz 带宽上限按芯片区分（MT7921 设为 80 MHz，MT7922 保持 160 MHz）；
  - 修复 `move_to()` 切信道失败一次后将 `move_failed` 反转清零、导致永久放弃回切 AWDL 信道的缺陷，改为带退避的持续重试；
  - 每次 `CHANNEL_SWITCH` 失败时同步重下发 `MCU_CE_CMD_SET_RX_FILTER`（按 Linux `mt7921_mcu_set_rxfilter` 改为 `wait_resp=false`，启动同时提速约 1 秒）并清零 `MT_ARB_SCR_RX_DISABLE`，防止接收通道被锁死；
  - 修正固件就绪日志芯片名显示（`0x7961` 正确输出 `MT7921 firmware booted and ready!`）。

### English

- **P0 Critical Safety Fix: MediaTek MT7921 / RZ608 (`14C3:7961`, `14C3:0608`) boot safety & DMA teardown hardening ([#72](https://github.com/zheznanohana/nekodrop/issues/72)):**
  - **MT7921 forced On-Demand only:** Switched `14C3:7961` and `14C3:0608` to On-Demand mode (`SupportsConcurrentWifi = false`) until reboot safety is verified on real hardware — Windows keeps the vendor `mtkwl6ex` driver at boot and while idle, and `Supervisor.Dispose()` always hands the card back on shutdown. Verified MT7922 / RZ616 (`14C3:0616`, `14C3:7922`) keep 5 GHz Concurrent mode;
  - **Hardened MT7921/MT7922 DMA shutdown sequence:** Increased `NekoDropService`'s graceful `"quit"` wait for `mtkradio` from `2 s` to `6 s`; `mtkradio` now aborts in-flight MCU waits immediately on shutdown and executes full `dma_disable(force=true)` + `wfsys_reset()` before joining worker threads or releasing AWE physical pages;
  - **Crash-safe RegProxy `close_ops`:** Added PCIe MAC interrupt disable, WFDMA logic reset, and `WFSYS_SW_RST_B` reset assertion to RegProxy's handle-cleanup ops (cleared on normal `dev.close()` after clean reset).
- **MediaTek MT7921 channel-switch timeout & RX freeze fixes ([#72](https://github.com/zheznanohana/nekodrop/issues/72)):**
  - Raised MT7921 (`0x7961`) runtime `CHANNEL_SWITCH` timeout from `500 ms` to `1500 ms` (preventing premature timeouts when calibrating a new 80 MHz subband) and set MT7921 `SET_CHAN_DOMAIN` 5 GHz max width to 80 MHz;
  - Fixed `move_to()` toggling `move_failed` back to `false` after a failed retune (which permanently abandoned returning to the AWDL channel), replacing it with bounded periodic retries;
  - Re-apply `MCU_CE_CMD_SET_RX_FILTER` (`wait_resp=false`, matching Linux `mt7921_mcu_set_rxfilter` and saving ~1 s at startup) and clear `MT_ARB_SCR_RX_DISABLE` whenever a channel switch fails;
  - Fixed firmware-ready log to print `MT7921` for `0x7961` instead of hardcoded `MT7922`.

---

## v2.2.10 (Preview / 预览版) — 2026-11-26

### 中文

- **发送/接收实时传输速率显示（带设置开关）**：
  - 在雷达视图与设备列表中，发送和接收进度旁按 250 ms 平滑窗口实时显示传输速率（如 `发送中 42% · 48.5 MB/s` / `接收中 60% · 46.2 MB/s`，自动在 `KB/s` 与 `MB/s` 间切换，窄雷达节点支持自动折行）；
  - 在 **设置 → 常规** 新增 **「传输时显示实时速率」** 开关（默认开启）。
- **发完大文件后 iPhone 消失自动重唤醒修复**：
  - 发送大文件进行中持续为目标对端保活，避免超过 20 秒的传输期间撞上 `PEER_SILENCE_SECONDS` 误判掉线；
  - 当已知对端在传输结束后撤掉 mDNS（`peer_gone`）且窗口仍处于查找状态时，自动触发一次 BLE 广播重脉冲（暂停 2.5 秒后以新广播事件重启，并在「所有人」模式下刷新随机哈希），让 iOS `sharingd` 无需息屏再亮屏即可重新响应并回到列表（15 秒冷却防抖）。
- **更新完成后启动方式可选（[#71](https://github.com/zheznanohana/nekodrop/pull/71)，感谢 `@GGBond-cer`）**：
  - 在 **设置 → 关于与更新** 新增 **「更新完成后启动」** 选项，可选择打开 **主面板**（默认）或静默启动到 **托盘**；
  - 安装脚本同步加入 `RestartApplications=no`，避免静默更新时 Inno Setup Restart Manager 与单实例交接竞态。

### English

- **Live AirDrop transfer speed display (with Settings toggle):**
  - Displays smoothed (250 ms window) real-time throughput (`KB/s` / `MB/s`) next to both send and receive progress in Radar and List views (with centered wrapping on narrow radar nodes);
  - Added **Show live transfer speed** toggle under **Settings → General** (on by default).
- **Post-transfer peer re-wake & active-transfer keepalive:**
  - Keeps the peer alive in `Looking` throughout active bulk uploads so transfers exceeding 20 s do not trigger premature `PEER_SILENCE_SECONDS` expiry;
  - Automatically re-pulses the Windows BLE AirDrop beacon (2.5 s pause + fresh `Start`, refreshing random bytes when not using Apple ID hashes, 15 s cooldown) whenever a known peer withdraws mDNS (`peer_gone`) while still looking, so iOS `sharingd` re-opens `_airdrop._tcp` without locking/unlocking the iPhone screen.
- **Choose main panel or tray after update ([#71](https://github.com/zheznanohana/nekodrop/pull/71), thanks `@GGBond-cer`):**
  - Added **After an update** (**Main panel** / **Tray**) under **Settings → About & updates**, passing `/SHOWAPP` to Inno Setup and setting `RestartApplications=no` to avoid Restart Manager race conditions.

---

## v2.2.9 (Preview / 预览版) — 2026-11-26

### 中文

- **吞吐性能里程碑（AX201 实测双向 50+ MiB/s，约 53 MB/s，0 丢包 / 0 警告）**：
  - 无线与数据面联合优化：零管道无锁共享内存数据面（4+4 MiB SHM + 手动复位事件）、8 KiB 接收 DMA 缓冲区、`ev_win.c` 公平轮询与 `pcap_dispatch` 32 帧批处理（消除接收侧 TCP ACK 饥饿）、8 MiB Wintun 环、流式 DVZip→CPIO 解包与 4 MiB 异步缓冲写入；
  - 修复 Intel AX201（22000 家族）开启高吞吐模式（HE80）时 `TLC_MNG_CONFIG_CMD` 触发 `UMAC SYSASSERT` 的问题，并同步修复 Gen3（AX210 / AX211 / AX411 / BE200）8 KiB 接收 DMA 需同时置位 `RB_SIZE_4K | RB_SIZE_EXT_8K` 的掩码缺陷。
- **MediaTek MT7922 / RZ616 深度修复（[#66](https://github.com/zheznanohana/nekodrop/issues/66)、[#54](https://github.com/zheznanohana/nekodrop/issues/54)）**：
  - 修复并发扫描 0 信标 / 找不到 Wi-Fi 的问题：将无效的 `MT7921_FILTER_BCN_PRBRESP` 位替换为与 Linux `mt7921_mcu_set_beacon_filter(false)` 一致的 `MCU_CE_CMD_SET_RX_FILTER` `mode=2 / FIF_BIT_CLR` 显式清位；
  - 修复 MT7922 单播数据发送卡死：首次向对端发送单播 QoS Data 帧时自动注册对端 WTBL 并启用 Connac2 固件速率自适应（RA），将重传上限 `REM_TX_COUNT` 从 `7` 提升至 `15`，避免广播 WCID 0 固定 54 Mbps 丢包；
  - 修复 RX A-MSDU 解包与环形缓冲区溢出保护：在 `MT_RXD4_NORMAL_PAYLOAD_FORMAT != 0` 时剥离 Connac2 头部 2 字节填充并在 `mtk_main.cpp` 中将 A-MSDU 拆分为标准 QoS Data MPDU 送给 `awdld`，同时拦截已处理的 Category 3 Block Ack / BAR 帧以消除 `awdld` 无关告警，并在日志中新增帧类型与发送统计。
- **Intel BE200（Wi-Fi 7）Bring-up 加固与诊断增强（[#53](https://github.com/zheznanohana/nekodrop/issues/53)）**：
  - Bz 架构 TX/RX 环描述符与字节计数表（`bc_tbl`）改为 4096 字节页对齐，MLD 模式跳过旧版 `IWX_TIME_QUOTA_CMD`；
  - 在 `start_monitor()` 各初始化命令后逐项检查 `CSR_INT` / `MSIX_HW_CAUSES` / `MSIX_FH_CAUSES`，并从 `ALIVE v4/v5/v7` 读取并完整转储双 LMAC（`LMAC0` + `LMAC1`）与 `UMAC` 错误表。
- **Hyper-V / WinNAT 保留端口冲突回退与诊断（[#30](https://github.com/zheznanohana/nekodrop/issues/30)）**：
  - 当 Hyper-V / WSL2 / Docker 占用覆盖 `8771-8779` 的 100 端口排除段导致 `WinError 10013` 时，AirDrop 接收端自动回退至 `18771-18779` 与 `28771-28779` 端口段（同步放行对应的链路本地入站防火墙规则）；
  - 诊断报告 `report.ps1` 新增 IPv6 TCP 排除端口段输出（`netsh interface ipv6 show excludedportrange protocol=tcp`）。
- **Apple ID 登录日志脱敏导出与标准错误捕获（[#42](https://github.com/zheznanohana/nekodrop/issues/42)）**：
  - 修复 `AppleId.cs` 异步排空并记录 `appleid.exe` / `appleid-anisette.exe` 的 `stderr` 输出与退出码至 `appleid.log`；
  - 在「Apple ID 登录弹窗」和「设置 → Apple ID」页新增「导出登录日志…」按钮（自动脱敏邮箱、用户名、电脑名与认证头），同时由 `report.ps1` 自动收录脱敏后的 `appleid.log`。
- **实验性功能：待机 BLE 广播（[#69](https://github.com/zheznanohana/nekodrop/pull/69)，感谢 `@sh17632`）**：
  - 新增环境变量开关 `NEKODROP_BLE_STANDBY=1`（默认关闭），开启后可在待机时维持低占空比 BLE AirDrop 广播以便快速唤醒。
- **客户端自动接收状态同步**：修复自动接收文件时主界面雷达与传输列表进度不同步的问题。

### English

- **Throughput milestone (50+ MiB/s / ~53 MB/s bidirectional on Intel AX201, 0 drops / 0 warnings):**
  - Lock-free zero-pipe SHM data plane (4+4 MiB SHM + manual-reset event), 8 KiB RX DMA buffers, fair polling in `ev_win.c` + 32-frame batching in `pcap_dispatch` (eliminating RX-side TCP ACK starvation), 8 MiB Wintun ring, streaming DVZip→CPIO extraction, and 4 MiB async buffered file writer;
  - Fixed AX201 (22000 family) `UMAC SYSASSERT` on `TLC_MNG_CONFIG_CMD` under HE80 mode, and fixed Gen3 (AX210 / AX211 / AX411 / BE200) 8 KiB RX DMA to set `RB_SIZE_4K | RB_SIZE_EXT_8K` matching Linux `ctxt-info-v2.c`.
- **MediaTek MT7922 / RZ616 fixes ([#66](https://github.com/zheznanohana/nekodrop/issues/66), [#54](https://github.com/zheznanohana/nekodrop/issues/54)):**
  - Fixed 0-beacon scan failures by replacing invalid `MT7921_FILTER_BCN_PRBRESP` with Linux-matching `MCU_CE_CMD_SET_RX_FILTER` `mode=2` (`MT7921_FIF_BIT_CLR`) explicit flag clearing;
  - Fixed unicast TX stalls by auto-registering peer WTBL entries on first unicast QoS Data frame so Connac2 firmware Rate Adaptation drives retries (raising `REM_TX_COUNT` from 7 to 15) instead of fixed 54 Mbps on broadcast WCID 0;
  - Added Connac2 2-byte A-MSDU pad stripping (`MT_RXD4_NORMAL_PAYLOAD_FORMAT`), RX A-MSDU de-aggregation into standard QoS Data MPDUs for `awdld`, RX reassembly overflow drop guard, suppression of already-handled Category 3 Block Ack / BAR forwarding, and richer scan/TX counters.
- **Intel BE200 (Wi-Fi 7) bring-up hardening & diagnostics ([#53](https://github.com/zheznanohana/nekodrop/issues/53)):**
  - Page-aligned (4096 B) Bz ring descriptors and `bc_tbl`, skipped legacy `IWX_TIME_QUOTA_CMD` on MLD firmware, added per-command `CSR_INT` / `MSIX` fault checks in `start_monitor()`, and dumped both LMAC0 and LMAC1 (`lmac_data[1]`) plus UMAC error tables.
- **Hyper-V / WinNAT excluded port fallback & diagnostics ([#30](https://github.com/zheznanohana/nekodrop/issues/30)):**
  - Added separated fallback port ranges `18771-18779` and `28771-28779` (in both `engine.py` and the link-local Windows Firewall rule) so a 100-port Hyper-V exclusion block over `8771-8779` (`WinError 10013`) no longer prevents the AirDrop receiver from starting;
  - Added `netsh interface ipv6 show excludedportrange protocol=tcp` output to `report.ps1`.
- **Apple ID sign-in log capture & redacted export ([#42](https://github.com/zheznanohana/nekodrop/issues/42)):**
  - Concurrently drains and logs `appleid.exe` / `appleid-anisette.exe` `stderr` and exit codes into `appleid.log`;
  - Added an **Export sign-in log…** button in both the Apple ID sign-in dialog and Settings → Apple ID (automatically redacting e-mails, usernames, computer names, and auth headers), and included redacted `appleid.log` in `report.ps1`.
- **Experimental standby BLE beacon ([#69](https://github.com/zheznanohana/nekodrop/pull/69), thanks `@sh17632`):**
  - Opt-in via `NEKODROP_BLE_STANDBY=1` (off by default) to keep low-duty-cycle BLE AirDrop advertising active while on standby.
- **Client UI:** Synced auto-accepted incoming transfers with the radar and transfer list progress views.

---

## v2.2.8 (Stable / 稳定版) — 2026-11-25

### 中文

- **MediaTek MT7922 / RZ616 信道切换超时修复、HE80 2SS LWTBL 与扫描优化（[#65](https://github.com/zheznanohana/nekodrop/pull/65)，感谢 `@YiHoooong`）**：
  - 将 `mtkradio` 运行时信道切换超时 `move_timeout_ms` 从 `60 ms` 提升至 `500 ms`（适配 MT7922 5 GHz 125–453 ms 切道耗时），并在 `CHANNEL_SWITCH` 失败路径下始终恢复 `MT_WF_RFCR_BAND0` 接收过滤器，避免 AWDL 永久失聪（`0 awdl`）；
  - 为 MT7922 启用 Wi-Fi 6（HE80 2SS）BSS 与对端 LWTBL（`STA_REC_PHY` / `STA_REC_HE` / `STA_REC_HE_V2` / `STA_REC_RA` / `STA_REC_STATE`），并在 HW TX BA 数据帧上放开固件速率自适应（RA）；
  - 并发扫描切道改用 `CH_SWITCH_SCAN_BYPASS_DPD` 跳过冗余 DPD 校准以降低扫描耗时，并同步下发带 `FIF_BCN_PRBRESP_PROMISC` 的 `MCU_CE_CMD_SET_RX_FILTER` 修复扫描期间漏收信标/探测响应的问题。
- **实验性功能：高吞吐模式（Wi-Fi 6 HE80 + MTU 1500）（参考 [`YiHoooong/owly`](https://github.com/YiHoooong/owly/tree/feat/windows-mtkradio)）**：
  - 在「设置 → 高级 → 实验性」新增 **高吞吐模式（Wi-Fi 6 HE80 + MTU 1500）** 开关（默认关闭）；
  - 开启后 `awdld` 在 5 GHz 80 MHz 下通过 AWDL Data Path State TLV 12 广播 Wi-Fi 6（HE80）能力（`-H`），并将 `awdl0` Wintun MTU 从 `1450` 提升至 `1500`（`-M 1500`），配合 `awdld` 已有 TCP GRO 合并与 MT7922 / Intel AX 网卡进一步提升双向吞吐。

### English

- **MediaTek MT7922 / RZ616 channel-switch timeout fix, HE80 2SS LWTBL & scan improvements ([#65](https://github.com/zheznanohana/nekodrop/pull/65), thanks `@YiHoooong`):**
  - Raised `mtkradio` `move_timeout_ms` from `60 ms` to `500 ms` for real MT7922 5 GHz switch times (125–453 ms) and always calls `restore_rx_filter()` on `CHANNEL_SWITCH` failure so `MT_WF_RFCR_BAND0` never stays permanently deaf;
  - Enabled Connac2 Wi-Fi 6 (HE80 2SS) BSS and peer LWTBL (`STA_REC_PHY`, `STA_REC_HE`, `STA_REC_HE_V2`, `STA_REC_RA`, `STA_REC_STATE`) with firmware Rate Adaptation on HW TX BA frames;
  - Uses `CH_SWITCH_SCAN_BYPASS_DPD` during off-channel scan dwells to cut scan latency, and sends `MCU_CE_CMD_SET_RX_FILTER` synchronously with `MT7921_FILTER_BCN_PRBRESP` before `restore_rx_filter()`.
- **Experimental: High-throughput mode (Wi-Fi 6 HE80 + MTU 1500) (inspired by [`YiHoooong/owly`](https://github.com/YiHoooong/owly/tree/feat/windows-mtkradio)):**
  - Added an opt-in **High-throughput mode (Wi-Fi 6 HE80 + MTU 1500)** toggle under Settings → Experimental (off by default);
  - Passes `-H -M 1500` to `awdld`, advertising Apple AWDL Wi-Fi 6 (HE80) in Data Path State TLV 12 on 5 GHz 80 MHz and raising `awdl0` Wintun MTU from `1450` to `1500`.

---

## v2.2.7 (Stable / 稳定版) — 2026-11-25

### 中文

- **更新器实时下载速率显示（[#64](https://github.com/zheznanohana/nekodrop/pull/64)，感谢 `@GGBond-cer`）**：
  - 设置页检查并下载更新时，在进度百分比旁以约 500 ms 间隔实时显示当前下载速率（自动在 `KB/s` 与 `MB/s` 间切换），并在下载完成时汇报平均速率。
- **更新器动态系统代理、浏览器同源 Web 回退与手动下载兜底（[#62](https://github.com/zheznanohana/nekodrop/issues/62)）**：
  - 不再复用启动时固化的静态 `HttpClient`，改为每次检查与下载时实时读取当前 Windows 系统代理（含开机自启后才开启 Clash / v2rayN / VPN 代理的场景，以及 `HTTPS_PROXY` / PAC / TUN 模式）；
  - 当 `api.github.com` 失败、超时或被限流时，自动回退到与浏览器相同的 `github.com/zheznanohana/nekodrop/releases/latest` 及 `releases.atom` 网页通道，并在校验发布页公布的 64 位 SHA-256 摘要后直接支持一键更新；
  - 无论检查更新失败、API 限流还是下载失败，设置页状态栏均始终展示「打开下载页」兜底按钮，一键跳转到 GitHub Releases 手动下载。

### English

- **Live update download speed in Settings ([#64](https://github.com/zheznanohana/nekodrop/pull/64), thanks `@GGBond-cer`):**
  - Displays live download throughput (`KB/s` / `MB/s`, sampled every ~500 ms) next to the download percentage in Settings, plus the overall average on completion.
- **Dynamic system proxy, browser-style web fallback, and manual Releases fallback in Updater ([#62](https://github.com/zheznanohana/nekodrop/issues/62)):**
  - Replaced the long-lived static `HttpClient` with fresh per-operation `SocketsHttpHandler` clients that dynamically resolve the current Windows user proxy (`HKCU\...\Internet Settings`, plus `HttpClient.DefaultProxy` for env vars / PAC / TUN VPNs) so enabling a VPN after boot works immediately;
  - Automatically falls back to browser-accessible `github.com` release endpoints (`/releases/latest` and `releases.atom`) whenever `api.github.com` fails, times out, or is rate-limited, still verifying the published 64-hex SHA-256 digest before running any installer;
  - Always surfaces the "Open Releases" fallback button in Settings on update check or download failures.

---

## v2.2.6 (Stable / 稳定版) — 2026-11-25

### 中文

- **并发模式 Wi-Fi 站点关联（Association Request）合规性与首连稳定性修复（[#60](https://github.com/zheznanohana/nekodrop/issues/60)）**：
  - 修复启动后首次接入 Wi-Fi 时 `_state_since` 尚未对齐当前时钟导致跳过等待信标（`Listening`）、在未读取路由器能力前直接发起认证的问题；
  - 关联请求帧补齐 IEEE 802.11 规范字段：对加密网络设置 Capability Info 的 `Privacy`（`0x0010`）位并按路由器信标对齐 `Short Slot Time`（`0x0400`），过滤 Supported / Extended Rates 中的 BSS Membership Selectors（避免在未携带 HE/EHT IE 时误宣称 Wi-Fi 6/7 成员资格），并在路由器广播 WMM 时携带标准 WMM Information Element（802.11n/ac HT/VHT 必需）；
  - 当路由器拒绝关联（如 `status 45`）时，在日志中输出无隐私泄露的信标安全上下文（`ap_capab`、`rsn_caps`、`wmm`、`akm`、`pmf`、`ap_rsn` 十六进制），便于精确定位特殊路由器兼容问题。

### English

- **Concurrent-mode Wi-Fi station Association Request compliance & first-join beacon wait fix ([#60](https://github.com/zheznanohana/nekodrop/issues/60)):**
  - Anchored `_state_since` on the first `tick()` after `start()` and reset `_beacon_seen`, preventing the initial Wi-Fi join at startup from timing out `State::Listening` immediately and authenticating before any AP beacon is parsed;
  - Made `send_assoc()` conform to IEEE 802.11 / 802.11n/ac expectations: sets the `Privacy` (`0x0010`) capability bit on protected networks, mirrors `Short Slot Time` (`0x0400`) from the AP beacon, filters out BSS membership selectors (`> 54 Mb/s`, such as HT/VHT/HE/EHT/SAE-H2E) from Supported/Extended Rates so the station never claims HE/EHT membership without HE/EHT IEs, and appends the standard WMM Information Element whenever the AP advertises WMM;
  - Logs non-sensitive AP security context (`ap_capab`, `rsn_caps`, `wmm`, `akm`, `pmf`, raw `ap_rsn` hex) whenever an AP refuses association (e.g., `status 45`) to speed up router-specific diagnosis.

---

## v2.2.5 (Stable / 稳定版) — 2026-11-25

### 中文

- **Realtek RTL8852CE 切 5 GHz 80 MHz 信道彻底修复（[#32](https://github.com/zheznanohana/nekodrop/issues/32)）**：
  - 定位到 `winawdl_radio` 在进入会话前将日志级别提高到 `Warn`，导致此前用 `logger->info()` 输出的 `event: peer-channel` 与 `peer sequence` 被全部静默丢弃，RTL8852CE 一直锁死在 2.4 GHz 信道 6（20 MHz）无法切至 5 GHz 信道 44 / 149（80 MHz）；
  - 改为 `logger->warn()` 并在解析 TLV 18 前剔除尾部 4 字节 FCS，RTL8852CE 现可正常识别 iPhone 5 GHz 信道、记住信道并在按需唤醒时直接启动在 5 GHz 80 MHz，大幅提升传输速率与发现速度。
- **MediaTek MT7922 / MT7921 归还网卡前执行优雅 WFSYS 复位（[#54](https://github.com/zheznanohana/nekodrop/issues/54)）**：
  - 此前关闭 AirDrop 时服务直接强杀 `nekodrop-radio-mtk.exe`，导致 `MtkDevice::close()` 中的 `wfsys_reset()` 从未执行，Linux 固件残留在网卡芯片 RAM 中，Windows 重新绑定 MediaTek 官方驱动后偶发「Wi-Fi 不可用 / 找不到网络」；
  - 现支持通过标准输入发送 `quit` 命令优雅退出（最长等待 2 秒），在把网卡交还给 Windows 前完整执行 `dma_disable()` 与 `wfsys_reset()` 恢复至干净 ROM 状态。

### English

- **Fixed Realtek RTL8852CE 5 GHz 80 MHz channel switching ([#32](https://github.com/zheznanohana/nekodrop/issues/32)):**
  - `winawdl_radio` raises its logger level to `Warn` before entering `serve_client()`, silently dropping the `logger->info()` lines for `event: peer-channel` and `peer sequence` and leaving RTL8852CE stuck on 2.4 GHz channel 6 (20 MHz);
  - Switched both notifications to `logger->warn()` and stripped trailing 4-byte FCS before walking AWDL TLV 18, allowing RTL8852CE to move to 5 GHz channel 44 / 149 (80 MHz) and remember it across OnDemand wakes.
- **Graceful WFSYS reset before MediaTek MT7922 / MT7921 driver handback ([#54](https://github.com/zheznanohana/nekodrop/issues/54)):**
  - Previously `KillDaemons()` terminated `nekodrop-radio-mtk.exe` immediately without running `MtkDevice::close()` / `wfsys_reset()`, leaving Linux firmware resident in chip RAM and occasionally causing Windows' MediaTek driver to report "Wi-Fi unavailable / no networks found";
  - `Supervisor` now sends `quit` over stdin and waits up to 2 s for `mtkradio` to run `dma_disable()` + `wfsys_reset()` cleanly before handing the card back to Windows.

---

## v2.2.4 (Stable / 稳定版) — 2026-11-25

### 中文

- **AirDrop `/Discover` & `/Ask` 协议头与混合链接分享修复**：
  - 为 `/Discover` 与 `/Ask` 的二进制 plist 响应补齐 `Content-Type: application/octet-stream` 头，并在 `/Discover` 响应中返回规范的 `StatusCode`（所有人 `100` / 联系人匹配 `200`）；
  - 纯链接分享（无文件上传）在回复 `/Ask 200` 时携带 `Connection: close` 避免连接悬挂 30 秒超时；针对 B 站等同时携带 `Files` 与 `Items` 的混合分享，若手机端后续发起附属封面 `/Upload`，服务端正常接收并回复 `200 OK`（且不重复弹出多余通知），缓解手机端显示「失败」的问题。
- **低占空比 AWDL（2/16 槽位）与 mDNS QU 单播回复优化（[#30](https://github.com/zheznanohana/nekodrop/issues/30)、[#51](https://github.com/zheznanohana/nekodrop/issues/51)）**：
  - `mdns.py` 支持 RFC 6762 `QU`（单播响应请求）标志：当苹果设备带 `QU` 位查询 `_airdrop._tcp.local` 或主机地址时，除组播外额外向查询端直发单播响应（走 AWDL 802.11 L2 ACK + 重传队列），显著提升对端仅在 2/16 槽位在信道时的发现与解析成功率；
  - `iwxradio` 将单播重传窗口从 `400 ms` 放宽至 `600 ms`（覆盖超过两个完整的 16 槽位 AWDL 周期），并在 `sender.py` 超时日志中标明具体阶段与端口（`tcp:<port>` / `tls:<port>` / `http:<port>`）便于进一步排查。

### English

- **AirDrop `/Discover` & `/Ask` HTTP headers and mixed link/file share handling:**
  - Added `Content-Type: application/octet-stream` to `/Discover` and `/Ask` binary plist responses and included `StatusCode` (`100` for Everyone / `200` for contact match) in `/Discover`;
  - Close pure link-only `/Ask` connections cleanly (`Connection: close`) instead of idling 30 s to timeout; for mixed `Files + Items` app shares (e.g. Bilibili), cleanly accept any follow-up sidecar `/Upload` with `200 OK` without firing a duplicate toast.
- **Low-duty AWDL (2/16 slots) & mDNS QU unicast reply improvements ([#30](https://github.com/zheznanohana/nekodrop/issues/30), [#51](https://github.com/zheznanohana/nekodrop/issues/51)):**
  - Added RFC 6762 `QU` unicast-response support in `mdns.py` so queries from Apple peers with the `QU` bit set receive a L2-ACKed unicast reply in addition to multicast;
  - Extended `iwxradio` unicast resend window from `400 ms` to `600 ms` (> 2 full 16-slot AWDL cycles) and tagged `sender.py` `Unreachable` timeouts with exact phase and port (`tcp:<port>` / `tls:<port>` / `http:<port>`).

---

## v2.2.3 (Stable / 稳定版) — 2026-11-25

### 中文

- **苹果 JPEG 2000（`.jp2`）封面图原生解码**：引入纯托管 .NET 的 `CoreJ2K.Windows` 解码器，解决 Windows WIC 不支持苹果 AirDrop `FileIcon`（`.jp2`）导致 B 站、视频和询问通知不显示封面图的问题。
- **YouTube 16:9 无黑边封面 & B 站 / YouTube 视频标题显示**：
  - YouTube 封面改用纯 16:9 接口（优先 `maxresdefault.jpg`，回退 `mqdefault.jpg`），消除此前 `hqdefault.jpg`（4:3）在通知顶部的黑边；
  - 收到 YouTube / B 站链接时自动获取视频标题与高清宽屏封面（YouTube oEmbed + `16:9` 封面 / B 站页面 OpenGraph 标题与宽屏封面，3.5 秒超时静默降级至本地 `.jp2` 封面），在系统通知与传输历史中直接显示标题与无黑边封面图。

### English

- **Native Apple JPEG 2000 (`.jp2`) `FileIcon` decoding:** Added pure-managed `CoreJ2K.Windows` to decode Apple's `.jp2` AirDrop preview icons (unsupported by Windows WIC), enabling hero cover previews for Bilibili shares, videos, and Ask prompts.
- **16:9 letterbox-free YouTube covers & video titles:**
  - Switched YouTube cover fetching to pure 16:9 thumbnails (`maxresdefault.jpg` with `mqdefault.jpg` fallback), removing the black bars from 4:3 `hqdefault.jpg`;
  - Automatically fetch video titles and HD widescreen covers for YouTube (oEmbed + 16:9) and Bilibili (OpenGraph, with automatic fallback to decoded local `.jp2` `FileIcon` if offline), displaying them in both toast notifications and transfer history.

---

## v2.2.2 (Preview / 预览版) — 2026-11-25

### 中文

- **通知封面大图预览（B 站 / YouTube / 询问通知 / 视频）**：
  - 提取 AirDrop `/Ask` 中的 `FileIcon` 预览图（支持 JPEG / PNG，自动通过 WIC 转换苹果 JPEG 2000 缩略图）：询问通知在点击接受前就能看到预览图；B 站分享、视频及 HEIC 照片在完成通知里也会显示封面大图。
  - 收到 YouTube 链接（`youtube.com/watch`、`youtu.be`、`shorts` 等）且发送方未附带 `FileIcon` 时，自动拉取视频封面图（`i.ytimg.com`，2.5 秒超时静默降级）并在通知中预览。

### English

- **Hero cover previews for Bilibili, YouTube, Ask prompts, and videos:**
  - Extract `FileIcon` preview thumbnails directly from AirDrop `/Ask` payloads (JPEG / PNG, plus WIC conversion for Apple JPEG 2000 thumbnails) so Ask notifications show a preview before accepting, and Bilibili links, videos, and HEIC photos display cover art in completion notifications.
  - For YouTube links (`youtube.com/watch`, `youtu.be`, `shorts`, etc.) without an attached `FileIcon`, automatically fetch the video's static cover thumbnail from `i.ytimg.com` (2.5 s timeout, silent fallback if offline).

---

## v2.2.1 (Preview / 预览版) — 2026-11-25

### 中文

- **自动同意接收（关闭 / 仅限联系人 / 全部）**：
  - 设置 → 网络与接收新增 **自动同意接收** 三档切换：关闭（每次询问）、仅限联系人（对自己的设备和 Apple ID 通讯录免询问，由引擎校验联系人哈希）、全部（免询问直接接收所有文件与链接，并弹出带预览图/复制/打开按钮的完成通知）。
  - 主面板状态胶囊下拉菜单和右键托盘菜单同步提供快捷 **自动同意接收** 开关；询问通知新增 **总是接受** 按钮。
- **App 链接分享增强（B 站等）**：
  - 扩展 `airdrop/transfer.py`、`receiver.py`、`engine.py` 与客户端 `.txt` 链接识别：当 App 同时附带封面图和链接（如 B 站分享）或发送含 URL 的纯文本 `.txt` 时，自动提取安全 `http(s)://` 链接并弹出 **打开链接 / 复制链接** 通知。
- **Apple ID 登录 503 修复（[#42](https://github.com/zheznanohana/nekodrop/issues/42)）**：
  - 扩展 `scripts/patch-appleid.py`：首轮密码认证遇到 HTTP 503 / 连接中断自动重试（最多 3 次）；二步验证 `/validate` 遇到 HTTP 502/503/504 时自动尝试 Apple AuthKit 备用验证端点 `/auth/verify/trusteddevice/securitycode` 并退避重试。
- **AX211 / 高碎片内存环境（WSL / Hyper-V / VMware）启动与端口修复（[#30](https://github.com/zheznanohana/nekodrop/issues/30)）**：
  - 修复 `iwxradio` DMA 扩容预算重复扣减已锁定内存导致空闲 3 GiB 以上仍提前停止扫描的问题，并支持 64 MiB 细粒度尾批扩容（始终为 Windows 保留至少 1 GiB 或 25% 可用内存，切分完立即 `trim()` 归还 99% 以上内存）。
  - 修复 Windows Hyper-V / WSL 保留端口范围触发 `WinError 10013 (EACCES)` 时 AirDrop 接收端未切换到备用端口（8772–8779）的问题。

### English

- **Auto-accept modes (Off / Contacts / Everyone):**
  - Added a 3-way **Auto-accept incoming** control in *Settings → Network*: Off (always ask), Contacts (auto-accept your own Apple ID devices & contacts verified by the engine), or Everyone (skip Ask prompts and show a single rich completion toast).
  - Added a quick **Auto-accept** toggle in the status pill popover and tray menu, plus an **Always accept** button on Ask notifications.
- **App link sharing (Bilibili, etc.):**
  - Extended `airdrop/transfer.py`, `receiver.py`, `engine.py`, and client `.txt` detection to safely extract `http(s)://` URLs from mixed file+item asks and small `.txt` shares, showing **Open link / Copy link** notifications.
- **Apple ID HTTP 503 resilience ([#42](https://github.com/zheznanohana/nekodrop/issues/42)):**
  - Extended `scripts/patch-appleid.py` to retry transient 503/unreachable errors on the initial password round and fall back to Apple's `/auth/verify/trusteddevice/securitycode` endpoint when `/GsService2/validate` returns 502/503/504.
- **AX211 / fragmented-RAM (WSL / Hyper-V / VMware) DMA & port fixes ([#30](https://github.com/zheznanohana/nekodrop/issues/30)):**
  - Fixed `iwxradio`'s DMA pool grow budget double-counting already-locked pages (which stopped scanning at 2 GiB with >3 GiB still free) and enabled partial final batches down to 64 MiB while always keeping at least 1 GiB or 25% of pre-lock free RAM for Windows.
  - Fixed `_bind_spare` in the AirDrop engine to also fall back to spare ports 8772–8779 on Windows `WinError 10013` (`EACCES`, caused by Hyper-V / WSL excluded port ranges), not only `EADDRINUSE`.

---

## v2.2.0 (Preview / 预览版) — 2026-11-25

### 中文

- **传输历史**：
  - 主面板底部升级为 `最近收到 / 最近发送` 切换，右侧新增 **全部历史** 入口，打开独立历史窗口（支持按全部 / 收到 / 发送筛选、搜索、一键复制、打开、再次发送与清空），记录持久化保存在 `%LocalAppData%\nekodrop\history.json`（最多保留 200 条）。
  - 修复此前客户端读取引擎 `stored` 事件字段名不匹配（`files` vs `names`）导致主面板「最近收到」始终为空的问题。
- **通知栏「复制到剪贴板」与大图预览**（交互思路参考 [DropBridge](https://github.com/ndpyzwy-0w0/DropBridge)）：
  - 收到图片时，Windows 系统通知支持大图预览（Hero Image）以及 **复制到剪贴板** / **打开文件夹** 按钮；复制图片时同时写入位图（`Bitmap`，微信/QQ 可直接粘贴图片）与文件列表（`FileDrop`，资源管理器可直接粘贴文件），多文件接收支持整批复制到剪贴板。
  - 收到链接时，通知支持一键 **打开链接** / **复制链接**。
  - `nekodrop:copy` 协议仅允许访问历史记录或接收目录内的文件，避免外部链接滥用。
- **App 链接分享增强（B 站等）**：
  - 扩展 `airdrop/transfer.py`、`receiver.py` 与 `engine.py`：除纯 URL 外，也能从带标题文案的分享内容（如 B 站 App 分享文本+链接）及字典条目中安全提取 `http(s)://` 链接并保存为 `.url`，询问弹窗和雷达气泡会直接显示链接域名（如 `1 个链接 (b23.tv)`）。
- **HEIC / 实况照片自动转换与格式选项**（实况图/HEIC 自动生成 JPG 副本思路参考 [DropBridge](https://github.com/ndpyzwy-0w0/DropBridge)）：
  - 设置 → 网络与接收新增 **接收与自动转换** 卡片：支持切换 **照片与视频格式**（`兼容 (JPG)` 让 iPhone 发送前自动转码 / `原格式 (HEIC)` 保留原始 HEIC 与 HEVC），并新增 **收到 HEIC / 实况照片时自动生成 JPG** 开关（通过 Windows WIC 在同目录生成 `.jpg` 副本并保留原文件，同时合并实况照片的 `.HEIC + .MOV` 为单条历史记录和单条通知）。
- **文档**：合并 [@Yanlyn](https://github.com/Yanlyn) 的 [#58](https://github.com/zheznanohana/nekodrop/pull/58)（Windows + Intel AX201 校园网 eduroam PEAP/MSCHAPv2 基线记录）。

### English

- **Transfer history:**
  - Upgraded the bottom section of the main panel to a **Received / Sent** switcher with an **All history** button opening a dedicated History window (filter by All / Received / Sent, search, copy to clipboard, open, resend, and clear), persisted to `%LocalAppData%\nekodrop\history.json` (up to 200 entries).
  - Fixed a field-name mismatch (`files` vs `names`) when reading the engine's `stored` event that left the main panel's "Recently received" list empty.
- **Toast "Copy to clipboard" & hero image preview** (UX inspired by [DropBridge](https://github.com/ndpyzwy-0w0/DropBridge)):
  - Received photos now show a hero preview in Windows notifications with **Copy to clipboard** (writing both `Bitmap` for chat apps and `FileDrop` for Explorer) and **Open folder** buttons; multi-file batches copy the entire batch.
  - Received web links show **Open link** and **Copy link** buttons.
  - `nekodrop:copy` restricts protocol access to recorded transfers or files inside the configured SaveFolder.
- **App link sharing (Bilibili, etc.):**
  - Extended `airdrop/transfer.py`, `receiver.py`, and `engine.py` to safely extract `http(s)://` URLs even when apps wrap links with title text or omit `TransferType.links` on file-less asks, and display the link host (e.g., `1 link(s) (b23.tv)`) in Ask notifications.
- **HEIC / Live Photo auto-conversion & media format toggle** (sibling JPG copy UX inspired by [DropBridge](https://github.com/ndpyzwy-0w0/DropBridge)):
  - Added a **Receiving & conversion** card in *Settings → Network*: choose **Compatible (JPG)** vs **Original (HEIC)** media negotiation, and toggle **Auto-create JPG for HEIC / Live Photos** (generates a sibling `.jpg` via Windows WIC while keeping originals intact, and merges Live Photo `.HEIC + .MOV` pairs into a single history entry and notification).
- **Docs:** Merged [#58](https://github.com/zheznanohana/nekodrop/pull/58) from [@Yanlyn](https://github.com/Yanlyn) (eduroam PEAP/MSCHAPv2 baseline on Windows + Intel AX201).

---

## v2.1.6 (Preview / 预览版)

### 中文

- BE200 / Killer BE1750x：启动 AirDrop 监听时，让固件自己管理接收缓冲，并去掉只在连上路由器后才需要的组播设置。针对 [#53](https://github.com/zheznanohana/nekodrop/issues/53) 刚启动就掉线的问题。
- BE200 / Killer BE1750x：按固件要求更新 AirDrop 设备地址，等网卡接受后才用新地址收发。
- AX211：先给需要连续内存的固件和队列留位置，再分配单页缓冲，减少内存碎片导致的启动失败。 [#30](https://github.com/zheznanohana/nekodrop/issues/30)
- AX201：修正并发模式下部分 5 GHz 信道的 80 MHz 设置，包括信道 140。 [#50](https://github.com/zheznanohana/nekodrop/issues/50)

### English

- BE200 / Killer BE1750x: let firmware manage receive buffering when AirDrop starts listening, and omit multicast configuration meant for an associated Wi‑Fi connection. Addresses the immediate startup failure in [#53](https://github.com/zheznanohana/nekodrop/issues/53).
- BE200 / Killer BE1750x: switch to the new AirDrop address only after the firmware accepts it.
- AX211: reserve contiguous memory for firmware and queues before allocating single-page buffers. [#30](https://github.com/zheznanohana/nekodrop/issues/30)
- AX201: correct 80 MHz setup for additional 5 GHz channels in Concurrent mode, including channel 140. [#50](https://github.com/zheznanohana/nekodrop/issues/50)

---

## v2.1.5 (Preview / 预览版)

### 中文

- Intel 网卡启动时如果遇到固件崩溃，nekodrop 会把网卡交还给 Windows 驱动，省去一轮轮的重启。想再试，可以在窗口里点「重试」。[#50](https://github.com/zheznanohana/nekodrop/issues/50) · [#53](https://github.com/zheznanohana/nekodrop/issues/53)

### English

- If Intel Wi-Fi firmware crashes during startup, nekodrop hands the card back to the Windows driver instead of restarting it repeatedly. Select **Retry** in the window to try again. [#50](https://github.com/zheznanohana/nekodrop/issues/50) · [#53](https://github.com/zheznanohana/nekodrop/issues/53)

---

## v2.1.4 (Preview / 预览版) — 2026-11-25

### 中文

- **隐藏 Wi-Fi**：在「已保存的网络」里点「连接」就能重连，省去重输网络名和密码。Windows 里的手动连接设置照旧。
- **MT7921 / MT7922**：边联网边用 AirDrop 时，后台 Wi-Fi 扫描会给收发文件让路。扫描过程中也会定期切回 AirDrop 信道。
- **Apple ID**：提交验证码遇到 HTTP 502、503 或 504 时，会自动重试，最多三次。
- **Intel BE200 / Killer BE1750x**：修复了导致 AirDrop 反复显示「准备中」的启动超时。
- **MT7902**：网卡所需内存暂时不足时，程序会等一会儿再重试，避免连续重启。
- **Intel 网卡**：发送队列会跳过已送达或超过重试期限的帧，让新数据继续发出去。
- **macOS 设备发现**：修正了 Mac 查询接收端地址时的回复，返回可用的 IPv6 地址。
- **蓝牙**：Windows 启动蓝牙广播失败时，发送窗口会提示检查蓝牙，或者在对方设备上打开 AirDrop 分享面板。

### English

- **Hidden Wi-Fi:** Select **Connect** next to a saved network to rejoin it without typing the name or password again. Windows networks set to connect manually keep that setting.
- **MT7921 / MT7922:** Background Wi-Fi scans now yield to AirDrop transfers in Concurrent mode. Scans also return to the AirDrop channel regularly.
- **Apple ID:** Verification code submissions now retry up to three times if Apple returns HTTP 502, 503, or 504.
- **Intel BE200 / Killer BE1750x:** Fixed a startup timeout that kept AirDrop stuck on “Getting ready.”
- **MT7902:** When the card runs short of the memory it needs, nekodrop waits before trying again to avoid back-to-back restarts.
- **Intel Wi-Fi:** The send queue now skips frames that have already arrived or run out of retries, so fresh data can keep moving.
- **macOS discovery:** Mac address queries for the receiver now get a corrected reply with its usable IPv6 address.
- **Bluetooth:** If Windows fails to start Bluetooth advertising, the send window suggests checking Bluetooth or opening the AirDrop share sheet on the other device.

感谢 / Thanks [@sh17632](https://github.com/sh17632) for [#55](https://github.com/zheznanohana/nekodrop/pull/55).

---

## v2.1.3 (Stable / 稳定版) — 2026-11-24

### 中文
- 修复 Apple ID「退出 / 删除身份」后本机状态未清理干净的 bug：结束可能残留的 `appleid` / `appleid-anisette` 进程，一并清理 `WirDrop\device.txt`、`HKCU\Software\WirDrop` 注册表项及 32 位 `appleid-anisette.exe` 在 `VirtualStore` 中留下的 CoreADI 注册缓存（保留已解压的 `WirDrop\icloud` 避免重复下载 160 MB），并在卸载注销（`--unregister`）时同步清理；避免残留或时钟失步的旧设备凭据导致重登持续报 `-22421`
- 汇总并稳定化自 `v2.1.1` 以来的更新（含 `v2.1.2`）：MediaTek MT7922 / MT7921（按需 + 5 GHz 同时连 Wi-Fi）、MT7902 同时连 Wi-Fi、Intel BE200 实验性支持、Apple ID `-27952` 自动重试、`Block Ack` 诊断日志
- 实机验证：Intel AX201（5 GHz 44 信道同卡并发上网，发往 iPhone 846 MB 文件均速 **35.0 MB/s**）与 Apple ID「仅限联系人」登录及证书签发已真机验证可用；BE200、MT7921 及联发科同时连 Wi-Fi 模式仍待真机确认

### English
- Fix Apple ID "Sign out / remove" leaving stale per-PC Anisette state behind: stops any lingering `appleid` / `appleid-anisette` helpers and also cleans up `WirDrop\device.txt`, `HKCU\Software\WirDrop`, and the 32-bit `appleid-anisette.exe` CoreADI cache under `VirtualStore` (while keeping the unpacked `WirDrop\icloud` runtime to avoid re-downloading 160 MB), with the same cleanup on `--unregister` during uninstall; prevents stale or clock-skewed provisioning state from causing repeated `-22421` sign-in failures
- Includes all changes since `v2.1.1` (promoted from `v2.1.2`): MediaTek MT7922 / MT7921 (on demand and 5 GHz Concurrent), Concurrent mode on MT7902, experimental Intel BE200, Apple ID `-27952` retry, and `Block Ack` notification diagnostics
- Verified on hardware: Intel AX201 (Concurrent on 5 GHz channel 44, **35.0 MB/s** average sending an 846 MB file to iPhone) and Apple ID Contacts Only sign-in / certificate issuance confirmed working; BE200, MT7921 and MediaTek Concurrent mode still await hardware confirmation

---

## v2.1.2 (Preview / 预览版) — 2026-11-24

### 中文
- 新增 MediaTek MT7922 / MT7921（AMD RZ616 / RZ608）支持，按需和同时连 Wi-Fi（仅 5 GHz）（[#40](https://github.com/zheznanohana/nekodrop/pull/40)，感谢 @YiHoooong）
- 新增 MediaTek MT7902 同时连 Wi-Fi 模式（[#47](https://github.com/zheznanohana/nekodrop/pull/47)，感谢 @DaiJiequn）
- 新增 Intel BE200（Wi-Fi 7）实验性支持，同时连 Wi-Fi 和按需
- 修复部分 Apple ID 登录报 -27952 的 bug：自动换新版客户端标识重试一次（[#42](https://github.com/zheznanohana/nekodrop/issues/42)、[#45](https://github.com/zheznanohana/nekodrop/issues/45)）
- AX210 / AX201：日志记录 Block Ack 通知的去向，排查发送退回单帧的问题（[#39](https://github.com/zheznanohana/nekodrop/issues/39)、[#43](https://github.com/zheznanohana/nekodrop/issues/43)）
- 以上只在 CI 上编译测试；BE200、MT7921 和两张联发科卡的同时连 Wi-Fi 还没有真机验证

### English
- New: MediaTek MT7922 / MT7921 (AMD RZ616 / RZ608), on demand and Concurrent (5 GHz only) ([#40](https://github.com/zheznanohana/nekodrop/pull/40), thanks @YiHoooong)
- New: Concurrent mode for MediaTek MT7902 ([#47](https://github.com/zheznanohana/nekodrop/pull/47), thanks @DaiJiequn)
- New: experimental Intel BE200 (Wi-Fi 7), Concurrent and on demand
- Fix Apple ID sign-in failing with -27952 for some accounts: retries once with a newer client identity ([#42](https://github.com/zheznanohana/nekodrop/issues/42), [#45](https://github.com/zheznanohana/nekodrop/issues/45))
- AX210 / AX201: the log says where Block Ack notifications go, to find why sending falls back to single frames ([#39](https://github.com/zheznanohana/nekodrop/issues/39), [#43](https://github.com/zheznanohana/nekodrop/issues/43))
- Built and tested on CI only; BE200, MT7921 and Concurrent on both MediaTek cards are not yet verified on hardware

---

## v2.1.1 (Stable / 稳定版) — 2026-11-24

### 中文
- 修复删掉用户目录的 Downloads 文件夹后 AirDrop 引擎反复崩溃的 bug（[#45](https://github.com/zheznanohana/nekodrop/issues/45)）
- 修复 Explorer 占用右键菜单组件时升级安装失败的 bug；修复安装失败提示是乱码的 bug
- 修复右键「用 nekodrop 发送」和通知里「接受」按钮可能没反应的 bug（[#45](https://github.com/zheznanohana/nekodrop/issues/45)）
- 修复从资源管理器往面板拖文件时面板自己收起的 bug（[#45](https://github.com/zheznanohana/nekodrop/issues/45)）
- 新增「总是接受的设备」的「添加」按钮（[#45](https://github.com/zheznanohana/nekodrop/issues/45)）
- 修复网速较慢时 iCloud 组件下载失败的 bug，下载时显示进度条，一个下载源不通时自动换下一个（[#42](https://github.com/zheznanohana/nekodrop/issues/42)）
- 安装最后一步显示滚动进度条，不再像卡住（[#45](https://github.com/zheznanohana/nekodrop/issues/45)）
- 新增升级后自动删除下载的安装包（[#44](https://github.com/zheznanohana/nekodrop/pull/44)，感谢 @GGBond-cer）
- RTL8852CE：日志记录 iPhone 的信道序列，排查停在 6 信道的问题（[#32](https://github.com/zheznanohana/nekodrop/issues/32)）
- 以上修复只在 CI 上编译测试，还没有真机验证

### English
- Fix the AirDrop engine crashing over and over when the profile has no Downloads folder ([#45](https://github.com/zheznanohana/nekodrop/issues/45))
- Fix updates failing when Explorer holds the right-click menu component; fix the garbled text of the install error
- Fix Explorer's "Send with nekodrop" and the notification's Accept button sometimes doing nothing ([#45](https://github.com/zheznanohana/nekodrop/issues/45))
- Fix the panel closing while files are dragged to it from Explorer ([#45](https://github.com/zheznanohana/nekodrop/issues/45))
- New: an Add button for "Always accept from" ([#45](https://github.com/zheznanohana/nekodrop/issues/45))
- Fix the iCloud component download failing on slower connections, with a progress bar and more download sources ([#42](https://github.com/zheznanohana/nekodrop/issues/42))
- The installer's last step shows a moving bar instead of looking stuck ([#45](https://github.com/zheznanohana/nekodrop/issues/45))
- New: delete the downloaded installer after an update ([#44](https://github.com/zheznanohana/nekodrop/pull/44), thanks @GGBond-cer)
- RTL8852CE: the log records the iPhone's channel sequence, to find why it stays on channel 6 ([#32](https://github.com/zheznanohana/nekodrop/issues/32))
- Built and tested on CI only; not yet verified on real hardware

---

## v2.1.0 (Stable / 稳定版) — 2026-11-24

### 中文
- **新增「仅限联系人」（实验性，默认关闭）**：设置里新的「Apple ID」标签页，顶部有总开关；打开后可选「所有人」或「仅限联系人」。身份两种获得方式：在电脑上用 Apple ID 登录（基于 WirDrop 的 appleid，自动续期、读取 iCloud 通讯录），或导入从 Mac 导出的证书（airdrop-keychain-extractor）加 .vcf 通讯录。有身份时，TLS 用 Apple 签发的证书，/Discover 和 /Ask 带上确认记录，蓝牙信标带上你的哈希前缀，开「仅限联系人」的 iPhone 也能看到这台电脑、收到你发的文件。维护者已真机确认可用
- 点主界面左上角的 AirDrop 标志切换接收模式：接收关闭 / 仅限联系人 / 所有人（和 iPhone 一样）；关闭时标志变灰
- README 更新：新功能说明和截图（含 Apple ID 设置页、发送动画逐帧）
- 安装包附带 appleid.exe / appleid-anisette.exe（从 WirDrop 源码编译，MIT）

### English
- **New: Contacts Only (experimental, off by default)**: a new Apple ID tab in Settings with a switch at the top; on, it lets you choose Everyone or Contacts Only. The identity comes from signing in to an Apple ID on this PC (WirDrop's appleid: renewed on its own, reads the iCloud contacts) or from a certificate exported from a Mac (airdrop-keychain-extractor) plus a .vcf of contacts. With one, TLS uses the Apple-issued certificate, /Discover and /Ask carry the validation record, and the Bluetooth beacon carries your hash prefixes, so iPhones set to Contacts Only see this PC and take what you send. Confirmed working by the maintainer
- Click the AirDrop mark at the top left of the main window to switch receiving: Off / Contacts Only / Everyone, as on an iPhone; the mark turns grey when off
- README: the new features and screenshots (the Apple ID page, sending frame by frame)
- The installer ships appleid.exe / appleid-anisette.exe (built from WirDrop's source, MIT)

---

## v2.0.2 (Stable / 稳定版) — 2026-11-24

> 取代 2.0.0（已撤回）和 2.0.1（安装程序的中文提示是乱码，已撤回）。自 v0.1.35 稳定版以来的界面改动见下方 v0.1.36–v2.0.0。 / Replaces 2.0.0 (withdrawn) and 2.0.1 (garbled Chinese text in the installer, withdrawn). Interface changes since the v0.1.35 stable release are in v0.1.36–v2.0.0 below.

### 中文
- 主窗口改为托盘旁的弹出面板：贴屏幕右下角，点外面自动收起，单击托盘图标开 / 关，双击不会一闪就没
- 修复右上角出现两套最小化 / 最大化 / 关闭按钮
- 修复窗口比屏幕高时底部显示不全；设备名和状态不再被裁切
- 雷达放大，设备不再压住「本机」；删除雷达上的箭头
- 接收时「本机」外圈显示进度，保存完成后变绿打勾；接受 / 拒绝气泡保留，接受后收起
- 新增动效（Windows Fluent 原生缓动曲线）：面板滑入滑出、设备出现时淡入放大、设备增减时平滑移位、请求气泡弹出、雷达 / 列表切换过渡；发送时蓝色波纹送出，进度环匀速（线性）走满，完成时蓝环渐变为绿环、对号一笔画出、图标轻弹并送出绿色波纹；接收完成时「本机」同样变绿弹出对号
- 修复雷达上的发送进度环没有跟随真实进度（一直是转圈的等待弧）
- 修复收起面板后进行中的内容全部消失：面板收起后继续查找 90 秒，有发送或请求进行中就一直保持，重新打开时设备、发送进度和结果都还在
- 修复 AX210 上 A-MPDU 收不到 Block Ack 退回单帧后发送卡住、iPad 无响应（[#39](https://github.com/zheznanohana/nekodrop/issues/39)）：退回时主动发 DELBA 结束对方的聚合会话；同一次 radio 运行中第二次出现就不再尝试聚合。未在真机验证，需要 AX210 用户确认
- 新增自定义全局快捷键：设置 → 常规里点一下快捷键再按下新的组合键（Esc 取消，可恢复默认 Win+Shift+D）；被其他程序占用时会提示

### English
- The main window is now a flyout by the tray: bottom-right corner, closes when you click elsewhere, the tray icon toggles it, and a double click no longer closes it at once
- Fixed a second set of minimize / maximize / close buttons in the corner
- Fixed windows taller than the screen being cut off; device names and states are no longer clipped
- A larger radar, devices no longer cover "This PC"; the arrows on the radar are gone
- While receiving, a progress ring around "This PC", then green with a check mark once saved; the accept / decline bubble stays and closes after accepting
- New motion on Windows' Fluent curves: the panel slides in and out, devices fade and grow in and glide when one comes or goes, the request bubble pops open, radar / list cross-fade; sending sends a blue wave off, the ring fills at a steady (linear) pace, and on arrival it turns green, a check is drawn in one stroke, the icon pops and a green wave leaves it; "This PC" does the same when files arrive
- Fixed the send ring on the radar not following the real progress (it kept turning as if waiting)
- Fixed everything under way disappearing when the panel closed: looking goes on for 90 s after it closes, and for as long as a send or a request is under way, so devices, a send's progress and its outcome are still there when it opens again
- Fixed sending stalling on an AX210 after A-MPDU fell back to single frames for lack of Block Acks, with the iPad never answering ([#39](https://github.com/zheznanohana/nekodrop/issues/39)): the fallback now ends the peer's Block Ack session (DELBA), and a second stall in the same radio run stops aggregation. Not verified on hardware yet; needs an AX210 owner to confirm
- New: record your own global shortcut in Settings → General (click it, press the keys; Esc cancels; Default restores Win+Shift+D); you are told when another program holds it

---

## v2.0.0 (Hourly / Pre-release, withdrawn / 已撤回) — 2026-11-24

> 已撤回，由 2.0.2 取代（双标题栏按钮、窗口显示不全）。 / Withdrawn, replaced by 2.0.2 (two sets of title buttons, windows cut off).

### 中文
- 新增有人发文件时，在对方图标旁直接接受 / 拒绝，并显示接收进度
- 新增雷达上的箭头：等待、发送中、已发送、被拒绝一目了然
- 新增雷达呼吸效果
- 新增「本机」图标可选台式机 / 笔记本（默认自动）
- 新增 Windows「共享」菜单：资源管理器和其他应用的分享面板里可直接选 nekodrop
- 优化 Wi-Fi 窗口：正在使用的网络整块高亮

### English
- New: accept or decline right beside the sender's icon, with the receiving progress
- New: arrows on the radar for waiting, sending, sent and declined
- New: a breathing radar
- New: this PC as a desktop or a laptop (automatic by default)
- New: nekodrop in the Windows Share sheet (Explorer and other apps)
- Better Wi-Fi window: the network in use is highlighted

---

## v0.1.39 (Hourly / Pre-release, withdrawn / 已撤回) — 2026-11-24

### 中文
- 全新界面：自绘标题栏、雷达 / 列表切换、四个标签页的设置、新的 Wi-Fi 窗口和托盘菜单（[#36](https://github.com/zheznanohana/nekodrop/issues/36)）
- 新增全局快捷键 Win+Shift+D：选中文件时直接发送，否则打开主窗口
- 新增主题色切换：多彩、跟随系统，或蓝、靛、青、玫红
- 新增标题栏状态面板：允许接收、切换联网方式
- 新增文件可逐个移除、新版本横幅、各种状态下的操作按钮（重试、启动服务、前往设置等）

### English
- New interface: own title bars, radar / list view, settings in four tabs, new Wi-Fi window and tray menu ([#36](https://github.com/zheznanohana/nekodrop/issues/36))
- New global shortcut Win+Shift+D: sends the files selected in Explorer, or opens the main window
- New accent colour choice: colourful, same as Windows, or blue, indigo, teal, rose
- New status panel in the title bar: allow receiving, switch the network mode
- New: remove files one by one, an update bar, and actions for each state (retry, start the service, choose the card…)

---

## v0.1.38 (Hourly / Pre-release) — 2026-11-24

### 中文
- 修复 Realtek RTL8852CE 一直停在 2.4 GHz、传输很慢的 bug（[#32](https://github.com/zheznanohana/nekodrop/issues/32)）
- 修复 Realtek / MediaTek 网卡传输中途搬信道断开的 bug
- 更正文档：AX210 独立网卡早已可用

### English
- Fixed the Realtek RTL8852CE staying on 2.4 GHz and transferring slowly ([#32](https://github.com/zheznanohana/nekodrop/issues/32))
- Fixed Realtek / MediaTek cards changing channel in the middle of a transfer
- Docs: the discrete AX210 has worked for a while

> 只在 CI 上测过，没有真机验证。 / CI-tested only, not on hardware.

---

## v0.1.37 (Hourly / Pre-release) — 2026-11-24

### 中文
- **新增 MediaTek MT7902 支持（[#34](https://github.com/zheznanohana/nekodrop/pull/34)，感谢 DaiJiequn）**：`nekodrop-radio-mt.exe` 是从 Linux mt76/mt7921 移植的用户态驱动，和 Intel、Realtek 一样通过 register proxy 驱动网卡。这张卡没有 station 模式，所以按「按需」运行：平时 Windows 正常用 Wi-Fi，有 AirDrop 时才接管。作者在一张卡上实测 iPhone ↔ 电脑双向可用，接收约 15 MB/s、发送约 5 MB/s。已知问题：2.4 GHz 上需要 ACK 的帧发不出去，所以 2.4 GHz 上不等 ACK（AirDrop 本身会转到 5 GHz）。目前只测过一张 MT7902。
- **修复 iPhone 刚发现电脑、电脑又从列表里消失（[#32](https://github.com/zheznanohana/nekodrop/issues/32)、[#35](https://github.com/zheznanohana/nekodrop/issues/35)）**：网卡启动时，托盘程序先启动 AirDrop 引擎，过一两秒 `awdl0` 才建好。托盘程序每 5 秒检查一次 `awdl0`，把「之前没有、现在有了」当成「换了一个」，于是把刚开始工作的引擎杀掉重启。这正好发生在 iPhone 刚发现电脑的那几秒：引擎退出时发出 mDNS 下线包，iPhone 把电脑删掉，要关掉分享面板重开才能再看到。两份日志里都能看到：`awdl0` 建好约 4 秒后引擎重新打出 `ready`。引擎自己每秒都会检查 `awdl0`，出现后会自己开始接收，所以现在不再重启它。**只编译测试过，没有真机验证。**
- **网卡找不到连续 DMA 内存时，等一会儿再重试（[#30](https://github.com/zheznanohana/nekodrop/issues/30)）**：以前每 2.7 秒重试一次，6 次都失败后就把网卡还给 Windows；而同一台电脑过 16 秒或 90 秒再启动时都成功了。现在依次等 5、10、20、30、30 秒再重试。**只编译测试过，没有真机验证。**
- **蓝牙与 Wi-Fi 均衡共存转正，Intel 网卡始终打开（[#26](https://github.com/zheznanohana/nekodrop/pull/26)、[#4](https://github.com/zheznanohana/nekodrop/issues/4)、[#35](https://github.com/zheznanohana/nekodrop/issues/35)）**：电脑靠网卡自带的蓝牙发出信标叫醒附近的 iPhone。AX200 上打开后，设备从一两分钟找不到变成几秒内出现（感谢 XXD051030）；AX211 上打开后也没有人报告变差。设置里的开关已删除，旧配置里的值会被忽略。
- **恢复「Wi-Fi 和 AirDrop 不在同一信道时按苹果的方式分时」开关的说明文字**：0.1.35 去掉 A-MPDU 开关时误删了它的文案，设置里显示的是键名本身。[#35](https://github.com/zheznanohana/nekodrop/issues/35) 的 AX211 上，nekodrop 连的 Wi-Fi 在 56、AirDrop 在 149 时，不开它一个 AirDrop 帧都收不到，开了就正常；README 常见问题里写明了什么时候该打开。它仍是实验性开关，默认关闭（AX200 上传输速度时快时慢）。
- **修复卸载后残留快捷方式、安装目录和「添加/删除程序」里的条目（[#38](https://github.com/zheznanohana/nekodrop/pull/38)，感谢 GGBond-cer）**：卸载脚本结束安装目录里的进程时，把 Inno Setup 自己的卸载程序也结束了，它就没法完成后面的清理。

### English
- **New: MediaTek MT7902 support ([#34](https://github.com/zheznanohana/nekodrop/pull/34), thanks to DaiJiequn)**: `nekodrop-radio-mt.exe` is a user-mode port of Linux mt76/mt7921 that drives the card through the register proxy, as the Intel and Realtek radios do. The card has no station mode, so it runs on demand: Windows keeps its Wi-Fi, and nekodrop takes the card only for AirDrop. Tested by the author on one card: iPhone ↔ PC both ways, about 15 MB/s receiving and 5 MB/s sending. Known limit: on 2.4 GHz, frames that need an ACK never complete, so it sends without ACK there (AirDrop itself moves to 5 GHz). Only one MT7902 has been tested.
- **Fixed the PC dropping out of the iPhone's list right after the iPhone found it ([#32](https://github.com/zheznanohana/nekodrop/issues/32), [#35](https://github.com/zheznanohana/nekodrop/issues/35))**: when the card starts, the tray app starts the AirDrop engine a second or two before `awdl0` exists. Its 5-second check took "no awdl0, now awdl0" for a new interface and restarted the engine that had just begun working, exactly while the iPhone was finding the PC: the engine's mDNS goodbye made the iPhone drop it until the share sheet was reopened. Both logs show the engine printing `ready` again about 4 s after `awdl0` appeared. The engine checks `awdl0` every second and starts receiving on its own, so it is no longer restarted then. **CI-tested only, not on hardware.**
- **When the card finds no contiguous DMA memory, the restart waits ([#30](https://github.com/zheznanohana/nekodrop/issues/30))**: six restarts 2.7 s apart all failed and the card went back to Windows, while a start 16 s or 90 s later worked on the same PC. It now waits 5, 10, 20, 30 and 30 s. **CI-tested only, not on hardware.**
- **Balanced Bluetooth coexistence graduates and is always on for Intel cards ([#26](https://github.com/zheznanohana/nekodrop/pull/26), [#4](https://github.com/zheznanohana/nekodrop/issues/4), [#35](https://github.com/zheznanohana/nekodrop/issues/35))**: the PC wakes nearby iPhones with a beacon from the card's own Bluetooth. On AX200, devices appeared within seconds instead of minutes (thanks to XXD051030); on AX211 nobody reported it worse. The switch is gone; an old config's value is ignored.
- **The "Apple-style time sharing when Wi-Fi and AirDrop use different channels" switch has its text back**: it was removed by mistake with the A-MPDU switch in 0.1.35, so the checkbox showed its key. On [#35](https://github.com/zheznanohana/nekodrop/issues/35)'s AX211, with nekodrop's Wi-Fi on 56 and AirDrop on 149, the PC heard no AirDrop frame without it and worked with it; the README troubleshooting table says when to turn it on. It stays experimental and off by default (speeds went both up and down on an AX200).
- **Fixed the uninstaller leaving shortcuts, the install folder and the Add/Remove Programs entry behind ([#38](https://github.com/zheznanohana/nekodrop/pull/38), thanks to GGBond-cer)**: the script's sweep of processes running from the install folder also killed Inno Setup's own uninstaller, which then could not finish.

---

## v0.1.36 (Hourly / Pre-release) — 2026-11-23

### 中文
- **修复网卡重启后 AirDrop 数据全部被丢掉（[#30](https://github.com/zheznanohana/nekodrop/issues/30)）**：radio 每次重启（切信道、连 Wi-Fi）时 awdld 也会重启，新的 awdld 创建 `awdl0` 虚拟网卡时，旧的那个可能还没完全删掉，Wintun 返回 error 183（已存在）。awdld 于是在没有 `awdl0` 的情况下继续运行，日志里是 `no host interface, AWDL data will be dropped`：iPhone 能看到电脑，但 AirDrop 一个数据帧都过不去，直到下一次重启。现在遇到 183 会每 0.25 秒重试，最多等 10 秒。**只编译测试过，没有真机验证。**
- **修复 Realtek RTL8852CE 上 iPhone 打开 AirDrop 时不会唤醒网卡（[#32](https://github.com/zheznanohana/nekodrop/issues/32)）**：RTL8852CE 不能和 Wi-Fi 同时工作，选了「同时」模式时实际按「按需」运行，但服务告诉客户端的还是「同时」，客户端的蓝牙唤醒只在「按需」时才触发，所以从来不会唤醒。现在服务会另外报告实际运行的模式。**只编译测试过，没有真机验证。**
- **蓝牙信标被系统中止时写明原因并重试（[#30](https://github.com/zheznanohana/nekodrop/issues/30)、[#32](https://github.com/zheznanohana/nekodrop/issues/32)）**：日志里 `Bluetooth did not start advertising, status Aborted` 时，电脑叫不醒附近的 iPhone，iPhone 只有自己打开分享面板时才会出现在列表里。现在会再试两次，仍然失败时日志会带上 Windows 给的原因（例如 `RadioNotAvailable`、`ResourceInUse`），方便定位。
- README 常见问题：同时模式下没有 Windows 无线网卡，个别要检测无线网卡的软件（例如某游戏的二维码登录）用不了，请切到「按需」（[#33](https://github.com/zheznanohana/nekodrop/issues/33)）。

### English
- **Fixed all AirDrop data being dropped after the radio restarts ([#30](https://github.com/zheznanohana/nekodrop/issues/30))**: awdld restarts with the radio (a channel move, a Wi-Fi join), and the new one could ask Wintun for `awdl0` while the old adapter was still going away: error 183 (already exists). awdld then ran on without `awdl0` (`no host interface, AWDL data will be dropped`): the iPhone saw the PC but no AirDrop data got through until the next restart. It now retries every 0.25 s for up to 10 s. **CI-tested only, not on hardware.**
- **Fixed a nearby iPhone's AirDrop never waking a Realtek RTL8852CE ([#32](https://github.com/zheznanohana/nekodrop/issues/32))**: that card cannot keep Wi-Fi beside AirDrop, so with *together* chosen it runs on demand; but the service kept reporting *together*, and the client only wakes the card on demand. The service now also reports the mode the card actually runs. **CI-tested only, not on hardware.**
- **When Windows aborts the Bluetooth beacon, the reason is logged and the start retried ([#30](https://github.com/zheznanohana/nekodrop/issues/30), [#32](https://github.com/zheznanohana/nekodrop/issues/32))**: with `Bluetooth did not start advertising, status Aborted` the PC cannot wake iPhones nearby, which then show up only while their own share sheet is open. It is now tried twice more, and a failure carries Windows' reason (such as `RadioNotAvailable` or `ResourceInUse`).
- README troubleshooting: *together* mode has no Windows Wi-Fi adapter, so an app that looks for one (such as a game's QR-code login) fails there; use *on demand* for it ([#33](https://github.com/zheznanohana/nekodrop/issues/33)).

---

## v0.1.35 (Stable / 稳定版) — 2026-11-23

> 自 v0.1.33 稳定版以来：A-MPDU 聚合发送转正、始终打开；修复连 iPhone 热点要试好几次（v0.1.34）。A-MPDU 有 AX201 和 AX200 的真机数据；连热点的修复只在 CI 上测过。 / Since the v0.1.33 stable release: A-MPDU sending graduates and is always on; joining an iPhone hotspot no longer takes several tries (v0.1.34). A-MPDU has hardware data from an AX201 and an AX200; the hotspot fix is CI-tested only.

### 中文
- **A-MPDU 聚合发送转正，始终打开（[#4](https://github.com/zheznanohana/nekodrop/issues/4)）**：设置里的「聚合发送（A-MPDU）」开关删除，发给 iPhone 时总是把多帧聚合发出。依据是两张网卡的真机数据、且没有人报告它让情况变差：AX201 上 30.8 MB/s（0.1.30），AX200 上 9–25 MiB/s（感谢 GGBond-cer 的大量测试）。DMA 内存不够或走内核驱动路径时仍按单帧发送，和以前一样。AX210、AX211 和 Realtek 网卡还没有 A-MPDU 的实测数据，遇到发送变慢或失败请附诊断报告反馈。旧配置里的开关值会被忽略。
- **修复连 iPhone 热点要试好几次（[#27](https://github.com/zheznanohana/nekodrop/issues/27)，0.1.34）**：见下方 v0.1.34。
- README 精简，并写明已在真机上确认可用的网卡和速度。

### English
- **A-MPDU sending graduates and is always on ([#4](https://github.com/zheznanohana/nekodrop/issues/4))**: the "Aggregated sending (A-MPDU)" switch is gone; sends to an iPhone are always aggregated. Two cards measured it with nobody reporting it worse: 30.8 MB/s on an AX201 (0.1.30) and 9–25 MiB/s on an AX200 (thanks to GGBond-cer's many tests). Without DMA room, or on the kernel-driver path, sending stays on single frames as before. The AX210, AX211 and Realtek cards have no A-MPDU measurements yet: if sending gets slower or fails, please post a diagnostic report. An old config's switch value is ignored.
- **Fixed joining an iPhone hotspot taking several tries ([#27](https://github.com/zheznanohana/nekodrop/issues/27), 0.1.34)**: see v0.1.34 below.
- A shorter README that says which cards and speeds are confirmed on hardware.

---

## v0.1.34 (Hourly / Pre-release) — 2026-11-22

### 中文
- **修复连 iPhone 热点要试好几次才连上（[#27](https://github.com/zheznanohana/nekodrop/issues/27)）**：iPhone 热点重新打开后可能换一个 BSSID（无线 MAC 地址）。nekodrop 一直拿上一次扫描记下的旧地址去认证，那个地址已经没人应答：认证帧一个确认都没收到，也从没听到它的信标。直到后台下一次扫描碰巧扫到新地址才连上。现在扫描结果超过 20 秒时，连接前会先按网络名重新扫一次；连接失败、而扫描结果已经旧了时，也会自动重扫再连。认证失败时，radio 日志会注明有没有听到过这个接入点的信标。**只编译测试过，没有真机验证。**

### English
- **Fixed joining an iPhone hotspot taking several tries ([#27](https://github.com/zheznanohana/nekodrop/issues/27))**: an iPhone hotspot can come back with a new BSSID. nekodrop kept authenticating to the address from the previous scan, which nobody answered (no frame acknowledged, no beacon ever heard), until a later background scan happened to catch the new one. When the scan is more than 20 s old, nekodrop now scans for the network by name before joining, and does so again after a failed join. The radio's authentication failure line now says when no beacon was heard from the access point. **Built and tested on CI only; not verified on hardware.**

---

## v0.1.33 (Stable / 稳定版) — 2026-11-22

> 自 v0.1.30 稳定版以来的变化见下方 v0.1.31–v0.1.33。真机已确认：AX211 上 iPhone → 电脑接收恢复（[#9](https://github.com/zheznanohana/nekodrop/issues/9)，`FCS removed`）。其余改动和两个新实验开关（默认关闭）尚无真机数据。 / Changes since the v0.1.30 stable release are in v0.1.31–v0.1.33 below. Confirmed on hardware: iPhone → PC receiving works again on AX211 ([#9](https://github.com/zheznanohana/nekodrop/issues/9), `FCS removed`). The other changes and the two new experimental switches (off by default) have no hardware data yet.

### 中文
- **新的实验性开关「蓝牙与 Wi-Fi 均衡共存（Intel）」（默认关闭，[#26](https://github.com/zheznanohana/nekodrop/pull/26)，感谢 [@XXD051030](https://github.com/XXD051030)）**：电脑发送时，靠网卡自带的蓝牙发出 AirDrop 信标，附近的 iPhone 和 Mac 听到后才会出现在列表里。radio 一直让固件「Wi-Fi 优先」，AWDL 监听时这个信标几乎发不出去，所以找设备经常要等一两分钟甚至找不到（[#4](https://github.com/zheznanohana/nekodrop/issues/4)）。打开后固件均衡分配（和 ForbiddenItlwm 的 `itlawdlbtcoex=1` 相同）：在一台 AX200 上、没开分享面板的情况下，Mac 9 次都在 2.3 秒内出现，iPhone 9 次里出现 8 次，中位数约 5 秒。只作用于 Intel 用户态 radio；关闭时启动参数和发给固件的命令与之前完全一样。服务日志会写一行 `bluetooth coexistence: mode N`。

### English
- **New experimental switch "Balanced Bluetooth coexistence (Intel)" (off by default, [#26](https://github.com/zheznanohana/nekodrop/pull/26), thanks to [@XXD051030](https://github.com/XXD051030))**: to send, the PC wakes nearby iPhones and Macs with an AirDrop Bluetooth beacon from the card's own Bluetooth. The radio always set the firmware to "Wi-Fi first", so while AWDL listened that beacon barely got out and finding devices often took a minute or two, or never happened ([#4](https://github.com/zheznanohana/nekodrop/issues/4)). With the switch on the firmware balances the two (as ForbiddenItlwm's `itlawdlbtcoex=1`): on one AX200, with no share sheet open, the Mac appeared within 2.3 s in 9 of 9 tries and the iPhone in 8 of 9, median about 5 s. Intel user-mode radio only; off, the launch arguments and firmware commands are exactly as before. The service log gets a `bluetooth coexistence: mode N` line.

---

## v0.1.32 (Hourly / Pre-release) — 2026-11-22

### 中文
- **新的实验性开关「Wi-Fi 和 AirDrop 不在同一信道时按苹果的方式分时」（默认关闭，[#4](https://github.com/zheznanohana/nekodrop/issues/4)）**：nekodrop 连的 5 GHz Wi-Fi 和 AirDrop 不在同一个信道时（#4 是 Wi-Fi 在 40、AirDrop 在 149），网卡固件会按自己的时钟在两个信道之间来回切，跟 iPhone 的 AWDL 时隙完全对不上。电脑不在 149 的时间和 iPhone 不在 149 的时间叠在一起，有效传输时间只剩大约三分之一，这和 #4 实测的 8.7–11.2 MiB/s 对得上（同一信道时是 30 MB/s）。打开后照 macOS 的做法：把路由器写进 AirDrop 广告的 16 个时隙里（空闲时第 6、7、14、15 个；传输时按路由器流量给 1–6 个），这些时隙里电脑不发 AirDrop 同步帧、A-MPDU 也暂停，让 iPhone 知道电脑什么时候在路由器那边。只在 awdld 的 AW 计数和 iPhone 同步时改写，否则不动。移植自 [ForbiddenItlwm PR #30](https://github.com/retropineaple/ForbiddenItlwm/pull/30)；PR #30 本身也还没测出提速效果，**这次同样没有真机数据**。服务日志每 5 秒会有一行 `coex plan:` 统计。
- **修复卸载后安装目录删不掉、引擎重启后留下孤儿进程（[#22](https://github.com/zheznanohana/nekodrop/issues/22)，感谢 GGBond-cer 找到根因）**：AirDrop 引擎发送时启动的蓝牙信标脚本（`airdrop-beacon.ps1`，`powershell.exe`）把安装目录下的 `airdrop\` 当作工作目录占着，而且引擎重启时不会跟着退出，越积越多。卸载脚本按路径和进程名都找不到它们，`airdrop\` 就删不掉。现在：信标脚本启动后立刻离开安装目录，并在启动它的引擎退出后几秒内自己退出；安装和卸载时也会结束命令行里带安装目录的进程。

### English
- **New experimental switch "Apple-style time sharing when Wi-Fi and AirDrop use different channels" (off by default, [#4](https://github.com/zheznanohana/nekodrop/issues/4))**: with nekodrop's 5 GHz Wi-Fi on another channel than AirDrop (#4: Wi-Fi on 40, AirDrop on 149), the firmware switches between the two on its own clock, unaligned with the iPhone's AWDL entries. The PC's time away from 149 and the iPhone's add up, leaving about a third of the air for the transfer, which matches #4's 8.7–11.2 MiB/s (30 MB/s on one channel). With the switch on, as macOS does, the router goes into AirDrop's 16 advertised entries (6, 7, 14 and 15 when idle; 1 to 6 while transferring, by the router's traffic), and the PC sends no AWDL sync frames and pauses A-MPDU sending in them, so the iPhone knows when the PC is with the router. Frames are rewritten only while awdld's AW counter is in step with the iPhone's. Ported from [ForbiddenItlwm PR #30](https://github.com/retropineaple/ForbiddenItlwm/pull/30), whose speed benefit is itself not yet measured; **no hardware data for this either**. The service log gets a `coex plan:` line every 5 s.
- **Fixed the install folder surviving an uninstall, and orphan processes after engine restarts ([#22](https://github.com/zheznanohana/nekodrop/issues/22), root cause found by GGBond-cer)**: the Bluetooth beacon script the AirDrop engine starts when sending (`airdrop-beacon.ps1`, `powershell.exe`) kept the install folder's `airdrop\` as its working directory and outlived engine restarts, piling up. The uninstaller found them neither by path nor by name, so `airdrop\` could not be removed. The beacon script now leaves the install folder at once and exits within seconds of the engine that started it; install and uninstall also end any process whose command line names the install folder.

---

## v0.1.31 (Hourly / Pre-release) — 2026-11-22

### 中文
- **修复 AX211 / AX411 / Killer 1690 上 iPhone、Mac 看不到这台电脑（[#24](https://github.com/zheznanohana/nekodrop/issues/24)、[#25](https://github.com/zheznanohana/nekodrop/issues/25)）**：radio 让固件在每个收到的帧后面附上 FCS（校验和），而 RxFrame 约定交给 awdld 的帧不带 FCS。AX210 系列这几张卡的固件确实会附上，awdld（OWL）看到 AWDL 动作帧最后一个 TLV 后面多出 4 个字节，就在记下“收到过 MIF”之前把整帧丢掉，于是 iPhone 一直是 `not valid yet`：电脑不会跟随它的同步，也不会被它列为接收方。发送不受影响，所以“能发不能收”。现在 radio 只在帧尾 4 字节确实等于这个帧的 CRC-32 时才把它去掉（不带 FCS 的帧被误判的概率是 2⁻³²），对所有网卡都安全。
- **修复 A-MPDU 第一次发送成功后，第二次发送失败、iPhone 从列表消失（[#4](https://github.com/zheznanohana/nekodrop/issues/4)，AX200 实测）**：发送结束后 Block Ack 会话一直停在 `agreed`。这期间监听只收组播帧，iPhone 结束会话时发来的单播 DELBA 被固件丢掉，下一次发送仍按旧会话发 A-MPDU，iPhone 不再接收，于是连接被拒（`WinError 10061`），随后 `peer_gone`，只有重启 radio 才能恢复。现在批量发送结束、队列清空 1.5 秒后，电脑主动发 DELBA 结束会话、恢复完整接收，下一次发送重新协商（约 0.3 秒）。
- **诊断**：radio 的 `rx:` 统计行新增 `FCS removed`、`MIF bad tail`（awdld 仍会丢掉的 MIF）、`MIF without version`（缺少 awdld 需要的版本 TLV）三项计数，前 3 个尾部异常的 MIF 会记下最后 16 个字节。
- **还没有在 AX211 真机上验证**，请 #24、#25 的用户帮忙测试。

### English
- **Fixed iPhone/Mac never listing the PC on AX211 / AX411 / Killer 1690 ([#24](https://github.com/zheznanohana/nekodrop/issues/24), [#25](https://github.com/zheznanohana/nekodrop/issues/25))**: the radio asks the firmware to append the FCS to received frames, while RxFrame promises awdld frames without it. These AX210-family cards do append it, and awdld (OWL) drops an AWDL action frame with 4 bytes after its last TLV before it records the MIF, so the iPhone stayed `not valid yet`: the PC never followed its sync and was never listed as a receiver. Sending was unaffected. The radio now removes the last 4 bytes only when they are the frame's valid CRC-32 (a frame without an FCS matches by chance with odds of 2^-32), which is safe on every card.
- **Fixed the second A-MPDU send failing and the iPhone vanishing after a successful first one ([#4](https://github.com/zheznanohana/nekodrop/issues/4), measured on an AX200)**: the Block Ack session stayed `agreed` after the send. Meanwhile the listener takes group frames only, so the iPhone's unicast DELBA was dropped by the firmware, and the next send still went out as A-MPDUs the iPhone no longer accepted: connection refused (`WinError 10061`), then `peer_gone` until the radio restarted. The PC now ends the session itself with a DELBA 1.5 s after a bulk send ends and its queue drains, restoring full receive; the next send negotiates again (~0.3 s).
- **Diagnostics**: the radio's `rx:` line adds `FCS removed`, `MIF bad tail` (MIFs awdld would still drop) and `MIF without version` (no version TLV, which awdld needs); the first 3 MIFs with a bad tail log their last 16 bytes.
- **Not yet verified on an AX211**; the reporters of #24 and #25 are asked to test it.

---

## v0.1.30 (Stable / 稳定版) — 2026-11-22

### 中文
- **🚀 传输速度十倍级跃升（AX201 并发模式实测验证）**：
  - **PC → iPhone 实测达到 `30.8 MB/s`**（104.8 MB 文件仅用 **3.4 秒**传完，对比此前单帧发送的 1–3 MB/s 提升 **10× 以上**）。开启实验性 A-MPDU 后 **0.304 秒**完成 Block Ack 握手，单次聚合高达 **63 帧**、确认率 **99.69%**（81,451 / 81,707），稳定跑满 **VHT 80 MHz 双流（2SS）MCS 9 + LDPC + SGI（866.7 Mbps）**。
  - **iPhone → PC 实测平均 `13.5 MB/s`（后半段峰值 ~30 MB/s）**，104.8 MB 安装包 **8.1 秒**收完落盘。
- **重点修复实验性 A-MPDU 协商与聚合路径（[#4](https://github.com/zheznanohana/nekodrop/issues/4)、[#9](https://github.com/zheznanohana/nekodrop/issues/9)）**：
  - 修复 0.1.28 导致 TX AddBA 一直停在 `asking`（`asks 80, agreed 0`）的回归：此前在 `asking` 阶段就切到组播过滤，把 iPhone 返回的单播 ADDBA Response 丢掉了。现在 `asking` 阶段保持混杂与管理帧接收，仅在 `agg_enable(true)` 拿到对端同意后原子切换到 ForbiddenItlwm 的 BA 监听状态（AWDL BSSID + 基础 ACK 速率 + 组播过滤），退出时立即恢复。
  - 修复 A-MPDU 响应路径（`handle_tx_resp`）在 `frame_count > 1` 时提前回收队列索引的隐患（改为仅由 `IWX_BA_NOTIF` 回收），并清零 26 字节 QoS 帧头后的 2 字节对齐填充。
  - 更激进的 A-MPDU 触发与协商：250 ms 内收到 24 帧大包即触发（此前为 1 s / 200 帧），每 100 ms 发一次 ADDBA（最多 20 次 / 5 s 超时即干净回退单帧，60 s 后允许再试），`asking` 期间不再开启发送门控（避免 `gate holds` 堆积与阻塞管理帧），回退时同步 `TXPATH_FLUSH` 清空聚合队列避免与单帧队列乱序竞争，同时开启 20/40/80 MHz SGI 与尊重对端协商窗口大小。
- **整体发送提速（A-MPDU 关/开均生效）**：Intel 无线发送窗口从 48 提到 64（`--tx-window 64`）；单帧速率阶梯改为 32 帧窗口（爬升快 2 倍）、上限新增 VHT 80 MHz 2SS MCS 8，并启用 VHT LDPC + SGI；主循环每轮读取管道帧数上限从 64 提到 128；`--fast-unlock` 在信道允许发送后立刻停掉剩余扫描。
- **诊断报告保留每次发送的 A-MPDU 快照（[#4](https://github.com/zheznanohana/nekodrop/issues/4)）**：在每次批量发送结束、回退或收到 DELBA 时立即写入一条 `aggregate:` 快照，诊断报告的 Bring-up 表优先展示活跃期（`asking`/`agreed`）记录而不再被末尾 `idle` 覆盖。

### English
- **🚀 10x+ Transfer Speed Leap (verified on AX201 Concurrent mode)**:
  - **PC → iPhone measured at `30.8 MB/s`** (104.8 MB transferred in **3.4 s**, up **10x+** from 1–3 MB/s single-frame TX). With experimental A-MPDU enabled, Block Ack negotiation completes in **0.304 s**, reaching **63-frame** aggregates with **99.69%** ACK rate (81,451 / 81,707) at full **VHT 80 MHz 2SS MCS 9 + LDPC + SGI (866.7 Mbps)**.
  - **iPhone → PC measured at `13.5 MB/s` average (~30 MB/s peak)**, receiving the 104.8 MB installer in **8.1 s**.
- **Major fix and tuning for experimental A-MPDU TX ([#4](https://github.com/zheznanohana/nekodrop/issues/4), [#9](https://github.com/zheznanohana/nekodrop/issues/9))**:
  - Fixed the 0.1.28 regression where TX AddBA stayed stuck in `asking` (`asks 80, agreed 0`): switching to group-only filtering during `asking` caused the firmware to drop unicast ADDBA Response management frames. Promiscuous/management receive now stays open throughout `asking`, switching atomically to ForbiddenItlwm's BA listener state (AWDL BSSID + basic ACK rates + group-only filter) inside `agg_enable(true)` only after the peer agrees, and restoring immediately on teardown.
  - Fixed `handle_tx_resp` for the aggregation queue so multi-frame A-MPDU responses (`frame_count > 1`) are reclaimed solely by `IWX_BA_NOTIF` (matching Linux iwlwifi / ForbiddenItlwm), and zeroed the 2-byte alignment padding after 26-byte QoS headers.
  - More aggressive A-MPDU trigger and bounded fallback: triggers at 24 payload frames in 250 ms (down from 200 in 1 s), asks every 100 ms up to 20 asks / 5 s before cleanly falling back with a 60 s cooldown, stops applying the send gate during `asking` (and never gates management frames), calls `TXPATH_FLUSH` on fallback to avoid reordering against the single-frame queue, enables 20/40/80 MHz SGI in TLC, and honors the peer's negotiated BA window.
- **Faster sending overall (with or without A-MPDU)**: Intel `--tx-window` raised from 48 to 64; single-frame rate ladder steps up over 32-frame windows (2x faster ramp), adds VHT 80 MHz 2SS MCS 8, and enables VHT LDPC + SGI; radio main loop drains up to 128 pipe frames per tick; `--fast-unlock` cancels remaining scans as soon as transmitting is allowed.
- **Per-send A-MPDU snapshots in diagnostics ([#4](https://github.com/zheznanohana/nekodrop/issues/4))**: logs an immediate `aggregate:` snapshot at the end of every bulk send, fallback, or DELBA, and `report.ps1` prefers the last active (`asking`/`agreed`) snapshot over a trailing `idle` line.

---

## v0.1.29 (Hourly / Pre-release) — 2026-11-22

### 中文
- **内置支持 Realtek RTL8852CE（`10EC:C852`）**：和 Intel 网卡一样按 PCI ID 自动识别、自动接管，不需要开关。用的是 winawdl 的 radio（基于 raph559/devourer 的 Windows PCIe 后端），打包为 `radio\nekodrop-radio-rtl.exe`。这张卡的驱动不支持同时连 Wi-Fi，所以按需模式运行。**还没有真机数据**。
- **自动识别失败时可以手动选择网卡**：*设置 → 网卡* 会列出本机的 Intel/Realtek 网卡和可选型号（Intel AX201/9560、AX200、AX210、AX211/AX411、Realtek RTL8852CE）。手动选择只对驱动包里列出的硬件 ID 有效。
- **网卡后端模块化**：服务端按 `IRadioBackend` 启动各个网卡的 radio；适配新网卡的接口和步骤写在 [docs/ADDING-A-CARD.md](docs/ADDING-A-CARD.md)，里面也列了下一批候选网卡和各自可以移植的驱动来源。

### English
- **Realtek RTL8852CE (`10EC:C852`) built in**: recognized and taken by its PCI ID like the Intel cards, no switch. It runs winawdl's radio on raph559/devourer's Windows PCIe backend, shipped as `radio\nekodrop-radio-rtl.exe`. Its driver has no station, so it runs on demand. **No hardware data yet**.
- **Manual card choice when detection fails**: *Settings > Wi-Fi card* lists the PC's Intel/Realtek network controllers and the models (Intel AX201/9560, AX200, AX210, AX211/AX411, Realtek RTL8852CE). Only for hardware IDs the driver package lists.
- **Pluggable radio backends**: the service starts each card's radio through `IRadioBackend`; the interfaces and checklist for the next card family are in [docs/ADDING-A-CARD.md](docs/ADDING-A-CARD.md), with the candidates and the drivers they could be ported from.

---

## v0.1.28 (Hourly / Pre-release) — 2026-11-22

### 中文
- **修复：连接 Wi-Fi 认证失败后网卡固件崩溃（[#21](https://github.com/zheznanohana/nekodrop/issues/21)）**：移除 station 前没有先取消会话保护、清空它的发送队列，结果移除命令超时，固件随之崩溃（LMAC 0x125F），#21 里连续发生了 3 次。现在按 OpenBSD/itlwm 的顺序断开：取消会话保护 → drain + TXPATH_FLUSH → 移除 station → binding → MAC → PHY。
- **实验性 A-MPDU：会话期间改用 ForbiddenItlwm 的监听配置（[#4](https://github.com/zheznanohana/nekodrop/issues/4)、[#9](https://github.com/zheznanohana/nekodrop/issues/9)）**：发送命令、QoS 帧、station、队列和速率控制都已经和 ForbiddenItlwm 逐字节一致，只剩会话期间的监听 MAC 不同。现在在 Block Ack 会话期间（混杂模式关闭时）改用 AWDL BSSID、基础 ACK 速率和只收组播的过滤器，和 ForbiddenItlwm 在 Mac → iPhone 跑到 23 MB/s 时的配置一样。发现阶段不变。A-MPDU 仍默认关闭，**还没有真机数据**。

### English
- **Fix: firmware crash after a failed Wi-Fi authentication ([#21](https://github.com/zheznanohana/nekodrop/issues/21))**: the station was removed without cancelling its session protection or flushing its queue; REMOVE_STA timed out and the firmware asserted (LMAC 0x125F), three times in a row in #21. Teardown now follows OpenBSD/itlwm: cancel session protection, drain + TXPATH_FLUSH, then station, binding, MAC, PHY.
- **Experimental A-MPDU: ForbiddenItlwm's listener state during the session ([#4](https://github.com/zheznanohana/nekodrop/issues/4), [#9](https://github.com/zheznanohana/nekodrop/issues/9))**: the TX command, QoS frame, peer station, queue and rate control already matched ForbiddenItlwm byte for byte; only the listener's MAC context differed. While the Block Ack session runs (promiscuous receive off) it now carries AWDL's BSSID, the basic ACK rates and a group-only filter, as ForbiddenItlwm does where Mac -> iPhone reaches 23 MB/s. Discovery is unchanged. A-MPDU stays off by default; **no hardware data yet**.

---

## v0.1.27 (Hourly / Pre-release) — 2026-11-22

### 中文
- **修复：传输途中被切信道打断（[#9](https://github.com/zheznanohana/nekodrop/issues/9)）**：iPhone 公告别的信道后，服务会等到 10 秒没有数据再切过去，但以前最多只等 120 秒，等满就不管有没有数据直接切。#9 里一个 537 MB 的发送在信道 44 上跑得好好的（1.8 MB/s），120 秒后被切到 149，在 37.7% 处以 TLS EOF 断开。现在只要还有数据就一直等；iPhone 又报回当前信道时取消切换；同时只保留一个切换任务。
- **修复：更新时 `libcrypto-3.dll` 复制失败（[#22](https://github.com/zheznanohana/nekodrop/issues/22)）**：安装脚本结束 `nekodrop.exe` 时，它启动的 AirDrop 引擎（`python.exe`）还占着文件。现在会等服务真正停下，结束所有从安装目录运行的进程，复制失败会重试，最后失败时会说明是哪个进程占着。
- **卸载不再静默留下残留（[#22](https://github.com/zheznanohana/nekodrop/issues/22)）**：每一步的失败都会记进 `%ProgramData%\nekodrop-uninstall.log`；会删除 `nekodrop` TAP 网卡（保留 TAP 驱动）和 `%LocalAppData%\nekodrop`；服务程序缺失时改用 `restore.ps1` 归还网卡。
- 构建时会用 PowerShell 5.1 解析所有安装器脚本，语法错误会让构建失败。

### English
- **Fix: sends cut by a channel move ([#9](https://github.com/zheznanohana/nekodrop/issues/9))**: after the iPhone named another channel, the service waited for 10 s without data but gave up after 120 s and moved anyway. In #9 a 537 MB send running at 1.8 MB/s on channel 44 was moved to 149 after 120 s and died with TLS EOF at 37.7%. Now it waits as long as data flows, cancels the move when the iPhone names our channel again, and runs one mover at a time.
- **Fix: updates failing to copy `libcrypto-3.dll` ([#22](https://github.com/zheznanohana/nekodrop/issues/22))**: the setup killed `nekodrop.exe` but not the AirDrop engine (`python.exe`) it starts, which kept the file open. Now it waits for the service to stop, stops everything running from the install folder, retries the copy and names what still holds it.
- **Uninstall no longer fails silently ([#22](https://github.com/zheznanohana/nekodrop/issues/22))**: each failed step goes to `%ProgramData%\nekodrop-uninstall.log`; it removes the `nekodrop` TAP adapter (not the TAP driver) and `%LocalAppData%\nekodrop`, and gives the card back with `restore.ps1` when the service exe is missing.
- The build parses every installer script under PowerShell 5.1 and fails on a syntax error.

---

## v0.1.26 (Hourly / Pre-release) — 2026-11-22

本版来自「nekodrop 自主进化」第 6 轮：Gemini 提案 → Claude 实现 → Codex QA 通过，风险等级 EXPERIMENTAL。 / From self-evolution round 6: proposal by Gemini, implementation by Claude, Codex QA passed, risk EXPERIMENTAL.

### 中文
- **新的实验性开关「更快解锁被动 5 GHz 信道」（默认关闭，[#11](https://github.com/zheznanohana/nekodrop/issues/11)）**：网卡不接受国家码时（#11 的 AX210 + TW），5 GHz AirDrop 信道一开始是被动的，在听到 iPhone 或附近路由器之前电脑一帧都不发，#11 里每次重启要等约 60 秒。打开后会在 1.5、12、30 秒各扫一次 11 个常用信道（原来是 10 秒扫一次全部信道），让网卡按自己的规则从附近路由器学到国家码。被拒绝的国家码会在 iPhone 报出同一国家时再问一次。不会在被动信道上强行发射。关闭时扫描时机和以前完全一样。**还没有真机数据**，有用户证明没问题后会改成始终打开。
- **发送统计改正**：`tx: N submitted` 只统计 AirDrop 的帧，发给路由器的帧移到 `wifi:` 那一行。以前在「同时联网」模式下 submitted 比 done 多出一大截，看上去像丢包，其实不是。
- **发现耗时诊断**：radio 日志新增「第一次收到 AWDL 帧 / MIF / 发给本机的帧用了多少秒」，诊断报告里有对应的时间表（[#4](https://github.com/zheznanohana/nekodrop/issues/4)、[#11](https://github.com/zheznanohana/nekodrop/issues/11)）。
- 诊断报告不再把「更快发送」显示成关闭（0.1.25 起它始终打开）。

### English
- **New experimental switch "Faster unlock of a passive 5 GHz channel" (off by default, [#11](https://github.com/zheznanohana/nekodrop/issues/11))**: where the card refuses the country (#11: AX210, TW), the 5 GHz AirDrop channel starts passive and the PC sends nothing until it hears an iPhone or a router; #11 waited ~60 s after each restart. With the switch on, the radio scans the eleven common channels at 1.5, 12 and 30 s (instead of all channels once at 10 s) so the card learns the country from nearby routers by its own rules, and asks again for a refused country when an iPhone names it. It never transmits on a passive channel. Off, the scan timing is exactly as before. **No hardware data yet**; it becomes always-on once users confirm it causes no problems.
- **TX counters fixed**: `tx: N submitted` counts AirDrop frames only; frames to the access point moved to the `wifi:` line. Under Concurrent the gap between submitted and done looked like loss and was not.
- **Discovery timing**: the radio logs how many seconds until the first AWDL frame, MIF and frame addressed to us, with a timing table in the diagnostic report ([#4](https://github.com/zheznanohana/nekodrop/issues/4), [#11](https://github.com/zheznanohana/nekodrop/issues/11)).
- The diagnostic report no longer shows faster sending as off (it is always on since 0.1.25).

---

## v0.1.25 (Hourly / Pre-release) — 2026-11-22

### 中文
- **「更快发送到 iPhone」改为始终打开，设置里的开关已删除**：同时在途的 AWDL 帧从 8 个提高到 48 个。这个开关从 0.1.9 起就有，至今没有任何网卡报告它让情况变差：AX211 上 537 MB 以 3.4 MB/s 完整传完、没有放弃的帧（[#9](https://github.com/zheznanohana/nekodrop/issues/9)），AX210 略快（[#14](https://github.com/zheznanohana/nekodrop/issues/14)），AX200 速度不变（[#4](https://github.com/zheznanohana/nekodrop/issues/4)）。之前没开过的用户升级后就会用上它。
- 「聚合发送（A-MPDU）」仍有问题（固件只发单帧），保留开关，默认关闭。

### English
- **"Faster sending to iPhone" is always on and its switch is gone**: up to 48 AWDL frames in flight instead of 8. It was a switch since 0.1.9 and no card reported it making things worse: AX211 sent 537 MB at 3.4 MB/s with no frames given up ([#9](https://github.com/zheznanohana/nekodrop/issues/9)), AX210 a little faster ([#14](https://github.com/zheznanohana/nekodrop/issues/14)), AX200 the same speed ([#4](https://github.com/zheznanohana/nekodrop/issues/4)). Users who never turned it on get it after updating.
- Aggregated sending (A-MPDU) still has problems (the firmware sends single frames only), so it keeps its switch, off by default.

---

## v0.1.24 (Hourly / Pre-release) — 2026-11-22

### 中文
- **修复：开启实验性 A-MPDU 后找不到 iPhone（0.1.22 起的回归，[#4](https://github.com/zheznanohana/nekodrop/issues/4)）**：0.1.22 在 A-MPDU 模式下把监听的 BSSID 改成了 AWDL BSSID 并加了 ACK 速率，0.1.23 又在会话期间把接收过滤收窄到只收组播。AX200 实测 0.1.23 开 A-MPDU 后 3 分半钟都没发现设备（PSF 计数停住、`0 addressed to us`），而 0.1.20 同样开着 A-MPDU 还能发现。现在 MAC 上下文恢复到 0.1.20 的样子。默认路径（A-MPDU 关闭）从没用过这两处改动，不受影响。
- **修复：「按需」模式下在 nekodrop 里连接 Wi-Fi 会白白重启无线（[#11](https://github.com/zheznanohana/nekodrop/issues/11)）**：只有「同时联网和 AirDrop」模式会在 AirDrop 旁边连 Wi-Fi。以前在其他模式下点连接，服务会重启 radio 但什么也连不上，每点一次 AirDrop 发现就从头开始。现在会直接提示需要切换模式。
- **设置窗口标题显示版本号**（[#11](https://github.com/zheznanohana/nekodrop/issues/11)）。
- 另外包含 0.1.23 之后合入的：AirDrop 引擎发送优化（64 KiB DVZip 块、自适应不压缩直传、2 MiB 套接字缓冲、`TCP_NODELAY`），安装器按厂商识别网卡、`restore.ps1` 不再假设 Intel。

### English
- **Fix: no devices found with experimental A-MPDU on (regression since 0.1.22, [#4](https://github.com/zheznanohana/nekodrop/issues/4))**: 0.1.22 gave the A-MPDU listener AWDL's BSSID and ACK rates, and 0.1.23 narrowed its receive filter to group frames during a session. On an AX200, 0.1.23 found nothing for 3.5 minutes with A-MPDU on (PSF count frozen, `0 addressed to us`) while 0.1.20 still found the iPhone. The MAC context is back to 0.1.20's. The default path (A-MPDU off) never used either change.
- **Fix: joining Wi-Fi in nekodrop outside Concurrent mode restarted the radio for nothing ([#11](https://github.com/zheznanohana/nekodrop/issues/11))**: only "Wi-Fi and AirDrop together" runs Wi-Fi beside AirDrop. In the other modes, choosing a network restarted the radio and joined nothing, resetting discovery each time. The Wi-Fi window now says which mode is needed.
- **The settings window title shows the version** ([#11](https://github.com/zheznanohana/nekodrop/issues/11)).
- Also includes what landed after 0.1.23: AirDrop engine send tuning (64 KiB DVZip chunks with an adaptive stored bypass, 2 MiB socket buffers, `TCP_NODELAY`), vendor-aware card classification in the installer and a vendor-agnostic `restore.ps1`.

---

## v0.1.23 (Hourly / Pre-release) — 2026-11-22

### 中文
- **底层传输提速（Intel 实验性 A-MPDU TX + 全网卡通用 Named Pipe 批处理）**：
  - 修复 `IwxDevice::transmit_agg()` 每帧同步敲门铃的问题：改为批量入队（`kick = false`）+ 整批单次 `kick_agg()`，消除每帧 20–40 µs 的同步 UMDF IOCTL 开销（避免饿死固件 SCD 聚合调度器）。
  - `agg_setup()` 补充 TLC `LDPC` 与双天线 `STBC` 标志（VHT 80 MHz MCS 9 必需），对齐上游 `ForbiddenItlwm`。
  - 开启 `--aggregate` 并关闭混杂模式时将监听过滤掩码严格收缩为 `IWX_MAC_FILTER_ACCEPT_GRP`，避免干扰硬件 Block Ack 记账（默认非聚合路径 100% 不变）。
  - 聚合队列在途上限提升至 `min(128, ring - 16)`（22000 族 128 帧 / AX210 族 112 帧），并在收到对端 DELBA 时先发 `IWX_TXPATH_FLUSH` 冲刷 `sta_id=3` 防止 SSN 错位。
  - `PipeServer` 新增 RX 帧批量合并写入（`queue_send` / `flush_send`，单批达 32 KiB 或每轮 `dev.poll()` 结束统一一次 `WriteFile`），并将管道缓冲扩至 256 KiB，大幅降低高吞吐下的系统调用开销（适用于所有网卡与模式）。
- **多厂商驱动层基础（`driver/regproxy`）**：
  - `regproxy.c` 升级为自动选择**最大的** Memory BAR（≥ 8 KiB），使单一驱动原生兼容 Intel（BAR0 8 KiB）、Realtek RTL8852CE/BE（BAR2 1 MiB）与 MediaTek MT7921/MT7922（BAR0 1 MiB），Intel 行为完全不变。
- **文档与兼容矩阵**：
  - 新增本更新日志 `CHANGELOG.md`，以及独立的中英双语跨品牌网卡兼容性文档 [`docs/COMPATIBILITY.zh-CN.md`](docs/COMPATIBILITY.zh-CN.md) / [`docs/COMPATIBILITY.md`](docs/COMPATIBILITY.md)。

### English
- **Radio throughput improvements (Intel experimental A-MPDU TX + universal Named Pipe RX batching)**:
  - Batched A-MPDU doorbells (`transmit_agg(..., kick=false)` + one `kick_agg()` per batch), removing synchronous per-frame UMDF IOCTL overhead that could starve the firmware's SCD aggregator.
  - Enabled TLC `LDPC` (required for VHT 80 MHz MCS 9) and two-chain `STBC` flags in `agg_setup()`, matching upstream `ForbiddenItlwm`.
  - Narrowed non-promiscuous listener `filter_flags` to `IWX_MAC_FILTER_ACCEPT_GRP` when `--aggregate` is active (default non-aggregate path is 100% untouched).
  - Raised A-MPDU in-flight cap to `min(128, ring - 16)` and added `IWX_TXPATH_FLUSH` (`agg_flush()`) on DELBA before renegotiating to prevent SSN desync.
  - Added batched RX pipe writes (`PipeServer::queue_send` / `flush_send`, 32 KiB auto-flush + post-`dev.poll()` flush) and raised the Named Pipe buffer to 256 KiB for all cards and modes.
- **Multi-vendor register proxy (`driver/regproxy`)**:
  - Updated `regproxy.c` to select the largest memory BAR (≥ 8 KiB), supporting Intel (8 KiB BAR0), Realtek RTL8852CE/BE (1 MiB BAR2), and MediaTek MT7921/MT7922 (1 MiB BAR0) with zero change on Intel hardware.
- **Documentation**:
  - Added `CHANGELOG.md` and standalone multi-vendor compatibility matrices [`docs/COMPATIBILITY.md`](docs/COMPATIBILITY.md) / [`docs/COMPATIBILITY.zh-CN.md`](docs/COMPATIBILITY.zh-CN.md).

---

## v0.1.22 (Stable / 首个稳定版) — 2026-11-22

> SHA-256: `5d7545d61b8c546828bba2ad4fe13bd101cacfeaa7cf9b3853cf004eac9e77cf`

### 中文
- **客户端 UI（#11）**：修复 Windows 深色模式下主窗口与发送窗口附近设备名黑字看不清；修复对端 `model` 为空时 iPad / Mac 仍显示手机图标。
- **实验性 A-MPDU 发送（#4）**：开启 `--aggregate` 时为监听 MAC 设置 AWDL BSSID 与基础 ACK 速率；收紧 TLC 高 MCS 掩码；新增聚合单帧状态诊断日志及无 Block Ack 自动回退普通单帧队列保护（`iwx_selftest` 覆盖）。
- **模块化多网卡架构**：新增 `iwxradio/src/radio_backend.h` 后端能力契约与编译期校验，移除 `KernelDevice` 的 Intel 空桩，新增 `radio_backend_test.h` 离线测试。

### English
- **Client UI (#11)**: Fixed black device names in Windows dark mode in Main/Send windows; fixed iPad/Mac icon fallback when `model` is null.
- **Experimental A-MPDU sending (#4)**: Set AWDL BSSID and basic ACK rates on the `--aggregate` listener MAC; restricted TLC to high MCS; added per-single status/rate logging and automatic no-Block-Ack fallback (`iwx_selftest`).
- **Modular radio HAL**: Introduced `iwxradio/src/radio_backend.h` capability contract + compile-time checks, removed Intel stubs from `KernelDevice`, added `radio_backend_test.h`.

---

## v0.1.21 — 2026-11-22

> SHA-256: `58c72b9a0fe73dbe481edfbfbdf4a6a6b7ddbe1e49436cbec6e83801bdb1cd41`

- 新增 `app/service/CardCatalog.cs` 统一网卡档案与能力抽象，解耦 `Card.cs` / `Supervisor.cs` 的 Intel 硬编码，并将 `NekoDropService.exe --selftest` 接入每次 CI 构建。 / Introduced `CardCatalog.cs` multi-vendor adapter profiles & capability abstractions, decoupling `Card.cs` and `Supervisor.cs`, wired `NekoDropService.exe --selftest` into CI.

---

## v0.1.20 — 2026-11-22

> SHA-256: `16a19a5dd1790e7ef35601bb77fb4b6ff21caece31bc44c00e2ccbb5163c2e25`

- 修复 `#4` 代理环境下检查更新触发 GitHub API HTTP 403 限流（新增本地 `ETag` / `304` 缓存、15s 超时、`releases.atom` 回退及设置页「打开下载页」按钮）。 / Fixed #4 update check HTTP 403 rate-limit behind proxies (local `ETag` cache, 15s timeout, `releases.atom` fallback, Open Releases button).
- `installer/report.ps1` 新增全品牌无线网卡识别分类与 `-SelfTest`，新增 `docs/HARDWARE.md` 多网卡架构文档。 / Added multi-vendor Wi-Fi classification & `-SelfTest` to `installer/report.ps1`, plus `docs/HARDWARE.md`.

---

## v0.1.19 — 2026-11-22

> SHA-256: `6bba6037bb649b57c11aa3edeec5614a04864fbf798d3b28e647f3325ab12f4f`（已在 #11 AX210 真机验证）

- 修复 `#11`：`nekodrop` TAP 网卡跃点由 `75` 提升至 `500`，不再抢占笔记本有线以太网默认路由；修复被动信道 30 秒误判重启循环。 / Fixed #11: raised TAP metric `75 → 500` so Ethernet keeps routing priority; fixed 30s passive-channel bounce loop (hardware-verified on AX210).

---

## v0.1.18 — 2026-11-21

> SHA-256: `3c02105f7b4f7d3607e19cc46b9e217e0d08a4643f35852f8c7a3e7f3a1f58d1`（冷启动已在 #4 AX200 真机验证）

- 修复 `#4` 冷启动卡住 6 分钟问题（冷启动 `radio ready` 实测降至 2.1 秒）；修复 `#20` Win10 残留幽灵 `Not Present` TAP 适配器；确认 `#18` Win10 22H2 双向可用。 / Fixed #4 6-minute cold-boot stall (verified 2.1s on AX200); fixed #20 Win10 phantom TAP adapter; confirmed #18 Win10 22H2 working.

---

## v0.1.0 – v0.1.17 (2026-11-17 – 2026-11-21)

- 初始发布与早期实机验证里程碑：Intel AX201 / AX200 / AX210 / AX211 双向 AirDrop + Wi-Fi 共存、Windows 10 UMDF 2.31 兼容（#3/#12/#18）、AX210 族 PNVM DMA 预留与 `nic_config` 修复（#2/#7/#8）、128 项 TX 环与自动扩展 AWE 池（#11）、一键诊断报告 `report.ps1`（v0.1.7）、实验性高速发送 `--tx-window 48`（#9 实测提速 +41%）与实验性 A-MPDU 发送初版（v0.1.15）。
