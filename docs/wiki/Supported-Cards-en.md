# Supported cards

[简体中文](Supported-Cards) · English

nekodrop isn't an ordinary app: it drives the Wi-Fi chip directly, so **only cards that have been specifically ported work**. It is never "just add a device ID"; each chip family needs its own driver port.

## Finding out which card you have

- Open **Device Manager → Network adapters** and look for the entry with Wi-Fi or Wireless in its name.
- The installer checks for you: if there is no supported Wi-Fi card, it refuses to install and lists the cards it found and why.
- Without installing nekodrop, you can download [`installer/report.ps1`](https://github.com/zheznanohana/nekodrop/blob/main/installer/report.ps1) and run `powershell -ExecutionPolicy Bypass -File report.ps1`. It lists every Wi-Fi card's PCI / USB ID and whether nekodrop can run on it.

## Support list

For what "Concurrent" and "On demand" mean, see [Modes](Modes-Concurrent-vs-On-Demand-en). In short:

- **Concurrent**: one card does Wi-Fi internet and AirDrop at once. Windows' Wi-Fi icon disappears and your internet goes through nekodrop.
- **On demand**: Windows keeps Wi-Fi as usual; nekodrop borrows the card only while AirDrop is in use, and Wi-Fi drops while it does.

### Intel (radio driver: `iwxradio`)

| Card | Modes | 2.4 GHz in Concurrent? | Status |
|---|---|---|---|
| AX201, and 9560 / 9462 / 9461 on the same platform (Qu/QuZ) | Concurrent / On demand | ✅ Yes | ✅ AX201 tested by the author; 9560 tested by a user ([#45](https://github.com/zheznanohana/nekodrop/issues/45)) |
| AX200 | Concurrent / On demand | ✅ Yes | ✅ User-tested ([#1](https://github.com/zheznanohana/nekodrop/issues/1), [#4](https://github.com/zheznanohana/nekodrop/issues/4)) |
| AX210 | Concurrent / On demand | ✅ Yes | ✅ User-tested ([#14](https://github.com/zheznanohana/nekodrop/issues/14), [#18](https://github.com/zheznanohana/nekodrop/issues/18)) |
| AX211 | Concurrent / On demand | ✅ Yes | ✅ User-tested ([#29](https://github.com/zheznanohana/nekodrop/issues/29)); PC → iPhone about 20–58 MB/s |
| AX411 / Killer AX1690 | Concurrent / On demand | ✅ Yes | ✅ User-tested ([#37](https://github.com/zheznanohana/nekodrop/issues/37)) |
| AX203 (Arrow Lake, `8086:7740`); AX211 on the same ID | Concurrent / On demand | ✅ Yes | ✅ AX203 hardware-tested (two-way AirDrop with a Mac); AX211 on Arrow Lake added in v2.4.5 ([#30](https://github.com/zheznanohana/nekodrop/issues/30)) |
| AX201 (SoF / HR2, `8086:7AF0` / `8086:7A70`, subsystem `00748086` / `00708086`) | Concurrent / On demand | ✅ Yes | 🧪 Experimental. `7AF0:00748086` uses 20 MHz on channels 149 and 44 (since v3.1.0); `7A70:00748086` starts at 80 MHz and auto-switches to 20 MHz if 5 GHz TX stalls ([#478](https://github.com/zheznanohana/nekodrop/issues/478)); `7A70:00708086` fixes LTR delay & single-frame RX ([#517](https://github.com/zheznanohana/nekodrop/issues/517)); see the [AX201 SoF notes](https://github.com/zheznanohana/nekodrop/blob/main/docs/AX201-SOF.md) |
| AX201 (Meteor Lake, `8086:7E40`, HR2) | Concurrent / On demand | ✅ Yes | 🧪 Experimental, added in v2.7.10 ([#331](https://github.com/zheznanohana/nekodrop/issues/331)) |
| AX211 (Meteor Lake, `8086:7E40`, Ma) | Concurrent / On demand | ✅ Yes | 🧪 Experimental, added in v2.5.10 ([#246](https://github.com/zheznanohana/nekodrop/pull/246)); two-way AirDrop with an iPhone on one tested PC. PC → iPhone is ~0.3 MB/s while the iPhone is on Wi-Fi off channel 149 (~4.3 MB/s with iPhone Wi-Fi off, [#245](https://github.com/zheznanohana/nekodrop/issues/245)); RX Block Ack & concurrent Wi-Fi scheduling tuned in v3.3.5 ([#549](https://github.com/zheznanohana/nekodrop/issues/549)) |
| BE200 (Wi-Fi 7, `8086:272B`) | **On demand only** | — | 🧪 Experimental. Sending uses A-MPDU on the MLD listener (~**32 MB/s** to an iPhone on one laptop, back-to-back sends included, [#528](https://github.com/zheznanohana/nekodrop/pull/528)); receiving is slow and large files can stall ([#153](https://github.com/zheznanohana/nekodrop/issues/153), [#281](https://github.com/zheznanohana/nekodrop/issues/281), [#295](https://github.com/zheznanohana/nekodrop/issues/295)). Concurrent crashes its firmware and is disabled (choosing Concurrent runs on demand) |
| AX211 (Lunar Lake, `8086:A840`, subsystem `009x`) | Concurrent / On demand | ✅ Yes | 🧪 Experimental, since v2.8.7 ([#383](https://github.com/zheznanohana/nekodrop/issues/383)) |
| BE201 (Wi-Fi 7, CNVi, `8086:A840`; Arrow Lake `8086:7740` FM subsystems `00E0` / `00E4` / `00E8` / `00EC`) | Concurrent (experimental) / On demand | ✅ Yes | 🧪 Experimental and slow: `A840` verified both ways (~2–4 MB/s send, up to ~8 MB/s receive; large iPhone → PC files stall in Concurrent, use On demand; Wi-Fi reconnect restarts firmware for ~13–25 s). `7740` FM subsystems (`00E0`/`00E4`/`00E8`/`00EC`) added in v3.3.3 ([#347](https://github.com/zheznanohana/nekodrop/issues/347), [#540](https://github.com/zheznanohana/nekodrop/pull/540)), sharing the same firmware (radio boot & Wi-Fi verified; real-hardware AirDrop feedback welcome). BE211 on either ID (WH radio) is not supported |
| BE211 (Wi-Fi 7, Panther Lake, `8086:E440`) | Concurrent (experimental) / On demand | ✅ Yes | 🧪 Experimental (since v3.0.9, [#477](https://github.com/zheznanohana/nekodrop/pull/477)): sending peaks at 24.6 MB/s (18 MB/s+ sustained), receiving 23.8 MB/s; since v3.1.5 back-to-back sends stay fast ([#488](https://github.com/zheznanohana/nekodrop/pull/488)) |
| AX211 (Panther Lake, `8086:E440`, subsystem `0094`) | Concurrent / On demand | ✅ Yes | 🧪 Experimental |

### MediaTek / AMD

| Card | Radio driver | Modes | 2.4 GHz in Concurrent? | Status |
|---|---|---|---|---|
| MT7902 (`14C3:7902`) | `mtradio` | Concurrent / On demand | ❌ **5 GHz only** | ✅ Two-way AirDrop (~15 MB/s receive, ~5 MB/s send) and 5 GHz Concurrent Wi-Fi tested by the author |
| MT7925 / AMD RZ717 (`14C3:7925` / `0717`) | `mtradio` | Concurrent / On demand | ❌ **5 GHz only** | ✅ Hardware-tested: two-way AirDrop (~37.5 MB/s avg / 52.5 MB/s peak send, ~27.5 MB/s receive) and 5 GHz Concurrent Wi-Fi |
| MT7927 / AMD RZ738 (Wi-Fi 7, `14C3:7927` / `6639` / `0738`) | `mtradio` | **On demand only** | — | 🧪 Experimental, added in v2.7.7; two-way AirDrop tested on one card, receiving ~9 MB/s |
| MT7922 / AMD RZ616 (`14C3:7922` / `0616`, `0B48:7922`) | `mtkradio` | Concurrent / On demand | ❌ **5 GHz only** | **Diamond**: 5 GHz Concurrent verified; AirDrop benchmarks **47.8 MB/s** sending and **41.5 MB/s** sustained receiving ([#387](https://github.com/zheznanohana/nekodrop/pull/387)). Since v3.3.0 also recognizes `0B48:7922` (e.g., Redmi Book Pro 15 2023, [#529](https://github.com/zheznanohana/nekodrop/issues/529), [#532](https://github.com/zheznanohana/nekodrop/pull/532)) |
| MT7921 / AMD RZ608 (`14C3:7961` / `0608`) | `mtkradio` | **On demand only** | — | 🧪 Experimental; two-way AirDrop tested ([#308](https://github.com/zheznanohana/nekodrop/issues/308), [#338](https://github.com/zheznanohana/nekodrop/issues/338)); v3.3.5 fixed QoS Data framing for iPadOS 26.4 (Apple N1) and mid-transfer peer timeout stalls. Concurrent is disabled ([#72](https://github.com/zheznanohana/nekodrop/issues/72)) |
| MT7920 (`14C3:7920`) | `mtkradio` | Concurrent / On demand | ❌ **5 GHz only** | 🧪 Experimental; two-way transfers on two Acer Nitro laptops, 5 GHz Concurrent verified on one (~29 MB/s receive, 7–15 MB/s send; [#490](https://github.com/zheznanohana/nekodrop/pull/490), [#505](https://github.com/zheznanohana/nekodrop/pull/505)); TX queue & RX Block Ack recovery tuned in v3.3.5 ([#536](https://github.com/zheznanohana/nekodrop/issues/536)) |

### Realtek (PCIe)

| Card | Radio driver | Modes | Status |
|---|---|---|---|
| RTL8852CE (`10EC:C852`) | `nekodrop-radio-rtl` (based on winawdl / devourer) | **On demand only** | ✅ Two-way AirDrop user-tested, peak ~24.5 MB/s ([#61](https://github.com/zheznanohana/nekodrop/issues/61)) |
| RTL8852BE (`10EC:B852` / `B85B`) | `nekodrop-radio-rtl` (based on winawdl / devourer) | **On demand only** | 🧪 Experimental, both ways since v2.8.1; on one `10EC:B852` PC with an iPhone: ~32 MB/s receiving, 36–40 MB/s sending ([#350](https://github.com/zheznanohana/nekodrop/pull/350)). The card's own Bluetooth pauses while a transfer runs |
| RTL8822CE (`10EC:C822`) | `nekodrop-radio-rtl` (based on winawdl / devourer) | **On demand only** | 🧪 Experimental, built in since v3.0.4; tested both ways with an iPhone on one PC; no frame aggregation yet ([#462](https://github.com/zheznanohana/nekodrop/pull/462)) |
| RTL8821CE (`10EC:C821`) | `nekodrop-radio-rtl` (based on winawdl / devourer) | **On demand only** | ⚠️ Experimental; firmware boot, 8821C PHY/RF init, RX and pcap verified on one PC; two-way AirDrop with a Mac confirmed by the contributor (#565) |
| RTL8922AE (`10EC:8922`) | `nekodrop-radio-rtw89` (Linux `rtw89` port) | **On demand only** | 🧪 Experimental, two-way AirDrop tested with an iPhone: sending ~22–27 MB/s, receiving ~33 MB/s. See the [RTL8922AE guide](https://github.com/zheznanohana/nekodrop/blob/main/docs/RTL8922AE.md) |
| RTL8922AE-VS (`10EC:892B`) | `nekodrop-radio-rtw89` (Linux `rtw89` port) | **On demand only** | 🧪 Experimental, added in v3.3.5 ([#534](https://github.com/zheznanohana/nekodrop/issues/534)) |

### Realtek USB (WinUSB, On demand only)

Supported USB adapters do not use the PCIe register proxy: `nekodrop-radio-rtl.exe --usb <vid>:<pid>` drives them directly via **WinUSB** (administrator rights required, no kernel driver). The adapter is offline while AirDrop is active and is handed back to the Realtek / TP-Link driver afterward.

| Card | USB ID | Modes | Status |
|---|---|---|---|
| **RTL8832CU / RTL8852CU** (TP-Link RTL8832CU) | `2357:0150` | **On demand only** (WinUSB) | ✅ **Gold** ([#531](https://github.com/zheznanohana/nekodrop/pull/531)). Stable two-way AirDrop with an iPhone: PC → iPhone peak ~7.6 MB/s, iPhone → PC ~20 MB/s. If a power cycle or replug leaves it in driver-CD mode (`0BDA:1A2B`), nekodrop switches it back to Wi-Fi mode automatically when taking the card |
| **RTL8821CU** (1T1R, 5 GHz 40 MHz / 2.4 GHz 20 MHz) | `0BDA:C820` (WLAN interface `MI_02`) | **On demand only** (WinUSB) | 🧪 Experimental (since v3.3.5). Measured ~1.5–2.9 MB/s (~2.7–2.9 MB/s at 40 MHz). **Required setup**: you **must disable the adapter's built-in `MI_00` Bluetooth** (otherwise the radio stalls at `polling FW boot`), and pair it with a separate **external BLE adapter supporting the LE peripheral role** for AirDrop discovery and PC → iPhone wake |

### LAN-share-only adapters (no AirDrop)

| Adapter | PCI ID | Notes |
|---|---|---|
| Intel Dual Band Wireless-AC 3165 | `8086:3165` | `v3.3.5+` ([#494](https://github.com/zheznanohana/nekodrop/issues/494)): **Does not support AirDrop / AWDL**, but PCs with only this card can install nekodrop to use LAN sharing (Xiaomi HyperOS Share, LocalSend, etc.) over Windows' native Intel Wi-Fi driver without taking over the card (see [AC 3165 notes](https://github.com/zheznanohana/nekodrop/blob/main/docs/XIAOMI-SHARE-3165.md)) |

## What the table terms mean

**"On demand only"** — this card's radio driver can do AirDrop but can't also stay connected to your router. If you pick "Wi-Fi and AirDrop together" in Settings, nekodrop still runs it as "Take the card when sharing". That's not a fault.

**"5 GHz only"** — under nekodrop's driver, these MediaTek cards can't get frames that need an acknowledgement out on 2.4 GHz, and every frame to a router needs one. So in Concurrent mode they can only join a router's 5 GHz band.

- If your router uses the same name for 2.4 GHz and 5 GHz, nekodrop joins the 5 GHz one automatically.
- If your Wi-Fi is **2.4 GHz only**, Concurrent mode can't connect. nekodrop then says "Running on demand: This Wi-Fi is 2.4 GHz only, and this card joins only 5 GHz beside AirDrop", gives the card back to Windows and runs on demand ([#162](https://github.com/zheznanohana/nekodrop/issues/162)). Fix: turn on your router's 5 GHz band, or just use On demand.
- On demand is not affected: everyday internet uses the vendor's Windows driver, and 2.4 GHz works normally.

## Cards that don't work

These don't work today:

- **Qualcomm** (WCN6855 / QCNFA765 / WCN7850 and others): not feasible as a user-mode driver today.
- **Broadcom** (including Broadcom cards in Apple computers): AWDL lives in closed firmware with no open implementation.
- **Some Intel cards**: BE211 on Lunar Lake / Arrow Lake (`8086:A840` / `8086:7740`, WH radio), the old Intel 9260, and 9560 on 8th/9th-gen platforms (`9DF0` / `A370`).
- **Other Realtek** (RTL8851BE, RTL8852AE, …) and **other MediaTek** (such as MT7663).
- **Other USB Wi-Fi adapters and wired Ethernet**: only the two Realtek USB adapters listed above (RTL8832CU, RTL8821CU) are supported today; other USB adapters and wired Ethernet can't run AirDrop ([#144](https://github.com/zheznanohana/nekodrop/issues/144)).

## Getting a new card supported

Each chip has to be debugged on real hardware, and the developers can only port cards they have. New cards mostly come from people who own one:

1. Submit the card's details with the [new card template](https://github.com/zheznanohana/nekodrop/issues/new?template=new_card.yml). The developers explain which port could work. If nobody takes it on, the issue is closed for now and can be reopened whenever someone does.
2. To do it yourself, follow the [guide to adding a card](https://github.com/zheznanohana/nekodrop/blob/main/docs/ADDING-A-CARD.md) and open a PR with a diagnostic report showing two-way AirDrop on real hardware. The repository includes an `add-wifi-card` skill for AI coding assistants, so you can try even if drivers are new to you.
3. To support a port by sponsoring, see [Sponsoring](https://github.com/zheznanohana/nekodrop/blob/main/docs/SPONSOR.md).

## If your card isn't detected

Cards are recognized by PCI ID. If yours belongs to a family above but isn't detected, go to **Settings → Card & advanced → Wi-Fi card**, choose the card and its model, and click **Use this model**. A wrong model may keep AirDrop from starting; choose **Automatic** to undo.

Full PCI ID and firmware lists: [Card compatibility](https://github.com/zheznanohana/nekodrop/blob/main/docs/COMPATIBILITY.md) and [Card status](https://github.com/zheznanohana/nekodrop/blob/main/docs/CARDS.md) in the repository.
