# 支持的网卡

简体中文 · [English](Supported-Cards-en)

nekodrop 不是普通的 App，它要直接驱动网卡芯片，所以**只有专门适配过的网卡才能用**。不是“加个设备 ID 就行”，每个芯片家族都要单独移植一套驱动。

## 怎么看自己是什么网卡

- 打开 **设备管理器 → 网络适配器**，找名字里带 Wi-Fi / Wireless 的那一项。
- 安装程序会自动检查：如果没有受支持的无线网卡，它会拒绝安装，并列出它找到的网卡和原因。
- 不想先装 nekodrop，也可以下载 [`installer/report.ps1`](https://github.com/zheznanohana/nekodrop/blob/main/installer/report.ps1)，运行 `powershell -ExecutionPolicy Bypass -File report.ps1`，它会列出每块无线网卡的 PCI / USB ID 以及 nekodrop 能不能在上面运行。

## 支持列表

“同时”和“按需”是什么意思，见 [两种模式](Modes-Concurrent-vs-On-Demand)。简单说：

- **同时**：一张网卡同时上网 + AirDrop，Windows 的 Wi-Fi 图标会消失，上网改走 nekodrop。
- **按需**：平时 Windows 照常上网，只在收发 AirDrop 时临时借用网卡，借用期间会断网。

### Intel（驱动程序：`iwxradio`）

| 网卡 | 可用模式 | 同时模式能连 2.4 GHz 吗 | 状态 |
|---|---|---|---|
| AX201，以及同平台的 9560 / 9462 / 9461（Qu/QuZ） | 同时 / 按需 | ✅ 能 | ✅ AX201 作者实测；9560 用户实测（[#45](https://github.com/zheznanohana/nekodrop/issues/45)） |
| AX200 | 同时 / 按需 | ✅ 能 | ✅ 用户实测（[#1](https://github.com/zheznanohana/nekodrop/issues/1)、[#4](https://github.com/zheznanohana/nekodrop/issues/4)） |
| AX210 | 同时 / 按需 | ✅ 能 | ✅ 用户实测（[#14](https://github.com/zheznanohana/nekodrop/issues/14)、[#18](https://github.com/zheznanohana/nekodrop/issues/18)） |
| AX211 | 同时 / 按需 | ✅ 能 | ✅ 用户实测（[#29](https://github.com/zheznanohana/nekodrop/issues/29)）；电脑 → iPhone 约 20–58 MB/s |
| AX411 / Killer AX1690 | 同时 / 按需 | ✅ 能 | ✅ 用户实测（[#37](https://github.com/zheznanohana/nekodrop/issues/37)） |
| AX203（Arrow Lake，`8086:7740`）；同一 ID 上的 AX211 | 同时 / 按需 | ✅ 能 | ✅ AX203 已真机实测与 Mac 双向可用；Arrow Lake 上的 AX211 从 v2.4.5 起支持（[#30](https://github.com/zheznanohana/nekodrop/issues/30)） |
| AX201（SoF / HR2，`8086:7AF0` / `8086:7A70`，子系统 `00748086` / `00708086`） | 同时 / 按需 | ✅ 能 | 🧪 实验性。`7AF0:00748086` 在 149 和 44 信道自动改用 20 MHz（v3.1.0 起）；`7A70:00748086` 默认 80 MHz、仅在发送卡顿时自动切换并记住 20 MHz（[#478](https://github.com/zheznanohana/nekodrop/issues/478)）；`7A70:00708086` 修正了 LTR 延迟与单帧接收（[#517](https://github.com/zheznanohana/nekodrop/issues/517)），见 [AX201 SoF 说明](https://github.com/zheznanohana/nekodrop/blob/main/docs/AX201-SOF.md) |
| AX201（Meteor Lake，`8086:7E40`，HR2） | 同时 / 按需 | ✅ 能 | 🧪 实验性，v2.7.10 起支持（[#331](https://github.com/zheznanohana/nekodrop/issues/331)） |
| AX211（Meteor Lake，`8086:7E40`，Ma） | 同时 / 按需 | ✅ 能 | 🧪 实验性，v2.5.10 起支持（[#246](https://github.com/zheznanohana/nekodrop/pull/246)）；一台真机与 iPhone 双向可用。iPhone 连着非 149 信道的 Wi-Fi 时电脑 → iPhone 约 0.3 MB/s，断开 iPhone Wi-Fi 约 4.3 MB/s（[#245](https://github.com/zheznanohana/nekodrop/issues/245)）；v3.3.5 调整了接收端 Block Ack 与并发让行（[#549](https://github.com/zheznanohana/nekodrop/issues/549)） |
| BE200（Wi-Fi 7，`8086:272B`） | **只有按需** | — | 🧪 实验性。发送走 MLD 监听端 A-MPDU，实测电脑 → iPhone 约 **32 MB/s** 且连续发送不掉速（[#528](https://github.com/zheznanohana/nekodrop/pull/528)）；接收仍较慢、大文件可能中途停住（[#153](https://github.com/zheznanohana/nekodrop/issues/153)、[#281](https://github.com/zheznanohana/nekodrop/issues/281)、[#295](https://github.com/zheznanohana/nekodrop/issues/295)）。同时模式会让固件崩溃，已关闭，选“同时”也按需运行 |
| AX211（Lunar Lake，`8086:A840`，子系统 `009x`） | 同时 / 按需 | ✅ 能 | 🧪 实验性，v2.8.7 起支持（[#383](https://github.com/zheznanohana/nekodrop/issues/383)） |
| BE201（Wi-Fi 7，CNVi，`8086:A840`；Arrow Lake `8086:7740` FM 子系统 `00E0` / `00E4` / `00E8` / `00EC`） | 同时（实验性）/ 按需 | ✅ 能 | 🧪 实验性，速度较慢：`A840` 已真机验证双向可用（发送约 2–4 MB/s，接收最高约 8 MB/s），同时模式下 iPhone 发大文件可能停住、重连 Wi-Fi 会重启固件约 13–25 秒。`7740` 的 FM 子系统（`00E0`/`00E4`/`00E8`/`00EC`）自 v3.3.3 起支持（[#347](https://github.com/zheznanohana/nekodrop/issues/347)、[#540](https://github.com/zheznanohana/nekodrop/pull/540)），共用同一固件（已验证无线电启动与 Wi-Fi 连接，实机 AirDrop 传输欢迎反馈）。两个 ID 上的 BE211（WH 射频）均不支持 |
| BE211（Wi-Fi 7，Panther Lake，`8086:E440`） | 同时（实验性）/ 按需 | ✅ 能 | 🧪 实验性（v3.0.9 起，[#477](https://github.com/zheznanohana/nekodrop/pull/477)）：发送峰值 24.6 MB/s、持续 18 MB/s+，接收 23.8 MB/s；v3.1.5 起连续发送保持高速聚合（[#488](https://github.com/zheznanohana/nekodrop/pull/488)） |
| AX211（Panther Lake，`8086:E440` 子系统 `0094`） | 同时 / 按需 | ✅ 能 | 🧪 实验性 |

### MediaTek / AMD

| 网卡 | 驱动程序 | 可用模式 | 同时模式能连 2.4 GHz 吗 | 状态 |
|---|---|---|---|---|
| MT7902（`14C3:7902`） | `mtradio` | 同时 / 按需 | ❌ **只能连 5 GHz** | ✅ 作者实测双向 AirDrop（收约 15 MB/s、发约 5 MB/s）与 5 GHz 同时上网 |
| MT7925 / AMD RZ717（`14C3:7925` / `0717`） | `mtradio` | 同时 / 按需 | ❌ **只能连 5 GHz** | ✅ 真机实测双向 AirDrop（发送均速约 37.5 MB/s、峰值 52.5 MB/s，接收约 27.5 MB/s）与 5 GHz 同时上网 |
| MT7927 / AMD RZ738（Wi-Fi 7，`14C3:7927` / `6639` / `0738`） | `mtradio` | **只有按需** | — | 🧪 实验性，v2.7.7 起支持；单卡实测双向 AirDrop，接收约 9 MB/s |
| MT7922 / AMD RZ616（`14C3:7922` / `0616`、`0B48:7922`） | `mtkradio` | 同时 / 按需 | ❌ **只能连 5 GHz** | **Diamond（钻石）**：5 GHz 并发已验证，AirDrop 发送 **47.8 MB/s**、持续接收 **41.5 MB/s**（[#387](https://github.com/zheznanohana/nekodrop/pull/387)）。v3.3.0 起也识别 `0B48:7922`（如 Redmi Book Pro 15 2023，[#529](https://github.com/zheznanohana/nekodrop/issues/529)、[#532](https://github.com/zheznanohana/nekodrop/pull/532)） |
| MT7921 / AMD RZ608（`14C3:7961` / `0608`） | `mtkradio` | **只有按需** | — | 🧪 实验性；已实测双向传输（[#308](https://github.com/zheznanohana/nekodrop/issues/308)、[#338](https://github.com/zheznanohana/nekodrop/issues/338)）；v3.3.5 修正了 iPadOS 26.4（Apple N1）的 QoS 数据帧格式及传到一半断连问题。同时模式已关闭，仅允许按需（[#72](https://github.com/zheznanohana/nekodrop/issues/72)） |
| MT7920（`14C3:7920`） | `mtkradio` | 同时 / 按需 | ❌ **只能连 5 GHz** | 🧪 实验性；两台 Acer Nitro 双向传输成功，其中一台验证了 5 GHz 同时上网（接收最高约 29 MB/s，发送 7–15 MB/s；[#490](https://github.com/zheznanohana/nekodrop/pull/490)、[#505](https://github.com/zheznanohana/nekodrop/pull/505)）；v3.3.5 针对该卡优化了发送队列与接收 Block Ack 恢复（[#536](https://github.com/zheznanohana/nekodrop/issues/536)） |

### Realtek（PCIe）

| 网卡 | 驱动程序 | 可用模式 | 状态 |
|---|---|---|---|
| RTL8852CE（`10EC:C852`） | `nekodrop-radio-rtl`（基于 winawdl / devourer） | **只有按需** | ✅ 用户实测双向可用，峰值约 24.5 MB/s（[#61](https://github.com/zheznanohana/nekodrop/issues/61)） |
| RTL8852BE（`10EC:B852` / `B85B`） | `nekodrop-radio-rtl`（基于 winawdl / devourer） | **只有按需** | 🧪 实验性，v2.8.1 起双向可用；一台 `10EC:B852` 电脑与 iPhone 实测：接收约 32 MB/s，发送 36–40 MB/s（[#350](https://github.com/zheznanohana/nekodrop/pull/350)）。传输进行时，这张卡自带的蓝牙会暂停 |
| RTL8822CE（`10EC:C822`） | `nekodrop-radio-rtl`（基于 winawdl / devourer） | **只有按需** | 🧪 实验性，v3.0.4 起内置；一台电脑与 iPhone 双向已实测，还没有帧聚合（[#462](https://github.com/zheznanohana/nekodrop/pull/462)） |
| RTL8821CE（`10EC:C821`） | `nekodrop-radio-rtl`（基于 winawdl / devourer） | **仅按需** | ⚠️ 实验性；已在一台电脑上验证固件启动、8821C PHY/RF 初始化、RX 与 pcap 抓包；贡献者已实测与 Mac 双向 AirDrop（#565） |
| RTL8922AE（`10EC:8922`） | `nekodrop-radio-rtw89`（移植自 Linux `rtw89`） | **只有按需** | 🧪 实验性，已与 iPhone 真机双向验证：发送约 22–27 MB/s，接收约 33 MB/s。见 [RTL8922AE 测试记录](https://github.com/zheznanohana/nekodrop/blob/main/docs/RTL8922AE.md) |
| RTL8922AE-VS（`10EC:892B`） | `nekodrop-radio-rtw89`（移植自 Linux `rtw89`） | **只有按需** | 🧪 实验性，v3.3.5 起支持（[#534](https://github.com/zheznanohana/nekodrop/issues/534)） |

### Realtek USB（WinUSB 按需接管）

受支持的 USB 网卡不走 PCIe 寄存器代理，而是通过 `nekodrop-radio-rtl.exe --usb <vid>:<pid>` 走 **WinUSB** 直接驱动（需要管理员权限，无内核驱动）。AirDrop 期间该卡不上网，传完自动交还 Realtek / TP-Link 原厂驱动。

| 网卡 | USB ID | 可用模式 | 状态 |
|---|---|---|---|
| **RTL8832CU / RTL8852CU**（TP-Link RTL8832CU） | `2357:0150` | **只有按需**（WinUSB） | ✅ **Gold**（[#531](https://github.com/zheznanohana/nekodrop/pull/531)）。与 iPhone 实测双向稳定：电脑 → iPhone 峰值约 7.6 MB/s，iPhone → 电脑约 20 MB/s；断电重插后若停在驱动光盘模式（`0BDA:1A2B`），取卡时会自动切回网卡模式 |
| **RTL8821CU**（1T1R，5 GHz 40 MHz / 2.4 GHz 20 MHz） | `0BDA:C820`（无线接口 `MI_02`） | **只有按需**（WinUSB） | 🧪 实验性（v3.3.5 起）。实测双向约 1.5–2.9 MB/s（40 MHz 下约 2.7–2.9 MB/s）。**必看限制**：使用前**必须禁用这张卡自带的 `MI_00` 蓝牙**（启用后 radio 会卡在 `polling FW boot`），且自带蓝牙不支持 LE 外设角色，AirDrop 发现与电脑 → iPhone 唤醒需要**另配支持 LE 外设角色的外置蓝牙（BLE）适配器** |

### 仅局域网互传网卡（不支持 AirDrop）

| 网卡 | PCI ID | 说明 |
|---|---|---|
| Intel Dual Band Wireless-AC 3165 | `8086:3165` | `v3.3.5+`（[#494](https://github.com/zheznanohana/nekodrop/issues/494)）：**不支持 AirDrop / AWDL**，但允许仅有这张卡的电脑安装 nekodrop。安装后保持 Windows 原厂 Intel 驱动不动、不接管网卡，直接通过现有 Wi-Fi 使用小米澎湃 OS 互传、LocalSend 等局域网协议（详见 [AC 3165 说明](https://github.com/zheznanohana/nekodrop/blob/main/docs/XIAOMI-SHARE-3165.md)） |

## 表格里的几个关键词

**“只有按需”是什么意思？** 这张卡的驱动程序只会 AirDrop，不会同时连路由器。你在设置里选“同时上网和 AirDrop”，nekodrop 也会自动按“传文件时临时接管网卡”的方式运行。这不是故障。

**“只能连 5 GHz”是什么意思？** MediaTek 这几张卡在 nekodrop 的驱动下，2.4 GHz 上需要对方确认的帧发不出去，而连路由器的每一帧都需要确认，所以同时模式只能连路由器的 5 GHz。

- 如果你的路由器是双频同名（2.4G 和 5G 用同一个名字），nekodrop 会自动连 5 GHz 那个。
- 如果你家 Wi-Fi **只有 2.4 GHz**，同时模式就连不上。nekodrop 会提示「已改用按需：当前 Wi-Fi 只有 2.4 GHz，这张网卡同时连 Wi-Fi 时只能连 5 GHz」，并把网卡还给 Windows，改按需运行（[#162](https://github.com/zheznanohana/nekodrop/issues/162)）。解决办法：打开路由器的 5 GHz，或者直接用按需模式。
- 按需模式不受影响：平时上网用的是 Windows 原厂驱动，2.4 GHz 照常可用。

## 不支持的网卡

下面这些目前不能用：

- **高通 Qualcomm**（如 WCN6855 / QCNFA765 / WCN7850）：用户态驱动目前做不到。
- **博通 Broadcom**（包括苹果电脑里的博通卡）：AWDL 在闭源固件里，没有开源实现。
- **部分 Intel**：Lunar Lake / Arrow Lake 平台上的 BE211（`8086:A840` / `8086:7740`，WH 射频）、老款 Intel 9260 和 8–9 代平台上的 9560（`9DF0` / `A370`）。
- **其他 Realtek**（如 RTL8851BE、RTL8852AE 等）和**其他 MediaTek**（如 MT7663）。
- **其他 USB 无线网卡、有线网卡**：目前仅支持上面列出的两款 Realtek USB 网卡（RTL8832CU、RTL8821CU），其他 USB 无线网卡以及有线网卡跑不了 AirDrop（[#144](https://github.com/zheznanohana/nekodrop/issues/144)）。

## 想让 nekodrop 支持新网卡

每种芯片都要在真机上反复调试，开发者只能适配手上有的卡，所以新网卡主要靠有卡的人一起完成：

1. 用 [新网卡模板](https://github.com/zheznanohana/nekodrop/issues/new?template=new_card.yml) 提交网卡信息，开发者会说明可行的移植路线。没有人接手时 issue 会先关闭，以后有人做随时可以重开。
2. 愿意动手的话，照着 [适配新网卡指南](https://github.com/zheznanohana/nekodrop/blob/main/docs/ADDING-A-CARD.md) 做，完成后提交 PR（附真机双向 AirDrop 的诊断报告）。仓库里带有给 AI 编程助手用的 `add-wifi-card` 技能，不熟悉驱动也可以试。
3. 想用赞助的方式支持适配，见 [赞助说明](https://github.com/zheznanohana/nekodrop/blob/main/docs/SPONSOR.zh-CN.md)。

## 识别不出来怎么办

网卡按 PCI ID 自动识别。如果你的卡属于上面的家族、但没被识别，可以在 **设置 → 网卡与高级 → 无线网卡** 里手动选择网卡和型号，点「使用这个型号」。选错型号可能让 AirDrop 起不来，点「自动识别」就能恢复。

更完整的 PCI ID 和固件清单见仓库里的 [网卡兼容性](https://github.com/zheznanohana/nekodrop/blob/main/docs/COMPATIBILITY.zh-CN.md) 和 [网卡状态](https://github.com/zheznanohana/nekodrop/blob/main/docs/CARDS.zh-CN.md)。
