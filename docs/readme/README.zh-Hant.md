<p align="center">
  <img src="../../app/assets/nekodrop.png" width="128" alt="nekodrop">
</p>

<h1 align="center">nekodrop</h1>

<p align="center"><a href="../wiki/MCP-en.md">MCP · v3.4.1 Preview</a></p>

<p align="center">
  <b>用筆電內建無線網卡在 Windows 上原生收發 AirDrop，Wi-Fi 照常上網；<br>同時打通OPPO 互傳、小米互傳、Google Quick Share、華為分享、LocalSend 與跨生態規則中繼。</b><br>
  不需要 USB 網卡，不需要關閉安全啟動，不需要 Linux 虛擬機，也不需要 Mac。
</p>

<p align="center">
  <a href="../../README.md">简体中文</a> · <b>繁體中文</b> · <a href="README.en.md">English</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.fr.md">Français</a> · <a href="README.es.md">Español</a> · <a href="README.ru.md">Русский</a> · <a href="README.uk.md">Українська</a>
</p>

<p align="center">
  <a href="https://nekodrop.studiozhe.com/">官網</a> · <a href="../../../../releases/latest">下載</a> · <a href="../ARCHITECTURE.zh-CN.md">全景架構</a> · <a href="../COMPATIBILITY.zh-CN.md">網卡相容性</a> · <a href="#自助適配網卡">自助適配網卡</a> · <a href="../SPONSOR.zh-CN.md">硬體補貼計畫</a> · <a href="../../CHANGELOG.md">更新日誌</a>
</p>

<p align="center">
  <a href="#交流群"><img alt="QQ群 1137780084" src="https://img.shields.io/badge/QQ%E7%BE%A4-1137780084-12b7f5?logo=qq&logoColor=white"></a>
  <img alt="platform" src="../badges/platform.svg">
  <img alt="speed" src="../badges/speed.zh-CN.svg">
  <img alt="protocols" src="../badges/protocols.zh-CN.svg">
  <img alt="card" src="../badges/card.svg">
  <img alt="license" src="https://img.shields.io/badge/license-GPL--2.0-blue?logo=gnu&logoColor=white">
  <a href="#贊助"><img alt="贊助" src="https://img.shields.io/badge/%E8%B4%8A%E5%8A%A9-%E6%84%9B%E7%99%BC%E9%9B%BB%20%7C%20Buy%20Me%20a%20Coffee-946ce6?logo=githubsponsors&logoColor=white"></a>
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
> **高危病毒／木馬警告**：本專案**僅透過**本倉庫的 [GitHub Releases](https://github.com/zheznanohana/nekodrop/releases) 與官方主頁 **[nekodrop.studiozhe.com](https://nekodrop.studiozhe.com/)** 提供官方下載，**沒有任何其他官網或第三方鏡像**。搜尋引擎中出現的 **`neko-drop.com` 是冒牌病毒／木馬網站**（其分發的 67 MB `NekoDrop.v0.1.1.zip` 為惡意投毒包，並誘導繞過 SmartScreen 與授予管理員權限），**絕對不要下載或執行其中的任何檔案**！

<p align="center">
  <img src="../demo.gif" width="760" alt="實機拍攝：iPhone 與 Windows 11 用內建 Intel AX201 網卡雙向收發原生 AirDrop，同時保持 Wi-Fi 連線">
  <br>
  <sub>實機拍攝：未安裝任何 App 的 iPhone ↔ Windows 11，內建 Intel AX201，全程 Wi-Fi 正常連線。</sub>
</p>

## 一個軟體，打通六種互傳協定

| 生態 / 協定 | 對端裝置 | 是否免裝 App | 說明 |
|---|---|---|---|
| **Apple AirDrop**（原生 AWDL） | iPhone · iPad · Mac | ✅ 原生免裝 | 直接出現在蘋果 AirDrop 清單，實測最高 **74.6 MB/s**；支援「只限聯絡人」（Apple ID / 匯入 Mac 憑證）與 iOS / iPadOS 26.x |
| **OPPO 互傳**（實驗性） | OPPO · OnePlus · realme | ✅ 原生免裝 | 同區域網路 Wi-Fi 下 BLE 雷達自動探索、雙向高速收發，內建隱私去識別化 BLE 診斷掃描器（預設關閉，可在設定開啟） |
| **小米互傳**（澎湃 OS / MIUI，實驗性） | 小米、Redmi、澎湃 OS / MIUI | ✅ 手機內建，免裝 App | 首次在 NekoDrop 掃碼登入小米帳號一次；之後同一區域網路內透過原生 Lyra / mDNS 雙向傳送電腦 ↔ 手機，無需每次掃碼、ADB 或小米電腦管家。實機驗證：電腦 → 手機為 Xiaomi 12S Ultra、17 Pro Max；手機 → 電腦為 Xiaomi 12S Ultra、17 Pro Max。舊裝置仍可使用掃碼接收作為備用方式 |
| **Google Quick Share**（實驗性） | Pixel · 三星 · 其他內建快速分享的 Android | ✅ 原生免裝 | 同區域網路雙向收發，接收前核對兩端驗證碼；手機端接收範圍需設為「所有人」，暫不支援 Wi-Fi Direct 與聯絡人模式（預設關閉，歡迎在 [#128](../../../../issues/128) 回報機型） |
| **華為分享 Huawei Share**（實驗性） | 華為 · 鴻蒙手機和平板 | ✅ 原生免裝 | 同區域網路雙向收發，首次傳輸需手機選「所有人可見」；基於 [anDrop](https://github.com/TakeruF/androp) 的華為分享實作（GPL-3.0），尚未在 Windows 上用華為裝置實機驗證（預設關閉） |
| **LocalSend**（v2，實驗性） | Android · iOS · macOS · Windows · Linux | 需對端安裝 LocalSend | 同區域網路全平台備援，支援雙向 TLS 用戶端憑證，與 AirDrop 共用同一套雷達與傳送介面（預設關閉） |
| **跨生態規則中繼**（視覺化流向圖） | AirDrop ⇄ OPPO 互傳 ⇄ LocalSend 任意組合 | — | 將 Windows 電腦作為本機零設定橋接中繼站：依裝置設定單向/雙向轉發規則，僅規則內來源自動接收並無縫轉發（Quick Share 與華為分享暫不參與中繼） |

## 全新 Rust + GPUI 原生前端（v3.4.0 穩定版）

自 `v3.3.0` 起，nekodrop **告別了舊版 C# WPF 與 .NET 執行環境**，整套桌面前端以 **Rust + GPUI** 從零重寫：

- **純原生 GPU 繪製，零 .NET、零 WebView2**：不再帶著瀏覽器核心或 .NET 執行環境運作，介面、核心協定堆疊與系統服務全鏈路 Rust 化，啟動更快、常駐更輕量。
- **安裝檔瘦身 75%（~78 MB → 19 MB）**：多個協定引擎與背景服務合併為單一 `nekodrop-engine.exe`；不再全量打包所有廠商韌體，首次安裝僅依本機網卡精準下載所需韌體並驗證 SHA-256。
- **Windows Fluent 質感與一體化側欄互動**：原生支援 **Mica / Mica Alt / Acrylic** 磨砂與雲母背景（尊重系統透明與高對比設定），支援跟隨系統 / 深色 / 淺色一鍵切換、卡片圓角即時調節與自訂主題包；首頁與設定合而為一，側欄展開自動靠邊避讓工作列並帶非線性過渡動效，提供雷達 / 清單 / 格狀與「完全模仿 Finder」檢視。
- **富媒體系統通知**：接收照片直接顯示預覽、影片自動擷取封面，B 站（含 `b23.tv`）與 YouTube 連結自動抓取標題與封面，在通知欄內即可一鍵接受、拒絕、開啟或複製。

> 目前穩定版為 **v3.4.0**。直接覆蓋安裝即可保留設定、帳號、歷史紀錄與外掛。舊版 WPF 用戶端仍可從 [v3.2.0](https://github.com/zheznanohana/nekodrop/releases/tag/v3.2.0) 下載。

## 核心亮點

- **最高 74.6 MB/s 極速直連**：v3 原生 Rust AirDrop 引擎實測 846 MB 檔案跑出 **74.6 MB/s**（比舊引擎快約 30%）；Intel AX201 雙向 53 MB/s 且 0 遺失封包，MediaTek MT7922 達 **~48 MB/s**，Intel BE200（Wi-Fi 7）跨頻道並發接收 25.8 MB/s、A-MPDU 傳送達 **32 MB/s**（[實測數據](#速度)）。
- **單卡同時上網 + 純使用者態零門檻**：Intel 與 MediaTek（MT7902 / MT7925 / MT7922 / MT7920）支援**並發模式**，一張網卡同時連 Wi-Fi 上網與收發 AirDrop（預設沿用原 MAC 位址）。基於 UMDF 暫存器代理與 5 套使用者態 C / C++ 無線電後端，**無需關閉 Secure Boot、無需開啟測試簽章模式**，異常一鍵歸還 Windows 原廠 Wi-Fi。
- **順手到像系統內建**：Windows 11 檔案總管一級右鍵「**用 nekodrop 傳送**」、螢幕邊緣懸浮拖放視窗（拖曳檔案 / 網頁連結 / 網頁圖片給單台或多台裝置）、`Ctrl+V` 貼上檔案 / 截圖 / 文字傳送、預設傳送裝置、Windows 分享面板，以及依檔案類型自動歸類收件。
- **模組化外掛商店 + AppContainer 沙箱**：AirDrop 以外的協定皆可按需啟停；支援 [官方外掛商店](https://github.com/zheznanohana/nekodrop-store)（ECDSA P-256 驗簽）與 `ui-bar` / `ui-menu` 前端擴充，第三方模組獨立執行於 Windows **AppContainer 沙箱**；內建 **9 種語言**即時切換。
- **高階實驗開關與省心維護**：Intel 並發模式可選開啟 **Wi-Fi 6 (HE) 上網** 與 **資料面加速**（多執行緒下行實測 156–200 Mbps）；內建穩定版 / 預覽版雙通道自動更新（支援 GitHub 鏡像與 SHA-256 驗證）與服務看門狗，高風險實驗特性預設關閉。

## 目前架構

`v3.3+` 已完成**「Rust + GPUI 用戶端 → 統一 Rust 協定引擎與服務 → C / C++ 使用者態無線電」**的全鏈路收斂：

| 層級 | 元件 | 說明 |
|---|---|---|
| **桌面前端** | `nekodrop.exe`（Rust + GPUI） | GPU 加速繪製、Fluent 材質、雷達 / 清單 / 格狀 / Finder 檢視、系統匣與富通知 |
| **統一引擎與服務** | `nekodrop-engine.exe`（Rust） | 單一原生執行檔按需承載 AirDrop、OPPO / 小米互傳、Quick Share、LocalSend 與 `NekoDropService` |
| **獨立隔離程序** | `nekodrop-huaweishare.exe` · `nekodrop-plugin-host.exe` | 華為分享因 GPL-3.0 授權獨立編譯；第三方外掛運行於 Windows AppContainer 沙箱 |
| **使用者態無線電層** | 5 套 C / C++ 後端 + UMDF 代理 / WinUSB | 涵蓋 Intel / MediaTek / Realtek（含 Wi-Fi 7 與 USB 網卡），韌體首次安裝按卡下載 |

<sub>註：`app/` 下的 C# WPF 用戶端僅為 `v3.2.x` 及更早版本保留參考，不再隨新版安裝檔發布。</sub>

[![nekodrop · 目前架構 · Rust / C++](../architecture.zh-CN.svg)](../ARCHITECTURE.zh-CN.md)

[全景架構](../ARCHITECTURE.zh-CN.md) · [運作原理](../HOW-IT-WORKS.zh-CN.md)

## 速度

**v3 原生 Rust AirDrop 引擎**（`v3.0.0+`）：同一個 846 MB 檔案、同一台 iPhone，舊引擎 57.3 MB/s，v3 實測 **74.6 MB/s**（快約 30%，另一次 68.8 MB/s）。

| 網卡 / 場景 | 實測速度 | 備註 |
|---|---|---|
| **Intel AX201**（HE80 + MTU 1500） | 傳 **53.00 MB/s** · 收 **53.28 MB/s** | 846 MB 約 16 秒傳完，Block Ack 99.85%，0 遺失 |
| **Intel AX211**（A-MPDU 修復後） | 傳 **20–58 MB/s** | 社群實測（修復前 0.3–4 MB/s，見 [#133](../../../../pull/133)） |
| **MediaTek MT7922 / RZ616** | **~48 MB/s** | INFRA_AP HE80 + 256-token TX_FREE + A-MSDU（[#387](../../../../pull/387)） |
| **Realtek RTL8852BE**（按需） | 雙向 **32–40 MB/s** | 單機實測（[#350](../../../../pull/350)） |
| **Intel BE200**（Wi-Fi 7） | 傳 **~32 MB/s** · 跨頻道並發收 **25.8 MB/s** | 並發全程 Wi-Fi 不斷線（[#439](../../../../pull/439)、[#528](../../../../pull/528)） |
| **Realtek RTL8922AE**（Wi-Fi 7，按需） | **22–33 MB/s** | Block Ack 提速後（[#256](../../../../pull/256)） |
| **Intel BE211**（Wi-Fi 7，Panther Lake） | 傳峰值 **24.6 MB/s** · 收 **23.8 MB/s** | 持續傳送 18 MB/s+（[#477](../../../../pull/477)） |
| **Realtek RTL8852CE** / **MT7902** | **~24.5 MB/s** / **~15 MB/s** | RTL8852CE 按需；MT7902 雙向 A-MPDU 接收 |
| **Intel 並發模式 Wi-Fi 下行** | **156–200 Mbps** | 開啟資料面加速（64 槽位 RX BA 重排 + 雙非同步 TAP） |

測試方法見 [docs/TESTING.md](../TESTING.md)。

## 支援的無線網卡

無需購買外接 USB 網卡，直接使用筆電/主機板內建 PCIe / CNVi 無線網卡。各型號依實機驗證與實測表現分為五檔等級：

| 等級 | 判定標準 |
|---|---|
| <img src="../badges/tier-diamond.png" alt="Diamond" height="24"> | 同時連 Wi-Fi（並發）+ 雙向 AirDrop 穩定，且實測**收、發均達 20 MB/s+**（附實測紀錄） |
| <img src="../badges/tier-platinum.png" alt="Platinum" height="24"> | 同時連 Wi-Fi（並發）+ 雙向 AirDrop 穩定可用，且能正常歸還 Windows Wi-Fi |
| <img src="../badges/tier-gold.png" alt="Gold" height="24"> | 按需模式下雙向 AirDrop 穩定可用，且能正常歸還 Windows Wi-Fi |
| <img src="../badges/tier-silver.png" alt="Silver" height="24"> | 實機已跑通雙向 AirDrop，但仍有明顯已知限制或僅單機初步驗證 |
| <img src="../badges/tier-bronze.png" alt="Bronze" height="24"> | 驅動已內建並編譯通過，或僅完成韌體 / DMA 驗證，尚未與蘋果裝置實測雙向互傳 |
| <img src="../badges/tier-unsupported.png" alt="Unsupported" height="24"> | 無上游韌體或無開源使用者態驅動路徑 |

| 廠商 | 後端 | 型號 | 連線模式 | 支援等級 |
|---|---|---|---|---|
| **Intel** | `iwxradio` | AX201（常見 Qu/QuZ CNVi，如 `43F0`） · AX211（常規） | 同時連 Wi-Fi / 按需 | <img src="../badges/tier-diamond.png" alt="Diamond" height="24"> |
| **Intel** | `iwxradio` | AX200 · AX210 · AX203（Arrow Lake） · AX411 / Killer AX1690 · 9560 · 9462 | 同時連 Wi-Fi / 按需 | <img src="../badges/tier-platinum.png" alt="Platinum" height="24"> |
| **Intel** | `iwxradio` | AX201 少見 SoF/HR2 變體（[說明](../AX201-SOF.md)，`7AF0` + `SUBSYS_00748086`） | 同時連 Wi-Fi / 按需 | <img src="../badges/tier-silver.png" alt="Silver" height="24"><br><sub>149 頻道自動使用 20 MHz</sub> |
| **Intel** | `iwxradio` | AX211（Meteor Lake CNVi，`8086:7E40`，Ma） | 同時連 Wi-Fi / 按需 | <img src="../badges/tier-silver.png" alt="Silver" height="24"><br><sub>單機已測，異頻道降速</sub> |
| **Intel** | `iwxradio` | BE201（Wi-Fi 7，CNVi，`8086:A840`） | 同時連線（實驗性）/ 按需 | <img src="../badges/tier-silver.png" alt="Silver" height="24"><br><sub>並發大檔卡住、重連重啟韌體</sub> |
| **Intel** | `iwxradio` | BE200（Wi-Fi 7，MLD，`8086:272B`） | 同時連 Wi-Fi（實驗性）/ 按需 | <img src="../badges/tier-silver.png" alt="Silver" height="24"><br><sub>跨頻道並發接收峰值 25.8 MB/s，Wi-Fi 不斷線；A-MPDU 傳送約 32 MB/s</sub> |
| **Intel** | `iwxradio` | AX211（Panther Lake，Sc CNVi，`8086:E440` 子系統 `0094`，GF 射頻） | 同時連 Wi-Fi / 按需 | <img src="../badges/tier-silver.png" alt="Silver" height="24"><br><sub>單機已測雙向，暫無測速記錄</sub> |
| **Intel** | `iwxradio` | BE211（Wi-Fi 7，Panther Lake，Sc CNVi，`8086:E440`，WH 射頻） | 同時連 Wi-Fi（實驗性）/ 按需 | <img src="../badges/tier-silver.png" alt="Silver" height="24"><br><sub>傳送峰值 24.6 MB/s，持續 18 MB/s 以上；接收 23.8 MB/s</sub> |
| **MediaTek / AMD** | `mtradio` | MT7925 / AMD RZ717 | 5 GHz 同時連 Wi-Fi / 按需 | <img src="../badges/tier-diamond.png" alt="Diamond" height="24"> |
| **MediaTek / AMD** | `mtradio` | MT7902 | 5 GHz 同時連 Wi-Fi / 按需 | <img src="../badges/tier-platinum.png" alt="Platinum" height="24"> |
| **MediaTek / AMD** | `mtradio` | MT7927 / AMD RZ738（`14C3:7927` / `6639` / `0738`，Wi-Fi 7） | 按需接管 | <img src="../badges/tier-silver.png" alt="Silver" height="24"><br><sub>實驗性，單卡實測</sub> |
| **MediaTek / AMD** | `mtkradio` | MT7922 / AMD RZ616 | 5 GHz 同時連 Wi-Fi/ 按需 | <img src="../badges/tier-diamond.png" alt="Diamond" height="24"> |
| **MediaTek / AMD** | `mtkradio` | MT7921 / AMD RZ608 | 按需接管 | <img src="../badges/tier-silver.png" alt="Silver" height="24"><br><sub>雙向已跑通，傳送約 0.5 MB/s</sub> |
| **MediaTek** | `mtkradio` | MT7920 (`14C3:7920`) | 按需接管 | <img src="../badges/tier-silver.png" alt="Silver" height="24"><br><sub>實驗性，單機實測雙向傳輸</sub> |
| **Realtek** | `devourer` | RTL8852CE | 按需接管 | <img src="../badges/tier-gold.png" alt="Gold" height="24"> |
| **Realtek** | `rtw89radio` | [RTL8922AE（`10EC:8922`，Wi-Fi 7）](../RTL8922AE.md) | 僅按需接管 | <img src="../badges/tier-gold.png" alt="Gold" height="24"><br><sub>實測 22–33 MB/s</sub> |
| **Realtek** | `devourer` | RTL8852BE（`10EC:B852` / `B85B`） | 按需接管 | <img src="../badges/tier-silver.png" alt="Silver" height="24"><br><sub>單機實測，雙向 32–40 MB/s</sub> |
| **Realtek** | `devourer` | RTL8822CE (`10EC:C822`) | 按需接管 | <img src="../badges/tier-silver.png" alt="Silver" height="24"><br><sub>單機已測雙向，暫無聚合提速</sub> |
| 其他 | — | 高通 Qualcomm、博通 Broadcom、Lunar Lake 上的 Intel BE211（`8086:A840`）、舊款 Intel 9260 / 9560（8–9 代平台）、USB 網卡 | — | <img src="../badges/tier-unsupported.png" alt="Unsupported" height="24"> |

> **晉級與降級**：任一型號在提交對應標準的實機診斷報告與測速紀錄後即可晉級（Bronze → Silver → Gold → Platinum → Diamond）；若出現嚴重退化且長期無人維護，將降回對應等級。
> 未列出的無線網卡暫不支援 AWDL。完整 PCI ID、韌體版本與適配新網卡指南見 **[網卡相容性](../COMPATIBILITY.zh-CN.md)** · **[網卡狀態與適配新網卡](../CARDS.zh-CN.md)**。

## 自助適配網卡

如果你的網卡不在相容清單裡，可以使用倉庫內建的 [**`add-wifi-card` 技能**](../../.agents/skills/add-wifi-card/SKILL.md)，或直接交給開源的 [**`wifi-card-adapter` agent**](../../.claude/agents/wifi-card-adapter.md)。

- **技能**是適配方法：辨識晶片與板卡版本，判斷能否沿用現有後端或需移植哪些部分，接著建置、驗證雙向 AirDrop 與恢復 Windows Wi-Fi。流程分階段推進：點亮（按需模式）→ 提速（Block Ack / A-MPDU，[如何判斷瓶頸在空口還是上游](../../.agents/skills/add-wifi-card/references/throughput.md)）→ 同時連 Wi-Fi → 睡眠、掃描、停止與交還網卡穩定性，並附有[與網卡持有者遠端實測流程](../../.agents/skills/add-wifi-card/references/field-testing.md)。
- **agent** 會依此技能從頭做到尾：讀取硬體 ID 或 issue，先評估再改碼、執行離線自檢，最後給出改動說明與給網卡持有者的測試步驟。除非你明確要求並確認該機即為測試機，否則它不會在你的電腦上安裝驅動或啟動 radio。

1. 複製原始碼，在程式開發助手中開啟 `nekodrop` 倉庫根目錄。技能隨原始碼提供，無需單獨安裝。

   ```powershell
   git clone https://github.com/zheznanohana/nekodrop.git
   cd nekodrop
   ```

2. 在 **裝置管理員 → 網路介面卡 → 網卡內容 → 詳細資料 → 硬體識別碼** 複製第一條完整 ID，並準備 Windows 版本。也可用[診斷報告](../SUPPORT.zh-CN.md#反馈问题诊断报告)取得資訊。
3. 在 Claude Code 中說「用 wifi-card-adapter 適配我的網卡」交給 agent，或呼叫 `/add-wifi-card` 逐步執行；在 Codex 中呼叫 `$add-wifi-card`。其他助手可直接讀取 [`.agents/skills/add-wifi-card/SKILL.md`](../../.agents/skills/add-wifi-card/SKILL.md)，也可手動依文件操作。
4. 不想自己動手？透過 [**適配新網卡** issue 範本](../../../../issues/new?template=new_card.yml)提交硬體 ID 與診斷報告，若願意協助實測也請勾選。

> 請用 `add-wifi-card` 評估並適配我的網卡。硬體 ID 是 `<完整硬體 ID>`，系統是 `<Windows 版本與組建編號>`。請先判斷能否沿用現有後端，並以按需模式驗證雙向 AirDrop 為目標。

實際可用範圍以目標網卡的 Windows 實機結果為準。新的晶片、匯流排或韌體介面可能需要單獨移植。如需自購網卡參與社群適配，可查看 **[硬體適配補貼計畫與收支紀錄](../SPONSOR.zh-CN.md)** 申請硬體補貼。

## 安裝與回退

> [!WARNING]
> **免責聲明**：安裝與使用 nekodrop 涉及替換或接管無線網卡驅動與系統網路元件，存在導致 Wi-Fi 異常、驅動衝突或其他系統問題的風險。**強烈建議在安裝或升級前先建立 Windows 系統還原點**（開始功能表搜尋「建立還原點」→ 為系統磁碟啟用保護 → 點選「建立」），並妥善備份重要資料。本軟體依「現狀」提供，不作任何明示或暗示擔保，使用風險與損失需自行承擔。

1. 確認環境：**Windows 10 2004+ / Windows 11 x64**、受支援的無線網卡、開啟藍牙。
2. 從 **[Releases](../../../../releases/latest)** 或官方主頁 **[nekodrop.studiozhe.com](https://nekodrop.studiozhe.com/)** 下載 `nekodrop-<版本>-setup.exe` 並執行（`v3.3+` 安裝檔僅約 **19 MB**，首次安裝會依本機網卡聯網下載對應 Wi-Fi 韌體並驗證 SHA-256；安裝程式由 SignPath 簽章，目前為測試憑證，見[程式碼簽章政策](../CODE-SIGNING.md)；若 Windows SmartScreen 跳出提示，點選「其他資訊 → 仍要執行」即可；詳見[隱私說明](../PRIVACY.md)）。
3. 點選系統匣裡的紫色小貓，開啟 **允許接收**；iPhone AirDrop 設為 **所有人（10 分鐘）**（或登入 Apple ID 開啟「只限聯絡人」）。
4. 如需使用 **OPPO 互傳**、**小米互傳**、**Quick Share**、**華為分享**、**LocalSend** 或 **跨生態中繼**，在 **設定 → 互傳與中繼** 中按需開啟即可。（預覽版 2.7.4 起全新安裝只帶 AirDrop，需先在 **設定 → 外掛** 開啟對應模組；升級使用者會保留原有功能。）

**出問題了一鍵恢復**：開始功能表 → **nekodrop - restore Windows Wi-Fi**，網卡立即交還 Windows 原廠驅動。更多排解見 [常見問題](../SUPPORT.zh-CN.md)。

## 介面截圖

<table>
  <tr>
    <td align="center"><img src="../screenshots/gpui-home.png" width="295" alt="全新 Rust + GPUI 主面板：雷達、拖曳與最近紀錄"><br><sub>全新 GPUI 主面板：Fluent 磨砂 + 雷達與拖曳收發</sub></td>
    <td align="center"><img src="../screenshots/gpui-settings.png" width="460" alt="全新 Rust + GPUI 一體化側欄設定頁"><br><sub>一體化側欄展開：雲母背景、主題色與卡片圓角即時調節</sub></td>
  </tr>
</table>

更多截圖與完整功能說明：[使用指南](../USAGE.zh-CN.md)。

## 文件

| 文件 | 內容 |
|---|---|
| [使用指南](../USAGE.zh-CN.md) | 全部功能、安裝細節、連線方式、Wi-Fi 加密、只限聯絡人、安卓互傳 / LocalSend / 中繼、更新與移除 |
| [常見問題](../SUPPORT.zh-CN.md) | 常見故障排解、一鍵回退、產生去識別化診斷報告 |
| [網卡相容性](../COMPATIBILITY.zh-CN.md) · [網卡狀態](../CARDS.zh-CN.md) | 完整 PCI ID、韌體、單卡說明與適配新網卡指南 |
| [可傳送檔案類型](../FILE-TYPES.zh-CN.md) | 檔案/資料夾傳送規則與限制說明 |
| [全景架構](../ARCHITECTURE.zh-CN.md) · [運作原理](../HOW-IT-WORKS.zh-CN.md) | Rust 架構圖、底層原理、開發進度與從原始碼建置 |
| [致謝與程式碼來源](../CREDITS.zh-CN.md) | 貢獻者名單、上游開源程式碼來源與授權條款 |
| [硬體適配補貼計畫與收支紀錄](../SPONSOR.zh-CN.md) | 社群網卡適配補貼規則、申請流程與收支明細 |
| [模組製作指南](../MODULE-GUIDE.md) · [模組規範](../PLUGINS.md) | 自製模組、權限與設定、上架外掛商店 |
| [隱私說明](../PRIVACY.md) | nekodrop 會連線哪些位址、傳送什麼資料 |
| [更新日誌](../../CHANGELOG.md) | 穩定版與預覽版完整變更紀錄 |

## 交流群

歡迎加入 nekodrop 使用者 QQ 群交流與回報實機測試結果：**1137780084**

<p>
  <img src="../community/qq-group.jpg" width="240" alt="nekodrop 使用者 QQ 群 QR Code，群號 1137780084">
</p>

社群友站：[LINUX DO](https://linux.do/)。

## 貢獻者

[@ZyphrZero](https://github.com/ZyphrZero) 在 AX201 SoF/HR2 實機上驗證了雙向 AirDrop、不同頻寬與連線模式，見[測試紀錄](../AX201-SOF.md)。

感謝 [@BaiBaiAi](https://github.com/BaiBaiAi)、[@XXD051030](https://github.com/XXD051030)、[@GGBond-cer](https://github.com/GGBond-cer)、[@DaiJiequn](https://github.com/DaiJiequn)、[@sh17632](https://github.com/sh17632)、[@YiHoooong](https://github.com/YiHoooong)、[@Yanlyn](https://github.com/Yanlyn)、[@lincoo2019](https://github.com/lincoo2019)、[@CarzyBilly](https://github.com/CarzyBilly)、[@Aobing-code](https://github.com/Aobing-code)、[@Futaoj](https://github.com/Futaoj)、[@Benson5650](https://github.com/Benson5650)、[@FaithAluten](https://github.com/FaithAluten)、[@CaoLiang114](https://github.com/CaoLiang114)、[@LiGonghao3](https://github.com/LiGonghao3)、[@Zhanyuanium](https://github.com/Zhanyuanium)、[@fysdm](https://github.com/fysdm)、[@xiaohei2333](https://github.com/xiaohei2333)、[@dddd-zdf](https://github.com/dddd-zdf)、[@xiaoyueRX](https://github.com/xiaoyueRX)、[@GUOLTAI](https://github.com/GUOLTAI)、[@leod86](https://github.com/leod86)、[@jebhi](https://github.com/jebhi)、[@imReker](https://github.com/imReker)、[@mitang-tal](https://github.com/mitang-tal)、[@Kaleidoscope-C](https://github.com/Kaleidoscope-C)、[@Valtarean](https://github.com/Valtarean)、[@projecthorizon993](https://github.com/projecthorizon993)、[@luna-kaze](https://github.com/luna-kaze)、[@charleszhang309](https://github.com/charleszhang309)、[@RayrenSX](https://github.com/RayrenSX)、[@konik-yt](https://github.com/konik-yt)、[@mihomoQ](https://github.com/mihomoQ)、[@eitelkeit0708](https://github.com/eitelkeit0708)、[@cute-aaa](https://github.com/cute-aaa)、[@Anira-Dev](https://github.com/Anira-Dev)、[@zero1025](https://github.com/zero1025)、[@Windyskr](https://github.com/Windyskr)、[@Shigz007](https://github.com/Shigz007)、[@puppywang](https://github.com/puppywang)、[@yiming564](https://github.com/yiming564)、[@Ptnan7](https://github.com/Ptnan7)、[@pedestrian139](https://github.com/pedestrian139)、[@nyako-cake](https://github.com/nyako-cake)、[@J1mmyLau](https://github.com/J1mmyLau)，以及所有提交實機日誌與測試回饋的朋友。詳細貢獻見 [致謝](../CREDITS.zh-CN.md#贡献者)。

介面翻譯（繁體中文、日語、韓語、法語、西班牙語、俄語、烏克蘭語）在 [Crowdin](https://crowdin.com/project/nekodrop) 上協作，新文案先由 AI 補齊並標為待審核，歡迎熟悉在地用語的朋友直接在網頁上校對與改譯。

歡迎在 [Issues](../../../../issues) 回報問題，提交時請附上[診斷報告](../SUPPORT.zh-CN.md#反馈问题诊断报告)。

## 贊助

贊助將優先用於補貼社群貢獻者自購無線網卡進行適配開發與實機測試，收支明細與申請規則公開在 **[硬體適配補貼計畫與收支紀錄](../SPONSOR.zh-CN.md)**。

<a href="https://buymeacoffee.com/nanohana"><img alt="Buy Me a Coffee" src="https://img.shields.io/badge/Buy%20Me%20a%20Coffee-nanohana-FFDD00?style=for-the-badge&logo=buymeacoffee&logoColor=black"></a>
<a href="https://afdian.com/a/nanohana"><img alt="愛發電" src="https://img.shields.io/badge/%E6%84%9B%E7%99%BC%E9%9B%BB-nanohana-946ce6?style=for-the-badge"></a>

## 授權

**GPL-2.0**（[LICENSE](../../LICENSE)）；隨附的第三方元件保留各自的授權條款（[詳情](../CREDITS.zh-CN.md#许可)）。

### 免責聲明

- **獨立專案與商標聲明**：nekodrop 是獨立開源專案，與 Apple、Microsoft、Google、華為、小米、OPPO、vivo、榮耀、Intel、MediaTek、Realtek 及任何裝置或晶片廠商無任何隸屬、合作或官方認可關係。AirDrop、iPhone、iPad、Mac 為 Apple Inc. 的註冊商標；Windows 為 Microsoft Corporation 的商標；Intel 為 Intel Corporation 的商標；Quick Share、華為分享（Huawei Share）、小米互傳（Xiaomi Share）、LocalSend 等名稱及標誌均歸各自權利人所有，此處僅作相容性說明。
- **互操作研究與合規使用**：本專案僅基於公開開源驅動、公開協定文件與跨生態互操作性研究建構，不包含任何受保密協定（NDA）約束的廠商專有原始碼或內部資料。使用者應自行遵守所在地無線電管理、網路安全及相關法律法規。
- **可選帳號、外掛與分發管道邊界**：「僅限聯絡人」等可選登入功能完全由使用者自願啟用並在本機直連官方服務，本專案不收集、不儲存、不中轉任何帳號憑據或傳輸檔案；第三方外掛、主題以及任何非本倉庫 [GitHub Releases](https://github.com/zheznanohana/nekodrop/releases) 或官方主頁 [nekodrop.studiozhe.com](https://nekodrop.studiozhe.com/) 分發的安裝包均由各自發布者獨立負責，與本專案無關。
- **無擔保與風險自擔**：nekodrop 執行時會透過使用者態代理暫時接管無線網卡，屬於實驗性軟體，依據 GPL-2.0 按「原樣（AS IS）」提供，不提供任何明示或暗示擔保。因安裝、使用或解除安裝本軟體引發的網路中斷、系統異常、資料遺失或相容性風險均由使用者自行承擔。

## Star 趨勢

<a href="https://star-history.com/#zheznanohana/nekodrop&Date">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/svg?repos=zheznanohana/nekodrop&type=Date&theme=dark" />
    <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/svg?repos=zheznanohana/nekodrop&type=Date" />
    <img alt="Star History Chart" src="https://api.star-history.com/svg?repos=zheznanohana/nekodrop&type=Date" />
  </picture>
</a>
