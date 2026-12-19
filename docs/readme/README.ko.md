<p align="center">
  <img src="../../app/assets/nekodrop.png" width="128" alt="nekodrop">
</p>

<h1 align="center">nekodrop</h1>

<p align="center"><a href="../wiki/MCP-en.md">MCP · v3.4.1 Preview</a></p>

<p align="center">
  <b>노트북 내장 Wi-Fi 카드로 Windows에서 Wi-Fi 인터넷 연결을 유지한 채 네이티브 AirDrop 송수신 —<br>여기에 OPPO Share, Xiaomi Share, Google Quick Share, Huawei Share, LocalSend 및 규칙 기반 크로스 생태계 중계까지 지원합니다.</b><br>
  USB 동글 불필요, Secure Boot 해제 불필요, Linux 가상머신 불필요, Mac 불필요.
</p>

<p align="center">
  <a href="../../README.md">简体中文</a> · <a href="README.zh-Hant.md">繁體中文</a> · <a href="README.en.md">English</a> · <a href="README.ja.md">日本語</a> · <b>한국어</b> · <a href="README.fr.md">Français</a> · <a href="README.es.md">Español</a> · <a href="README.ru.md">Русский</a> · <a href="README.uk.md">Українська</a>
</p>

<p align="center">
  <a href="https://nekodrop.studiozhe.com/">공식 웹사이트</a> · <a href="../../../../releases/latest">다운로드</a> · <a href="../ARCHITECTURE.md">아키텍처</a> · <a href="../COMPATIBILITY.md">지원 카드</a> · <a href="#wi-fi-카드-직접-지원-추가">카드 직접 추가</a> · <a href="../SPONSOR.md">하드웨어 지원금</a> · <a href="../../CHANGELOG.md">변경 기록</a>
</p>

<p align="center">
  <a href="#커뮤니티"><img alt="QQ Group 1137780084" src="https://img.shields.io/badge/QQ%20Group-1137780084-12b7f5?logo=qq&logoColor=white"></a>
  <img alt="platform" src="../badges/platform.svg">
  <img alt="speed" src="../badges/speed.svg">
  <img alt="protocols" src="../badges/protocols.svg">
  <img alt="card" src="../badges/card.svg">
  <img alt="license" src="https://img.shields.io/badge/license-GPL--2.0-blue?logo=gnu&logoColor=white">
  <a href="#후원"><img alt="Sponsor" src="https://img.shields.io/badge/Sponsor-Buy%20Me%20a%20Coffee%20%7C%20Afdian-946ce6?logo=githubsponsors&logoColor=white"></a>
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
> **바이러스 / 악성코드 경고**: NekoDrop의 **공식 다운로드 경로**는 이 저장소의 [GitHub Releases](https://github.com/zheznanohana/nekodrop/releases)와 공식 웹사이트 **[nekodrop.studiozhe.com](https://nekodrop.studiozhe.com/)** 뿐이며, **그 외 다른 웹사이트나 비공식 미러는 일절 없습니다**. **`neko-drop.com`은 악성코드(트로이 목마)를 유포하는 가짜 사이트입니다**(67 MB `NekoDrop.v0.1.1.zip`을 유포하며 SmartScreen 우회 및 관리자 권한 허용을 유도함). **절대 다운로드하거나 실행하지 마세요!**

<p align="center">
  <img src="../demo.gif" width="760" alt="실기기 데모: 내장 Intel AX201로 Wi-Fi 연결을 유지하며 iPhone과 Windows 11 간 네이티브 AirDrop 양방향 전송">
  <br>
  <sub>실기기 데모: 별도 앱 없는 iPhone ↔ 내장 Intel AX201 Windows 11, 전송 중 Wi-Fi 상시 연결 유지.</sub>
</p>

## 앱 하나로 6가지 공유 프로토콜 통합

| 생태계 / 프로토콜 | 상대 기기 | 상대 앱 불필요? | 설명 |
|---|---|---|---|
| **Apple AirDrop** (네이티브 AWDL) | iPhone · iPad · Mac | ✅ 네이티브 | Apple AirDrop 목록에 바로 표시, 실측 최대 **74.6 MB/s**; **연락처만** 모드(Apple ID 로그인 또는 Mac 인증서 가져오기) 및 iOS / iPadOS 26.x 지원 |
| **OPPO Share** (실험적) | OPPO · OnePlus · realme | ✅ 네이티브 | 동일 Wi-Fi LAN에서 BLE 레이더 자동 탐색 및 고속 양방향 전송, 개인정보 마스킹 BLE 진단 스캐너 내장(기본 꺼짐) |
| **Xiaomi Share** (HyperOS / MIUI, 실험적) | Xiaomi, Redmi, HyperOS / MIUI | ✅ 기본 내장 | NekoDrop에서 QR로 Xiaomi 계정에 최초 1회 로그인하면, 이후 동일 LAN의 네이티브 Lyra / mDNS로 PC ↔ 스마트폰 양방향 전송이 가능합니다(매번 QR, ADB, Xiaomi PC Manager 불필요). 실기기 검증: PC → 스마트폰은 Xiaomi 12S Ultra 및 17 Pro Max, 스마트폰 → PC는 Xiaomi 12S Ultra 및 17 Pro Max. 구형 기기용 QR 수신도 계속 지원합니다 |
| **Google Quick Share** (실험적) | Pixel · Samsung · 기타 Quick Share 내장 Android | ✅ 네이티브 | 동일 LAN 양방향 전송(수신 전 양쪽 인증 코드 확인). 스마트폰 공개 범위를 '모든 사용자'로 설정 필요. Wi-Fi Direct 및 연락처 모드는 미지원(기본 꺼짐, [#128](../../../../issues/128)에서 기기 제보 환영) |
| **Huawei Share** (실험적) | Huawei · HarmonyOS 스마트폰/태블릿 | ✅ 네이티브 | 동일 LAN 양방향 전송(첫 전송 시 '모두에게 공개' 필요). [anDrop](https://github.com/TakeruF/androp)의 Huawei Share 구현(GPL-3.0) 기반이며 Windows 실기기 검증 미완료(기본 꺼짐) |
| **LocalSend** (v2, 실험적) | Android · iOS · macOS · Windows · Linux | 상대에 LocalSend 필요 | 상호 TLS 클라이언트 인증서를 지원하는 범용 LAN 폴백, AirDrop과 동일한 레이더 및 전송 UI 공유(기본 꺼짐) |
| **규칙 기반 크로스 생태계 중계** (흐름도 지원) | AirDrop ⇄ OPPO Share ⇄ LocalSend 모든 조합 | — | Windows PC를 설정 없는 로컬 브리지로 활용: 기기별 단방향/양방향 전달 규칙을 설정하면 일치하는 출처만 자동 수신 및 중계(Quick Share와 Huawei Share는 현재 미지원) |

## 완전히 새로운 Rust + GPUI 네이티브 프론트엔드 (v3.4.0 안정 버전)

`v3.3.0`부터 nekodrop은 **기존 C# WPF 클라이언트와 .NET 런타임을 완전히 버리고** 데스크톱 프론트엔드를 **Rust + GPUI**로 처음부터 다시 작성했습니다:

- **순수 GPU 가속 네이티브 UI — .NET 없음, WebView2 없음:** 브라우저 껍데기나 .NET 런타임 부담 없이 UI, 핵심 프로토콜 엔진, 시스템 서비스까지 전 구간을 Rust로 통합해 더 빠르고 가볍습니다.
- **설치 파일 75% 다이어트 (~78 MB → 19 MB):** 핵심 프로토콜과 서비스를 단일 `nekodrop-engine.exe`로 통합했습니다. 전체 펌웨어를 묶지 않고 첫 설치 시 내 Wi-Fi 카드에 맞는 펌웨어만 SHA-256 검증 후 내려받습니다.
- **Windows Fluent 질감 & 통합 사이드바 UX:** 네이티브 **Mica / Mica Alt / Acrylic** 배경(시스템 투명도·고대비 설정 준수), 시스템/다크/라이트 즉시 전환, 카드 모서리 둥글기 실시간 조절, 테마 팩을 지원합니다. 홈과 설정을 하나의 확장형 사이드바 창으로 통합했고, 레이더 / 리스트 / 그리드 및 「Finder 스타일」 AirDrop 뷰를 제공합니다.
- **리치 Windows 알림:** 사진 미리보기, 동영상 썸네일 추출, Bilibili(`b23.tv`)·YouTube 링크 제목 및 커버 미리보기를 지원하며 알림에서 바로 수락·거절·열기·복사가 가능합니다.

> 현재 안정 버전은 **v3.4.0**입니다. 덮어쓰기 설치 시 설정, 계정, 기록 및 플러그인이 유지됩니다. 이전 WPF 버전은 [v3.2.0](https://github.com/zheznanohana/nekodrop/releases/tag/v3.2.0)에서 다운로드할 수 있습니다.

## 주요 특징

- **최대 74.6 MB/s 초고속 직결:** v3 네이티브 Rust AirDrop 엔진으로 846 MB 파일 **74.6 MB/s** 실측(이전 대비 약 30% 향상). Intel AX201 양방향 53 MB/s(드롭 0), MediaTek MT7922 **~48 MB/s**, Intel BE200(Wi-Fi 7) 이종 채널 동시 수신 25.8 MB/s · A-MPDU 송신 **~32 MB/s**([벤치마크](#속도)).
- **Wi-Fi 유지 + 순수 사용자 모드:** Intel 및 MediaTek(MT7902 / MT7925 / MT7922 / MT7920)에서 **동시 연결 모드**를 지원하며 원래 MAC 주소를 유지합니다. UMDF 레지스터 프록시와 5개 C / C++ 사용자 모드 백엔드 기반으로 **Secure Boot 해제·테스트 서명 모드 불필요**, 문제 시 원클릭으로 Windows 기본 Wi-Fi 복구.
- **Windows 기본 기능처럼 자연스러운 UX:** Windows 11 탐색기 1차 우클릭(**nekodrop으로 보내기**), 화면 가장자리 드래그 앤 드롭 플로팅 창(파일·URL·웹 이미지를 단일/다중 기기로 전송), `Ctrl+V` 클립보드 붙여넣기 전송(파일/스크린샷/텍스트), Windows 공유 시트 연동, 파일 유형별 자동 폴더 분류.
- **모듈형 플러그인 스토어 + AppContainer 샌드박스:** AirDrop 외 프로토콜은 필요할 때만 활성화. [공식 플러그인 스토어](https://github.com/zheznanohana/nekodrop-store)(ECDSA P-256 서명 검증)와 `ui-bar` / `ui-menu` 확장을 지원하며 서드파티 모듈은 Windows **AppContainer 샌드박스**에 격리 실행됩니다. **9개 언어 UI** 즉시 전환 지원.
- **고급 실험 스위치 및 자동 유지보수:** Intel 동시 연결 **Wi-Fi 6 (HE)** 및 **데이터 플레인 가속**(다운로드 156–200 Mbps 실측), Stable / Preview 자동 업데이터(GitHub 미러 및 SHA-256 검증), 서비스 워치독 내장(모든 실험 기능은 기본 비활성화).

## 현재 아키텍처

`v3.3+`는 **「Rust + GPUI 클라이언트 → 통합 Rust 엔진 & 서비스 → C / C++ 사용자 모드 무선」** 구조로 통합되었습니다:

| 계층 | 구성 요소 | 역할 |
|---|---|---|
| **데스크톱 프론트엔드** | `nekodrop.exe` (Rust + GPUI) | GPU 렌더링 UI, Fluent 재질, 레이더/리스트/그리드/Finder 뷰, 트레이 & 리치 알림 |
| **통합 엔진 & 서비스** | `nekodrop-engine.exe` (Rust) | 단일 바이너리로 AirDrop, OPPO/Xiaomi Share, Quick Share, LocalSend 및 `NekoDropService` 온디맨드 실행 |
| **독립 격리 프로세스** | `nekodrop-huaweishare.exe` · `nekodrop-plugin-host.exe` | Huawei Share는 GPL-3.0 라이선스로 분리 빌드; 서드파티 플러그인은 Windows AppContainer 샌드박스에서 실행 |
| **사용자 모드 무선 계층** | 5개 C / C++ 백엔드 + UMDF 프록시 / WinUSB | Intel / MediaTek / Realtek(Wi-Fi 7·USB 포함) 지원; 첫 설치 시 카드별 펌웨어 다운로드 |

<sub>참고: `app/`의 C# WPF 클라이언트는 `v3.2.x` 이하 참고용으로만 보존되며 새 설치 파일에는 포함되지 않습니다.</sub>

[![nekodrop · 현재 아키텍처 · Rust / C++](../architecture.svg)](../ARCHITECTURE.md)

[아키텍처 개요](../ARCHITECTURE.md) · [동작 원리](../HOW-IT-WORKS.md)

## 속도

**v3 네이티브 Rust AirDrop 엔진**(`v3.0.0+`): 같은 846 MB 파일·같은 iPhone 기준 이전 엔진 57.3 MB/s → **74.6 MB/s**(약 30% 향상, 다른 측정 68.8 MB/s).

| 카드 / 시나리오 | 실측 속도 | 비고 |
|---|---|---|
| **Intel AX201** (HE80 + MTU 1500) | 송신 **53.00 MB/s** · 수신 **53.28 MB/s** | 846 MB 약 16초, Block Ack 99.85%, 드롭 0 |
| **Intel AX211** (A-MPDU 수정 후) | 송신 **20–58 MB/s** | 커뮤니티 실측(이전 0.3–4 MB/s, [#133](../../../../pull/133)) |
| **MediaTek MT7922 / RZ616** | **~48 MB/s** | INFRA_AP HE80 + 256-token TX_FREE + A-MSDU ([#387](../../../../pull/387)) |
| **Realtek RTL8852BE** (온디맨드) | 양방향 **32–40 MB/s** | 단일 PC 실측 ([#350](../../../../pull/350)) |
| **Intel BE200** (Wi-Fi 7) | 송신 **~32 MB/s** · 이종 채널 동시 수신 **25.8 MB/s** | 동시 연결 중 Wi-Fi 유지 ([#439](../../../../pull/439), [#528](../../../../pull/528)) |
| **Realtek RTL8922AE** (Wi-Fi 7, 온디맨드) | **22–33 MB/s** | Block Ack 적용 ([#256](../../../../pull/256)) |
| **Intel BE211** (Wi-Fi 7, Panther Lake) | 송신 피크 **24.6 MB/s** · 수신 **23.8 MB/s** | 지속 송신 18 MB/s+ ([#477](../../../../pull/477)) |
| **Realtek RTL8852CE** / **MT7902** | **~24.5 MB/s** / **~15 MB/s** | RTL8852CE 온디맨드; MT7902 양방향 A-MPDU 수신 |
| **Intel 동시 연결 Wi-Fi 다운로드** | **156–200 Mbps** | 데이터 플레인 가속 활성화(64슬롯 RX BA + 듀얼 비동기 TAP) |

측정 방법은 [docs/TESTING.md](../TESTING.md).

## 지원 Wi-Fi 카드

외장 USB 어댑터 없이 노트북·메인보드 내장 PCIe / CNVi Wi-Fi 카드를 그대로 사용합니다. 실기기 검증과 실측 속도에 따라 5단계 티어로 구분합니다:

| 티어 | 기준 |
|---|---|
| <img src="../badges/tier-diamond.png" alt="Diamond" height="24"> | Wi-Fi 동시 연결 + 안정적 양방향 AirDrop, 실측 **송수신 모두 20 MB/s 이상**(측정 기록 포함) |
| <img src="../badges/tier-platinum.png" alt="Platinum" height="24"> | Wi-Fi 동시 연결 + 안정적 양방향 AirDrop 및 정상적인 Windows Wi-Fi 반환 |
| <img src="../badges/tier-gold.png" alt="Gold" height="24"> | 온디맨드 모드에서 안정적 양방향 AirDrop 및 정상적인 Windows Wi-Fi 반환 |
| <img src="../badges/tier-silver.png" alt="Silver" height="24"> | 실기기 양방향 AirDrop 확인 완료, 단 알려진 제한 사항 존재 또는 단일 기기 초기 검증 |
| <img src="../badges/tier-bronze.png" alt="Bronze" height="24"> | 내장 드라이버 빌드 완료 또는 펌웨어 / DMA 구동 확인(Apple 기기 종단간 미검증) |
| <img src="../badges/tier-unsupported.png" alt="Unsupported" height="24"> | 업스트림 펌웨어 또는 오픈 사용자 모드 드라이버 경로 없음 |

| 제조사 | 백엔드 | 모델 | 연결 모드 | 티어 |
|---|---|---|---|---|
| **Intel** | `iwxradio` | AX201(일반 Qu/QuZ CNVi, 예: `43F0`) · AX211(표준) | 동시 Wi-Fi / 온디맨드 | <img src="../badges/tier-diamond.png" alt="Diamond" height="24"> |
| **Intel** | `iwxradio` | AX200 · AX210 · AX203(Arrow Lake) · AX411 / Killer AX1690 · 9560 · 9462 | 동시 Wi-Fi / 온디맨드 | <img src="../badges/tier-platinum.png" alt="Platinum" height="24"> |
| **Intel** | `iwxradio` | 희귀 AX201 SoF/HR2 변종([참고](../AX201-SOF.md), `7AF0` + `SUBSYS_00748086`) | 동시 Wi-Fi / 온디맨드 | <img src="../badges/tier-silver.png" alt="Silver" height="24"><br><sub>ch 149에서 자동으로 20 MHz 사용</sub> |
| **Intel** | `iwxradio` | AX211(Meteor Lake CNVi, `8086:7E40`, Ma) | 동시 Wi-Fi / 온디맨드 | <img src="../badges/tier-silver.png" alt="Silver" height="24"><br><sub>단일 카드 테스트, ch 149 외 저속</sub> |
| **Intel** | `iwxradio` | BE201(Wi-Fi 7, CNVi, `8086:A840`) | 동시(실험적) / 온디맨드 | <img src="../badges/tier-silver.png" alt="Silver" height="24"><br><sub>동시 수신 정지, 재연결 시 FW 재시작</sub> |
| **Intel** | `iwxradio` | BE200(Wi-Fi 7, MLD, `8086:272B`) | 동시 연결(실험적) / 온디맨드 | <img src="../badges/tier-silver.png" alt="Silver" height="24"><br><sub>교차 채널 동시 연결 수신 최대 25.8 MB/s·Wi-Fi 유지, A-MPDU 송신 약 32 MB/s</sub> |
| **Intel** | `iwxradio` | AX211(Panther Lake, Sc CNVi, `8086:E440` 서브시스템 `0094`, GF 라디오) | 동시 연결 / 온디맨드 | <img src="../badges/tier-silver.png" alt="Silver" height="24"><br><sub>단일 기기 양방향 확인, 속도 기록 없음</sub> |
| **Intel** | `iwxradio` | BE211(Wi-Fi 7, Panther Lake, Sc CNVi, `8086:E440`, WH 라디오) | 동시 연결(실험적) / 온디맨드 | <img src="../badges/tier-silver.png" alt="Silver" height="24"><br><sub>송신 최대 24.6 MB/s·지속 18 MB/s 이상, 수신 23.8 MB/s</sub> |
| **MediaTek / AMD** | `mtradio` | MT7925 / AMD RZ717 | 5 GHz 동시 Wi-Fi / 온디맨드 | <img src="../badges/tier-diamond.png" alt="Diamond" height="24"> |
| **MediaTek / AMD** | `mtradio` | MT7902 | 5 GHz 동시 Wi-Fi / 온디맨드 | <img src="../badges/tier-platinum.png" alt="Platinum" height="24"> |
| **MediaTek / AMD** | `mtradio` | MT7927 / AMD RZ738(`14C3:7927` / `6639` / `0738`, Wi-Fi 7) | 온디맨드 | <img src="../badges/tier-silver.png" alt="Silver" height="24"><br><sub>실험적, 카드 1개로 검증</sub> |
| **MediaTek / AMD** | `mtkradio` | MT7922 / AMD RZ616 | 5 GHz 동시 Wi-Fi / 온디맨드 | <img src="../badges/tier-diamond.png" alt="Diamond" height="24"> |
| **MediaTek / AMD** | `mtkradio` | MT7921 / AMD RZ608 | 온디맨드 | <img src="../badges/tier-silver.png" alt="Silver" height="24"><br><sub>양방향 동작, 전송 약 0.5 MB/s</sub> |
| **MediaTek** | `mtkradio` | MT7920 (`14C3:7920`) | 온디맨드 | <img src="../badges/tier-silver.png" alt="Silver" height="24"><br><sub>실험적, PC 한 대에서 양방향 확인</sub> |
| **Realtek** | `devourer` | RTL8852CE | 온디맨드 | <img src="../badges/tier-gold.png" alt="Gold" height="24"> |
| **Realtek** | `rtw89radio` | [RTL8922AE(`10EC:8922`, Wi-Fi 7)](../RTL8922AE.md) | 온디맨드 전용 | <img src="../badges/tier-gold.png" alt="Gold" height="24"><br><sub>실측 22–33 MB/s</sub> |
| **Realtek** | `devourer` | RTL8852BE(`10EC:B852` / `B85B`) | 온디맨드 | <img src="../badges/tier-silver.png" alt="Silver" height="24"><br><sub>PC 1대 실측, 양방향 32–40 MB/s</sub> |
| **Realtek** | `devourer` | RTL8822CE (`10EC:C822`) | 온디맨드 | <img src="../badges/tier-silver.png" alt="Silver" height="24"><br><sub>PC 1대에서 양방향 실측, 프레임 집계는 아직 미지원</sub> |
| 기타 | — | Qualcomm, Broadcom, Lunar Lake의 Intel BE211(`8086:A840`), 구형 Intel 9260 / 9560(8–9세대), USB 어댑터 | — | <img src="../badges/tier-unsupported.png" alt="Unsupported" height="24"> |

> **승급 및 강등:** 실기기 진단 보고서와 기준 속도 측정 기록을 제출하면 티어가 승급되며(Bronze → Silver → Gold → Platinum → Diamond), 심각한 회귀가 장기간 방치되면 강등될 수 있습니다.
> 목록에 없는 카드는 AWDL을 지원하지 않습니다. 전체 PCI ID, 펌웨어 및 포팅 가이드: **[카드 호환성](../COMPATIBILITY.md)** · **[카드 현황 및 포팅](../CARDS.md)**.

## Wi-Fi 카드 직접 지원 추가

사용 중인 카드가 호환 목록에 없다면 저장소에 포함된 [**`add-wifi-card` 스킬**](../../.agents/skills/add-wifi-card/SKILL.md) 또는 오픈소스 [**`wifi-card-adapter` 에이전트**](../../.claude/agents/wifi-card-adapter.md)를 사용할 수 있습니다.

- **스킬**은 포팅 절차서입니다: 칩셋과 리비전을 식별하고 기존 백엔드 재사용 여부를 판단해 빌드·양방향 AirDrop·Windows Wi-Fi 복구까지 단계별로 안내합니다(구동 → [속도 최적화](../../.agents/skills/add-wifi-card/references/throughput.md) → 동시 모드 → 절전/스캔/반환 안정성, [원격 실기기 테스트 절차](../../.agents/skills/add-wifi-card/references/field-testing.md) 포함).
- **에이전트**는 이 스킬을 처음부터 끝까지 수행합니다: 하드웨어 ID나 issue를 읽고 수정 전 평가, 오프라인 검증을 거쳐 변경 요약과 테스트 절차를 제공합니다. 테스트 PC임을 명시적으로 확인하지 않으면 드라이버 설치나 라디오 실행을 하지 않습니다.

1. 저장소를 클론하고 코딩 어시스턴트에서 `nekodrop` 루트를 엽니다(스킬 기본 포함).

   ```powershell
   git clone https://github.com/zheznanohana/nekodrop.git
   cd nekodrop
   ```

2. **장치 관리자 → 네트워크 어댑터 → 속성 → 자세히 → 하드웨어 ID**에서 첫 번째 전체 ID를 복사하고 Windows 버전을 기록합니다([진단 보고서](../SUPPORT.md#reporting-a-problem-the-diagnostic-report)로도 수집 가능).
3. Claude Code에서 "use wifi-card-adapter to adapt my card" 또는 `/add-wifi-card`를 실행하고, Codex에서는 `$add-wifi-card`를 실행합니다. 기타 어시스턴트는 [`.agents/skills/add-wifi-card/SKILL.md`](../../.agents/skills/add-wifi-card/SKILL.md)를 참조하세요.
4. 직접 작업하기 어렵다면 [**New Wi-Fi card** 이슈 템플릿](../../../../issues/new?template=new_card.yml)으로 하드웨어 ID와 진단 보고서를 제출하세요.

> Use `add-wifi-card` to assess and adapt my Wi-Fi card. Its hardware ID is `<full hardware ID>` and my Windows version and build are `<version and build>`. First check whether an existing backend applies, with two-way AirDrop in On-Demand mode as the initial goal.

실제 지원 여부는 Windows 실기기 검증 결과에 따릅니다. 커뮤니티 포팅을 위해 카드를 직접 구매하는 경우 **[하드웨어 지원금 프로그램 및 수지 기록](../SPONSOR.md)** 에서 보조금을 신청할 수 있습니다.

## 설치 및 복구

> [!WARNING]
> **면책 조항:** nekodrop을 설치 및 사용하면 Wi-Fi 카드 드라이버와 시스템 네트워크 구성 요소를 교체하거나 제어하게 되므로 Wi-Fi 오류, 드라이버 충돌 또는 기타 시스템 문제가 발생할 수 있습니다. **설치 또는 업그레이드 전에 Windows 시스템 복원 지점을 만드는 것을 강력히 권장합니다**(시작 메뉴에서 "복원 지점 만들기" 검색 → 시스템 드라이브 보호 활성화 → "만들기" 클릭). 중요한 데이터도 미리 백업하세요. 본 소프트웨어는 어떠한 보증도 없이 "있는 그대로" 제공되며, 사용에 따른 위험과 손실은 사용자 본인이 부담합니다.

1. 요구 사항: **Windows 10 2004+ / Windows 11 x64**, 지원 Wi-Fi 카드, Bluetooth 활성화.
2. **[Releases](../../../../releases/latest)** 또는 공식 웹사이트 **[nekodrop.studiozhe.com](https://nekodrop.studiozhe.com/)**에서 `nekodrop-<version>-setup.exe`를 다운로드해 실행합니다. *(`v3.3+` 설치 파일은 약 **19 MB**이며, 첫 설치 시 내 카드의 Wi-Fi 펌웨어만 SHA-256 검증 후 내려받습니다. SignPath 코드 서명 적용(현재 테스트 인증서, [코드 서명 정책](../CODE-SIGNING.md)); Windows SmartScreen이 표시되면 **추가 정보 → 실행**을 클릭하세요. 자세한 내용은 [개인정보 안내](../PRIVACY.md) 참고)*
3. 시스템 트레이의 보라색 고양이 아이콘을 클릭해 **수신 허용**을 켜고, iPhone AirDrop을 **모든 사람(10분 동안)**으로 설정합니다(또는 Apple ID 로그인으로 **연락처만** 사용).
4. **OPPO Share**, **Xiaomi Share**, **Quick Share**, **Huawei Share**, **LocalSend**, **중계 규칙**을 쓰려면 **설정 → 공유 및 중계**에서 켜세요. (프리뷰 2.7.4부터 신규 설치는 AirDrop만 포함되므로 먼저 **설정 → 플러그인**에서 해당 모듈을 켜야 합니다. 업데이트 사용자는 기존 설정 유지)

**문제가 생겼을 때 원클릭 복구:** 시작 메뉴 → **nekodrop - restore Windows Wi-Fi**를 실행하면 즉시 기본 Windows 드라이버로 복구됩니다. 자세한 내용은 [문제 해결](../SUPPORT.md).

## 스크린샷

<table>
  <tr>
    <td align="center"><img src="../screenshots/gpui-home.png" width="295" alt="새로운 Rust + GPUI 메인 패널: 레이더, 드래그 앤 드롭 및 최근 기록"><br><sub>새 GPUI 홈: Fluent 배경, 레이더 & 드래그 전송</sub></td>
    <td align="center"><img src="../screenshots/gpui-settings.png" width="460" alt="새로운 Rust + GPUI 통합 사이드바 설정 창"><br><sub>통합 사이드바 확장: Mica 배경, 테마 색상 및 카드 모서리 실시간 조절</sub></td>
  </tr>
</table>

더 많은 스크린샷과 전체 기능 안내: [사용 가이드](../USAGE.md).

## 문서

| 문서 | 내용 |
|---|---|
| [사용 가이드](../USAGE.md) | 전체 기능, 설치 세부 사항, 동작 모드, Wi-Fi 보안, 연락처만, Android / LocalSend / 중계, 업데이트 및 제거 |
| [문제 해결](../SUPPORT.md) | 자주 발생하는 문제, 원클릭 복구, 마스킹된 진단 보고서 생성 |
| [카드 호환성](../COMPATIBILITY.md) · [카드 현황](../CARDS.md) | 전체 PCI ID, 펌웨어, 카드별 참고 사항, 새 카드 포팅 가이드 |
| [지원 파일 형식](../FILE-TYPES.md) | 파일/폴더 전송 규칙 및 제한 사항 |
| [아키텍처 개요](../ARCHITECTURE.md) · [동작 원리](../HOW-IT-WORKS.md) | Rust 아키텍처, 내부 구조, 진행 상황, 소스 빌드 |
| [크레딧](../CREDITS.md) | 기여자, 업스트림 코드 출처, 라이선스 |
| [하드웨어 지원금 프로그램 및 수지 기록](../SPONSOR.md) | Wi-Fi 카드 보조금 규칙, 신청 절차, 공개 수입/지출 로그 |
| [모듈 제작 가이드](../MODULE-GUIDE.md) · [모듈 명세](../PLUGINS.md) | 모듈 작성, 권한 및 설정, 플러그인 스토어 등록 |
| [개인정보 안내](../PRIVACY.md) | nekodrop의 네트워크 연결 대상 및 전송 데이터 |
| [변경 기록](../../CHANGELOG.md) | Stable 및 Preview 전체 릴리스 이력 |

## 커뮤니티

실기기 테스트 결과 공유 및 소통을 위한 nekodrop 사용자 QQ 그룹: **1137780084**

<p>
  <img src="../community/qq-group.jpg" width="240" alt="nekodrop QQ 그룹 QR 코드, 번호 1137780084">
</p>

커뮤니티 링크: [LINUX DO](https://linux.do/).

## 기여자

[@ZyphrZero](https://github.com/ZyphrZero) 님이 [AX201 SoF/HR2 변종](../AX201-SOF.md)에서 양방향 AirDrop, 채널 폭 및 Wi-Fi 모드를 실기기 검증했습니다.

[@BaiBaiAi](https://github.com/BaiBaiAi), [@XXD051030](https://github.com/XXD051030), [@GGBond-cer](https://github.com/GGBond-cer), [@DaiJiequn](https://github.com/DaiJiequn), [@sh17632](https://github.com/sh17632), [@YiHoooong](https://github.com/YiHoooong), [@Yanlyn](https://github.com/Yanlyn), [@lincoo2019](https://github.com/lincoo2019), [@CarzyBilly](https://github.com/CarzyBilly), [@Aobing-code](https://github.com/Aobing-code), [@Futaoj](https://github.com/Futaoj), [@Benson5650](https://github.com/Benson5650), [@FaithAluten](https://github.com/FaithAluten), [@CaoLiang114](https://github.com/CaoLiang114), [@LiGonghao3](https://github.com/LiGonghao3), [@Zhanyuanium](https://github.com/Zhanyuanium), [@fysdm](https://github.com/fysdm), [@xiaohei2333](https://github.com/xiaohei2333), [@dddd-zdf](https://github.com/dddd-zdf), [@xiaoyueRX](https://github.com/xiaoyueRX), [@GUOLTAI](https://github.com/GUOLTAI), [@leod86](https://github.com/leod86), [@jebhi](https://github.com/jebhi), [@imReker](https://github.com/imReker), [@mitang-tal](https://github.com/mitang-tal), [@Kaleidoscope-C](https://github.com/Kaleidoscope-C), [@Valtarean](https://github.com/Valtarean), [@projecthorizon993](https://github.com/projecthorizon993), [@luna-kaze](https://github.com/luna-kaze), [@charleszhang309](https://github.com/charleszhang309), [@RayrenSX](https://github.com/RayrenSX), [@konik-yt](https://github.com/konik-yt), [@mihomoQ](https://github.com/mihomoQ), [@eitelkeit0708](https://github.com/eitelkeit0708), [@cute-aaa](https://github.com/cute-aaa), [@Anira-Dev](https://github.com/Anira-Dev), [@zero1025](https://github.com/zero1025), [@Windyskr](https://github.com/Windyskr), [@Shigz007](https://github.com/Shigz007), [@puppywang](https://github.com/puppywang), [@yiming564](https://github.com/yiming564), [@Ptnan7](https://github.com/Ptnan7), [@pedestrian139](https://github.com/pedestrian139), [@nyako-cake](https://github.com/nyako-cake), [@J1mmyLau](https://github.com/J1mmyLau) 님과 로그·실기기 피드백을 보내주신 모든 분들께 감사드립니다. 자세한 내용은 [크레딧](../CREDITS.md#contributors).

UI 번역(중국어 번체, 일본어, 한국어, 프랑스어, 스페인어, 러시아어, 우크라이나어)은 [Crowdin](https://crowdin.com/project/nekodrop)에서 협업합니다. 새 문구는 AI가 먼저 채워 미승인 상태로 두므로 원어민의 검토와 개선을 환영합니다.

버그 제보는 [진단 보고서](../SUPPORT.md#reporting-a-problem-the-diagnostic-report)와 함께 [Issues](../../../../issues)에 올려주세요.

## 후원

후원금은 커뮤니티 기여자가 새 어댑터 포팅 및 실기기 검증을 위해 Wi-Fi 카드를 구매하는 비용을 보조하는 데 우선 사용됩니다. 규칙과 모든 수입/지출 내역은 **[하드웨어 지원금 프로그램 및 수지 기록](../SPONSOR.md)**에 공개됩니다.

<a href="https://buymeacoffee.com/nanohana"><img alt="Buy Me a Coffee" src="https://img.shields.io/badge/Buy%20Me%20a%20Coffee-nanohana-FFDD00?style=for-the-badge&logo=buymeacoffee&logoColor=black"></a>
<a href="https://afdian.com/a/nanohana"><img alt="Afdian" src="https://img.shields.io/badge/Afdian-nanohana-946ce6?style=for-the-badge"></a>

## 라이선스

**GPL-2.0** ([LICENSE](../../LICENSE)); 번들된 서드파티 구성 요소는 각 라이선스를 따릅니다([세부 정보](../CREDITS.md#license)).

### 면책 조항

- **독립 프로젝트 및 상표 고지**: nekodrop은 독립 오픈소스 프로젝트이며 Apple, Microsoft, Google, Huawei, Xiaomi, OPPO, vivo, Honor, Intel, MediaTek, Realtek 또는 기타 기기·칩셋 제조사와 제휴·후원·공식 승인 관계가 없습니다. AirDrop, iPhone, iPad, Mac은 Apple Inc.의 상표이며, Windows는 Microsoft Corporation, Intel은 Intel Corporation의 상표입니다. Quick Share, Huawei Share, Xiaomi Share, LocalSend 등 기타 명칭은 각 권리자에게 귀속되며 호환성 설명 목적으로만 표기됩니다.
- **상호운용성 및 법규 준수**: 본 프로젝트는 공개된 오픈소스 드라이버, 공개 프로토콜 자료 및 상호운용성 연구만을 기반으로 제작되었으며 비밀유지계약(NDA) 대상 비공개 코드나 내부 문서를 포함하지 않습니다. 사용자는 거주 지역의 전파법·네트워크 보안 관련 법령을 준수할 책임이 있습니다.
- **선택적 계정, 플러그인 및 배포 경로**: '연락처만' 등 선택적 로그인 기능은 사용자가 직접 활성화하여 로컬 기기에서 공식 서비스로 직접 연결하며, 본 프로젝트는 계정 자격 증명이나 전송 파일을 수집·저장·중계하지 않습니다. 서드파티 플러그인·테마 및 본 저장소의 공식 [GitHub Releases](https://github.com/zheznanohana/nekodrop/releases) 및 공식 웹사이트 [nekodrop.studiozhe.com](https://nekodrop.studiozhe.com/) 외부에서 배포된 모든 파일은 각 배포자의 책임이며 본 프로젝트와 무관합니다.
- **무보증**: nekodrop은 실행 중 사용자 모드 프록시를 통해 Wi-Fi 어댑터를 일시적으로 제어하는 실험적 소프트웨어이며, GPL-2.0에 따라 어떠한 보증도 없이 '있는 그대로(AS IS)' 제공됩니다. 사용으로 인한 네트워크 끊김, 시스템 오류, 데이터 손실 또는 호환성 문제의 책임은 사용자 본인에게 있습니다.

## Star 추이

<a href="https://star-history.com/#zheznanohana/nekodrop&Date">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/svg?repos=zheznanohana/nekodrop&type=Date&theme=dark" />
    <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/svg?repos=zheznanohana/nekodrop&type=Date" />
    <img alt="Star History Chart" src="https://api.star-history.com/svg?repos=zheznanohana/nekodrop&type=Date" />
  </picture>
</a>
