# 两种模式：同时 vs 按需

简体中文 · [English](Modes-Concurrent-vs-On-Demand-en)

这是最容易让人困惑的地方，也是“为什么我的 Wi-Fi 图标没了”“为什么传文件时断网”的答案。

## 先理解一个事实

**一张无线网卡，同一时间只能由一个驱动控制。** 要么是 Windows 原厂驱动（Intel / MediaTek / Realtek 的驱动），要么是 nekodrop。nekodrop 要跑 AirDrop，就必须把网卡从原厂驱动手里“借”过来。

区别只在于：**借多久、借的时候还能不能上网**。

## 三个选项

在托盘菜单 → **联网方式**，或在主窗口左侧栏 → **设置 → 网络与接收 → 网络与 AirDrop 模式** 里切换：

| 选项（界面上的名字） | 通常叫法 | 平时谁管网卡 | 上网 | AirDrop |
|---|---|---|---|---|
| **同时上网和 AirDrop（推荐）** | 同时模式 / Concurrent | nekodrop，一直接管 | 走 nekodrop 自己连的 Wi-Fi，经过名叫 **nekodrop** 的虚拟网卡 | 一直可用 |
| **传文件时临时接管网卡** | 按需模式 / On demand | Windows 原厂驱动 | 平时正常；**接管期间断网** | 用的时候才开 |
| **暂停 AirDrop** | 关闭 | Windows 原厂驱动 | 正常 | 关闭，不被附近设备发现 |

## 同时模式（推荐）

nekodrop 自己驱动网卡，在同一张卡上开两个“虚拟接口”：一个跑 AirDrop（AWDL），一个像普通电脑一样连你的路由器。Windows 通过一块名叫 **nekodrop** 的虚拟“有线网卡”上网。

**优点**：AirDrop 随时可用，iPhone 随时能看到你，上网不断。

**你会看到的现象（都是正常的）**：

- **任务栏的 Wi-Fi 图标消失**，Windows 设置里的 WLAN 也不见了，网络图标变成“有线”。换 Wi-Fi、打开网页登录页或管理已保存网络，点主窗口**左侧栏底部的 Wi-Fi 图标**即可在当前窗口内打开，也可以用托盘 → **Wi-Fi…**（[#157](https://github.com/zheznanohana/nekodrop/issues/157)）。
- **开机后要等 nekodrop 启动完才能上网**。因为从开机起网卡就归 nekodrop，Windows 自己没有网卡可用（[#159](https://github.com/zheznanohana/nekodrop/issues/159)）。
- **移动热点开不了**。nekodrop 不支持把网卡当热点（AP 模式），需要热点请切到按需或暂停（[#156](https://github.com/zheznanohana/nekodrop/issues/156)）。
- **有些软件或游戏登录不了、二维码不显示**。少数软件要求系统里有一块“Windows 无线网卡”，而同时模式下只有 nekodrop 的有线类型网卡。用这类软件时请切到按需（[#33](https://github.com/zheznanohana/nekodrop/issues/33)）。
- **代理软件（如 FlClash / mihomo TUN 模式）需要指定出口网卡**。可在 **设置 → 插件** 里开启自带的「**Clash TUN 联动**」插件，在同时模式与 Windows 原生 Wi-Fi 之间切换时自动切换出口网卡，休眠唤醒后也会自动重连（见 [常见问题与排查](FAQ-and-Troubleshooting)）。
- **网速比原厂驱动慢一些**。网卡要在路由器和 AirDrop 之间来回分时，日常上网够用，但测速不会跑满。

**路由器看到的还是你电脑原来的 MAC 地址**：设置 → 网络与接收 → 「同时连 Wi-Fi 时沿用电脑原来的 MAC 地址」默认开启，DHCP 固定 IP、MAC 过滤等照常生效。你在 Windows 里给 Wi-Fi 设的静态 IPv4 地址也会沿用。

![nekodrop 一体化主窗口：左侧栏底部可直接进入 Wi-Fi 与关于页](https://raw.githubusercontent.com/zheznanohana/nekodrop/main/docs/screenshots/gpui-home.png)

### 同时模式能连哪些 Wi-Fi

| 网络类型 | 同时模式 |
|---|---|
| 开放网络、WPA/WPA2 个人版 | ✅ |
| WPA2/WPA3 混合 | ✅（用 WPA2 连接） |
| 隐藏网络 | ✅ |
| 需要网页登录的网络（校园网、酒店、机场） | ✅ 在左侧栏底部的 **Wi-Fi** 页面点「打开登录页」 |
| 纯 WPA3 个人版、增强型开放（OWE） | 🧪 实验性，未充分实测 |
| 企业网 802.1X（eduroam、PEAP 等） | ❌ 暂不支持，自动改用按需（[#158](https://github.com/zheznanohana/nekodrop/issues/158)） |
| WEP、只用 TKIP、WPA/WPA2 混合（广播用 TKIP） | ❌ 不支持，会提示原因并改用按需。把路由器加密改成「WPA2-PSK / AES」后，在托盘里重新选一次同时模式即可 |

### 为什么有的网卡只能连 5 GHz

MediaTek 的 **MT7902**、**MT7925 / RZ717**、**MT7922 / RZ616**（钻石级，同时模式实测发送 47.8 MB/s、接收 41.5 MB/s）以及 **MT7920**（[#505](https://github.com/zheznanohana/nekodrop/pull/505) 起支持 5 GHz 同时上网）在同时模式下**只能连路由器的 5 GHz**（详见 [支持的网卡](Supported-Cards)）。如果你家 Wi-Fi 只有 2.4 GHz，同时模式就连不上，nekodrop 会自动改用按需并提示原因（[#162](https://github.com/zheznanohana/nekodrop/issues/162)）。打开路由器的 5 GHz 或直接用按需就行。Intel 网卡没有这个限制。

### 哪些网卡没有同时模式

- **Intel BE200**：同时模式会导致固件崩溃，目前关闭，选了也会按需运行（[#153](https://github.com/zheznanohana/nekodrop/issues/153)）。
- **MediaTek MT7921 / RZ608、MT7927 / RZ738**：仅按需运行。
- **所有 Realtek PCIe 网卡**（RTL8852CE、RTL8852BE、RTL8822CE、RTL8821CE、RTL8922AE、RTL8922AE-VS）：仅按需运行。
- **受支持的 Realtek USB 网卡**（**RTL8832CU** Gold、**RTL8821CU** 实验性）：通过 WinUSB 按需接管，传完交还厂商驱动。

在这些卡上选了同时模式，nekodrop 也会自动按需运行并显示「当前按需运行」，这不是故障。

**Intel BE201**（`A840` / `7740` FM）和 Panther Lake 的 **BE211**（`8086:E440`）支持实验性同时模式；BE201 在同时模式下收 iPhone 发来的大文件可能停住，收大文件时建议切到按需。

> **仅局域网互传网卡（如 Intel AC 3165，`v3.3.5+`）**：这类网卡不支持 AirDrop，nekodrop 不会接管或替换你的无线网卡驱动，Windows 原厂 Wi-Fi 保持不动，可直接使用小米互传、LocalSend 等局域网互传协议。

## 按需模式

平时网卡在 Windows 原厂驱动手里，上网和不装 nekodrop 时一模一样。只有在这些时候，nekodrop 才把网卡借过来：

- 你在电脑上发送文件（或在雷达上点「立即开始寻找」）；
- 你打开 nekodrop 主窗口，或展开拖拽悬浮窗；
- 附近有 iPhone 打开了 AirDrop 分享面板——电脑通过**蓝牙**听到它的广播，就去接管网卡，让 iPhone 能看到你。

借用期间 **Windows 会断网**，任务栏 Wi-Fi 图标也会暂时消失。传完之后空闲一段时间，网卡自动还给 Windows，Windows 会连回接管前正在使用的那个 Wi-Fi（[#473](https://github.com/zheznanohana/nekodrop/issues/473)）。静态 IPv4 设置会保留；企业 / 校园网（802.1X）的账号密码从 v2.7.12 起也会保留，更新后第一次可能还要输入一次（[#334](https://github.com/zheznanohana/nekodrop/issues/334)）。从托盘退出 nekodrop 时，网卡同样会还给 Windows。

**可以调的两个设置**（设置 → 网络与接收）：

- **按需模式空闲超时时长**：15 / 30 / 60 / 90 秒，默认 90 秒。AirDrop 准备好之后没有传输，等多久把网卡还回去。
- **按需模式传完文件后立即归还网卡**：开启后，传完约 5 秒就还网卡（并在 15 秒内忽略旁边设备的被动蓝牙唤醒）。

**缺点**：每次用都要断一下网；iPhone 要等电脑接管网卡后才能看到它，会慢几秒。

## 我该选哪个

| 你的情况 | 建议 |
|---|---|
| 网卡支持同时模式，主要用 Wi-Fi 上网，经常 AirDrop | **同时上网和 AirDrop** |
| 需要开热点、用企业网 / 校园 802.1X、某些软件要求无线网卡 | **传文件时临时接管网卡** |
| 很少用 AirDrop，想要原厂驱动的全速 Wi-Fi | **传文件时临时接管网卡** |
| 网卡是 BE200、MT7921、MT7927 或 Realtek（含 USB） | 只能按需，选哪个都一样 |
| 电脑插着网线 | 同时模式也行；网线上网不受影响，也可以在左侧栏 **Wi-Fi** 页面里断开 nekodrop 的 Wi-Fi，AirDrop 会更快 |
| 暂时不想被附近设备看到 | **暂停 AirDrop** |

切换模式时 AirDrop 会重启几秒，网络也会短暂中断。重新点当前已选中的模式不会重启。
