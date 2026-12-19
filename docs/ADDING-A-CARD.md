# Adding a Wi-Fi card / 适配新网卡

nekodrop runs AirDrop on a card through three layers. Each has a small
interface, so a new card family touches each layer once and nothing else.

nekodrop 分三层驱动网卡，每层都有一个小接口。适配一个新的网卡家族时，每层各实现一次即可，其余代码不用动。

```
NekoDropService (C#)                     user-mode radio daemon (C++)          kernel
┌──────────────────────────┐   spawn    ┌──────────────────────────┐  IOCTL  ┌────────────────────┐
│ CardCatalog  (which card)│ ─────────▶ │ radio daemon             │ ──────▶ │ driver/regproxy    │
│ IChipModule → vendor     │            │  speaks winawdl's radio  │         │ (UMDF register     │
│  backend (how start)     │            │  pipe to awdld           │         │  proxy, largest BAR)│
└──────────────────────────┘            └──────────────────────────┘         └────────────────────┘
```

Everything above the daemon (awdld, the AirDrop engine, the client) is the
same for every card: the daemon speaks winawdl's radio pipe
(`\\.\pipe\winawdl-radio`, `radio_link.h`) and nothing else.

radio 守护进程之上的部分（awdld、AirDrop 引擎、客户端）对所有网卡都一样：守护进程只需要实现 winawdl 的 radio 管道协议。

Follow the [add-wifi-card skill](../.agents/skills/add-wifi-card/SKILL.md) for
hardware identification, deciding whether to reuse or port a backend, and testing
the result. [Open it in your coding assistant](readme/README.en.md#adapt-your-wi-fi-card)
or follow the guide manually. The [wifi-card-adapter agent](../.claude/agents/wifi-card-adapter.md)
runs the same skill end to end in Claude Code.

通过 [add-wifi-card 技能](../.agents/skills/add-wifi-card/SKILL.md)识别硬件、判断是复用还是移植后端，并验证适配结果。可以[在编程助手中使用](../README.md#自助适配网卡)，也可以直接按文档操作。[wifi-card-adapter agent](../.claude/agents/wifi-card-adapter.md) 会在 Claude Code 里按同一个技能从头做到尾。

## Today / 现状

One **vendor backend** per brand (`app/service/Radio/`: `IntelBackend`,
`MediaTekBackend`, `RealtekBackend`) owns that brand's radio command-line
grammar. In front of it, one **chip module** (`IChipModule`) per chip family
holds everything specific to that chip: its daemon, the options it acts on,
per-chip tuning of the start (`Adapt`) and the behaviour the Supervisor follows
(`ChipTraits`: how to stop it, slow scans, panel hints…). The service creates
only the detected vendor's backend.

每个品牌一个**厂商后端**（`app/service/Radio/`），负责该品牌 radio 的命令行格式；前面每个芯片家族一个**芯片模块**（`IChipModule`，统一格式），放这颗芯片特有的一切：守护进程、支持的选项、启动参数微调（`Adapt`）和 Supervisor 要遵循的行为（`ChipTraits`）。服务只创建检测到的那个品牌的后端。

| Vendor backend | Chip (`ChipKind`) | Daemon | Cards | Station |
|---|---|---|---|---|
| Intel | `Iwx` | `nekodrop-radio.exe` (`iwxradio/`) | Intel 22000 / AX210 / Bz families | yes |
| MediaTek | `Mt7902` | `nekodrop-radio-mt.exe` (`mtradio/`) | MT7902 | 5 GHz |
| MediaTek | `Mt7925` | `nekodrop-radio-mt.exe --mt7925` | MT7925, RZ717 | 5 GHz |
| MediaTek | `Mt792x` | `nekodrop-radio-mtk.exe` (`mtkradio/`) | MT7922 / MT7921 | 5 GHz (MT7921 on demand) |
| Realtek | `Rtl8852` | `nekodrop-radio-rtl.exe` (winawdl / devourer) | RTL8852CE, RTL8852BE | no: on demand |
| Realtek | `Rtl8821` | `nekodrop-radio-rtl.exe` (winawdl / devourer) | RTL8821CE | no: on demand, 1T1R |
| Realtek | `Rtw89` | `nekodrop-radio-rtw89.exe` (`rtw89radio/`) | RTL8922AE | no: on demand |

## Checklist / 步骤

### 1. A radio daemon / radio 守护进程

Either an existing project that already speaks the radio pipe (winawdl's
radio did, so RTL8852CE needed no C++ in this repo), or a new backend inside
`iwxradio/`:

- implement the device calls and declare what it can do in
  `static constexpr RadioCapabilities kCapabilities` (`iwxradio/src/radio_backend.h`);
  every `supports_*` bit defaults to "cannot";
- `radio::check_backend_contract<Dev>()` (a `static_assert` in `radio_main.cpp`)
  fails the build if a declared capability lacks its calls;
- offline tests go in `iwxradio/tests/` (run by `iwx_selftest` in CI).

Unknown options make winawdl's daemon exit with status 2: the service passes a
daemon only what its vendor backend's `BuildArgs` returns.

要么复用已经实现 radio 管道协议的现成项目（RTL8852CE 就是直接用 winawdl 的 radio，本仓库没写一行 C++），要么在 `iwxradio/` 里实现一个新后端：实现设备调用，在 `kCapabilities` 里声明能力；`check_backend_contract` 会在编译期检查声明的能力有没有对应的实现。

### 2. The service / 服务

- `app/service/CardCatalog.cs`: an `AdapterProfile` per PCI ID with its
  `ChipKind`, `AdapterCapabilities` (`SupportsConcurrentWifi=false` makes
  Concurrent run on demand), its vendor's driver provider names (to give the
  card back), and `Active: true`.
- `app/service/Radio/`: a new chip family gets a `ChipKind` value and an
  `IChipModule` in its vendor's backend file (daemon name, `Supported`,
  `Adapt`/`ChipArgs` for chip-only flags, `ChipTraits` for run-time
  behaviour). A new brand gets an `IVendorBackend` registered in
  `RadioBackends`. Card-specific behaviour goes into the chip module, never
  into `Supervisor` as a test of the card kind.
- `CardCatalog.ManualModels`: add the model so users whose card is not
  recognized by its ID can pick it by hand (Settings > Wi-Fi card).
- `CardCatalog.SelfTest()` (`NekoDropService --selftest`, run by the build)
  checks that every chip has exactly one module in its vendor's backend and
  pins each chip's traits. `NekoDropService --dump-radio-launches` prints every
  card's command line: diff it before and after a backend change.

在 `CardCatalog.cs` 里给每个 PCI ID 加一条 `AdapterProfile`（能力、厂商驱动名），在 `app/service/Radio/` 对应品牌的后端文件里加芯片模块（`IChipModule`），再在 `ManualModels` 里加上型号，供自动识别失败的用户手动选择。`--selftest` 会检查每个芯片都有且只有一个模块；改后端前后用 `--dump-radio-launches` 对比所有网卡的启动参数。

### 3. The register proxy / 寄存器代理驱动

- `driver/regproxy/winawdl_regproxy.inf`: add `PCI\VEN_xxxx&DEV_yyyy`. Generic
  IDs rank below the vendor's driver, so this takes over nothing by itself.
  Windows binds a driver only to an ID its INF lists, so a card picked by hand
  also needs its ID here.
- `regproxy.c` maps the largest memory BAR of at least 8 KiB; raise
  `AdapterCapabilities.MinBarBytes` if the card needs more.

在 INF 里加上硬件 ID（通用 ID 的优先级低于厂商驱动，加上去不会抢任何网卡）。Windows 只会把驱动绑到 INF 里列出的 ID 上，所以手动选择的网卡也必须在这里。

### 4. Installer and diagnostics / 安装器和诊断报告

- `installer/install.ps1`: `$SupportedCardPattern` and `$WifiChips`
  (its `-SelfTest` runs in the build);
- `installer/report.ps1` and `installer/restore.ps1`: the same tables
  (their self-tests fail when they drift apart);
- `installer/install.ps1`, `uninstall.ps1`, `restore.ps1`: the daemon's process
  name in the lists of processes they stop;
- `scripts/build-installer.ps1`: build the daemon into `build\stage\radio\`,
  and copy its licence to `licenses\`.

### 5. Docs / 文档

The card tables in `README.md`, `docs/readme/README.en.md` and `docs/COMPATIBILITY*.md`.

## Candidates / 候选

From the 2026-11-22 survey. Only a card with a working Windows user-mode
driver ("a wheel") is a one-step addition; the rest are driver ports.

| Card | Status |
|---|---|
| Realtek RTL8852CE `10EC:C852` | done (winawdl + devourer) |
| Realtek RTL8852BE `10EC:B852`/`B85B` | done, experimental (`devourer` 8852B PCIe; `10EC:B852` bring-up/RXQ/RPQ verified, two-way AirDrop with an iPhone tested on one PC); RTL8851BE `B851` remains separate |
| Realtek RTL8821CU (USB, `0BDA:C820`, MI_02) | done, experimental: devourer's Jaguar2 HAL over the USB radio (`--usb 0bda:c820`), 40 MHz HT MCS7/40 on 5 GHz / 20 MHz on 2.4 GHz, single stream; `DEVOURER_JAGUAR2_8821C` is enabled by `scripts/patch-radio-8821cu.py` |
| Realtek RTL8821CE (`10EC:C821`) | done, experimental: devourer Jaguar2/8821C on the 88xx Windows ring plane (`scripts/patch-radio-c821.py`), firmware/RX/pcap verified on one PC; two-way AirDrop with a Mac confirmed by the contributor (#565) |
| Other Realtek USB adapters (RTL8812AU/8821AU/8812BU/8812CU/8852BU/8852CU…) | devourer drives them over libusb; winawdl's radio opens USB only for its Kestrel ids and the 8821C, their HAL must be compiled in, and they need a WinUSB driver |
| Intel Ma `2729`, SnJ `2726` | `cards.h` knows them; needs the `SnJ` firmware and API 72–83 command versions (`7E40` with the GF radio runs experimentally on `ma-b0-gf-a0-89`) |
| MediaTek MT7921/MT7922 `14C3:7961`/`0608`/`7922`/`0616` | no Windows user-mode driver yet: a port of Linux mt76 |
| Intel BE200 / BE201 | done, experimental: the MLD command set (API 86+) is implemented ([BE200.md](BE200.md)) |
| Atheros AR9xxx (ath9k) | no firmware at all (the driver does everything), fully open: Linux `ath9k`, OpenBSD `athn`; old 802.11n cards |
| Qualcomm, Broadcom | not planned (MHI/QMI firmware stack; closed AWDL offload) |

Where the driver to port comes from: the Intel radio is ForbiddenItlwm's,
itself OpenBSD's iwx ported to macOS. No other card family has an open
Hackintosh driver (Broadcom and old Atheros cards there run Apple's own closed
drivers with patches), so the source to port is the Linux/BSD driver, as
itlwm did: `rtw89` (Realtek 8852AE/BE/CE, GPL-2.0 OR BSD-3-Clause),
`mt76` (MediaTek, ISC), `ath9k`/`athn`. A port is a new backend under
`iwxradio/` (or a separate daemon speaking the radio pipe) on the same
register proxy and user-mode DMA.

驱动从哪里移植：Intel 的 radio 来自 ForbiddenItlwm，而它本身是 OpenBSD iwx 驱动的 macOS 移植。其他牌子在黑苹果上都没有开源驱动（Broadcom 和老 Atheros 用的是苹果自己的闭源驱动加补丁），所以要像 itlwm 一样，从 Linux/BSD 驱动移植：`rtw89`（Realtek）、`mt76`（MediaTek）、`ath9k`/`athn`（Atheros）。
