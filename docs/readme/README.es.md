<p align="center">
  <img src="../../app/assets/nekodrop.png" width="128" alt="nekodrop">
</p>

<h1 align="center">nekodrop</h1>

<p align="center"><a href="../wiki/MCP-en.md">MCP · v3.4.1 Preview</a></p>

<p align="center">
  <b>AirDrop nativo en Windows usando la tarjeta Wi-Fi integrada de tu portátil sin perder Internet —<br>además de OPPO Share, Xiaomi Share, Google Quick Share, Huawei Share, LocalSend y retransmisión inter-ecosistema por reglas.</b><br>
  Sin adaptador USB, sin desactivar Secure Boot, sin máquina virtual Linux y sin Mac.
</p>

<p align="center">
  <a href="../../README.md">简体中文</a> · <a href="README.zh-Hant.md">繁體中文</a> · <a href="README.en.md">English</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.fr.md">Français</a> · <b>Español</b> · <a href="README.ru.md">Русский</a> · <a href="README.uk.md">Українська</a>
</p>

<p align="center">
  <a href="https://nekodrop.studiozhe.com/">Sitio web</a> · <a href="../../../../releases/latest">Descargar</a> · <a href="../ARCHITECTURE.md">Arquitectura</a> · <a href="../COMPATIBILITY.md">Tarjetas compatibles</a> · <a href="#adaptar-tu-tarjeta-wi-fi">Adaptar tu tarjeta Wi-Fi</a> · <a href="../SPONSOR.md">Ayuda de hardware</a> · <a href="../../CHANGELOG.md">Cambios</a>
</p>

<p align="center">
  <a href="#comunidad"><img alt="QQ Group 1137780084" src="https://img.shields.io/badge/QQ%20Group-1137780084-12b7f5?logo=qq&logoColor=white"></a>
  <img alt="platform" src="../badges/platform.svg">
  <img alt="speed" src="../badges/speed.svg">
  <img alt="protocols" src="../badges/protocols.svg">
  <img alt="card" src="../badges/card.svg">
  <img alt="license" src="https://img.shields.io/badge/license-GPL--2.0-blue?logo=gnu&logoColor=white">
  <a href="#patrocinar"><img alt="Sponsor" src="https://img.shields.io/badge/Sponsor-Buy%20Me%20a%20Coffee%20%7C%20Afdian-946ce6?logo=githubsponsors&logoColor=white"></a>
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
> **Alerta de Virus / Malware**: Las **ÚNICAS** fuentes oficiales de descarga de NekoDrop son [GitHub Releases](https://github.com/zheznanohana/nekodrop/releases) y el sitio web oficial **[nekodrop.studiozhe.com](https://nekodrop.studiozhe.com/)**; **NO existe ningún otro sitio oficial ni espejo de terceros**. **`neko-drop.com` es un sitio falso malicioso que distribuye virus/troyanos** (su archivo `NekoDrop.v0.1.1.zip` de 67 MB engaña a los usuarios para omitir SmartScreen y otorgar permisos de administrador) — **¡NO descargues ni ejecutes NADA de ese sitio!**

<p align="center">
  <img src="../demo.gif" width="760" alt="Demostración en hardware real: iPhone y Windows 11 intercambiando AirDrop nativo con Intel AX201 integrada manteniendo el Wi-Fi conectado">
  <br>
  <sub>Hardware real: iPhone de serie (sin app) ↔ Windows 11 con Intel AX201 integrada, Wi-Fi en línea en todo momento.</sub>
</p>

## Una aplicación, seis protocolos de envío

| Ecosistema / Protocolo | Dispositivos compatibles | ¿Sin app en el móvil? | Notas |
|---|---|---|---|
| **Apple AirDrop** (AWDL nativo) | iPhone · iPad · Mac | ✅ Nativo | Aparece directamente en la hoja AirDrop de Apple; hasta **74,6 MB/s**; admite **Solo contactos** (inicio con Apple ID o importación de certificado Mac) e iOS / iPadOS 26.x |
| **OPPO Share** (experimental) | OPPO · OnePlus · realme | ✅ Nativo | Descubrimiento por radar BLE y transferencias rápidas bidireccionales en la misma LAN Wi-Fi, con escáner BLE de diagnóstico anonimizado (opcional) |
| **Xiaomi Share** (HyperOS / MIUI, experimental) | Xiaomi, Redmi, HyperOS / MIUI | ✅ Integrado | Inicia sesión una sola vez en tu cuenta Xiaomi mediante QR en NekoDrop. Después, Lyra / mDNS nativo permite enviar y recibir entre PC y móvil en la misma LAN sin QR por transferencia, ADB ni Xiaomi PC Manager. Probado en hardware: PC → móvil con Xiaomi 12S Ultra y 17 Pro Max; móvil → PC con Xiaomi 12S Ultra y 17 Pro Max. La recepción por QR se mantiene como alternativa para dispositivos antiguos |
| **Google Quick Share** (experimental) | Pixel · Samsung · otros Android con Quick Share integrado | ✅ Nativo | Bidireccional en la misma LAN; verifica el código en ambos dispositivos antes de aceptar. Configura el móvil en Todos; aún sin Wi-Fi Direct ni modo contactos (opcional; reporta tu modelo en [#128](../../../../issues/128)) |
| **Huawei Share** (experimental) | Teléfonos y tablets Huawei · HarmonyOS | ✅ Nativo | Bidireccional en la misma LAN; configura el teléfono en Todos para el primer envío. Basado en la implementación Huawei Share de [anDrop](https://github.com/TakeruF/androp) (GPL-3.0); aún sin probar en Windows con dispositivo Huawei (opcional) |
| **LocalSend** (v2, experimental) | Android · iOS · macOS · Windows · Linux | Requiere LocalSend | Alternativa universal en LAN con certificados TLS mutuos, compartiendo el mismo radar e interfaz que AirDrop (opcional) |
| **Retransmisión por reglas** (con diagrama de flujo) | Cualquier par AirDrop ⇄ OPPO Share ⇄ LocalSend | — | Convierte tu PC Windows en un puente local sin configuración: define reglas unidireccionales o bidireccionales por dispositivo; solo las fuentes autorizadas se aceptan y reenvían automáticamente (Quick Share y Huawei Share aún no incluidos) |

## Nuevo frontend nativo en Rust + GPUI (v3.4.0 estable)

Desde `v3.3.0`, nekodrop **deja atrás el antiguo cliente C# WPF y el runtime .NET** con una interfaz de escritorio reescrita desde cero en **Rust + GPUI**:

- **UI nativa acelerada por GPU — cero .NET, cero WebView2:** sin navegador embebido ni sobrecarga de .NET. Cliente, motores de protocolo y servicio del sistema corren íntegramente en Rust, con arranque más rápido y menor consumo de memoria.
- **Instalador 75 % más pequeño (~78 MB → 19 MB):** los motores principales y el servicio se unifican en un solo ejecutable `nekodrop-engine.exe`. El instalador ya no incluye todos los firmwares Wi-Fi: en la primera instalación descarga únicamente el de tu tarjeta con verificación SHA-256.
- **Materiales Windows Fluent y barra lateral unificada:** soporte nativo de **Mica / Mica Alt / Acrylic** (respetando transparencia y Alto Contraste), cambio instantáneo Sistema / Oscuro / Claro, ajuste en vivo del radio de tarjetas y paquetes de temas. Inicio y Ajustes comparten una ventana expandible fluida con vistas Radar / Lista / Cuadrícula y modo «Finder».
- **Notificaciones enriquecidas de Windows:** vistas previas para fotos, portadas de vídeo y títulos/miniaturas para enlaces de Bilibili (`b23.tv`) y YouTube, con acciones directas para aceptar, rechazar, abrir o copiar.

> La versión estable actual es **v3.4.0**. Instálala sobre la anterior para conservar ajustes, cuentas, historial y complementos. El cliente WPF sigue disponible en [v3.2.0](https://github.com/zheznanohana/nekodrop/releases/tag/v3.2.0).

## Características principales

- **Hasta 74,6 MB/s en transferencia directa:** el motor nativo AirDrop v3 en Rust transfirió un archivo de 846 MB a **74,6 MB/s** (~30 % más rápido). Velocidades verificadas: **53 MB/s** bidireccionales en Intel AX201 (0 pérdidas), **~48 MB/s** en MediaTek MT7922 y **25,8 MB/s** en recepción simultánea intercanal / **~32 MB/s** en envío A-MPDU en Intel BE200 Wi-Fi 7 ([pruebas](#velocidad)).
- **Wi-Fi activo + modo usuario puro sin controladores de kernel:** modo **concurrente** en Intel y MediaTek (MT7902 / MT7925 / MT7922 / MT7920) conservando tu dirección MAC original. Basado en proxy UMDF y 5 backends de radio C / C++ en modo usuario: **sin desactivar Secure Boot ni modo Test Signing**, y vuelta al Wi-Fi original de Windows en un clic.
- **Experiencia nativa en Windows:** menú contextual de primer nivel en Windows 11 (**Enviar con nekodrop**), ventana flotante en el borde de pantalla (arrastra archivos, URL o imágenes web a uno o varios dispositivos), pegar con `Ctrl+V` (archivos / capturas / texto), panel Compartir de Windows y clasificación automática por tipo de archivo.
- **Tienda modular de plugins + sandbox AppContainer:** todos los protocolos aparte de AirDrop se activan bajo demanda. Compatible con la [tienda oficial](https://github.com/zheznanohana/nekodrop-store) (índice firmado con ECDSA P-256) y extensiones `ui-bar` / `ui-menu`; los módulos de terceros se ejecutan aislados en un **AppContainer de Windows**. Interfaz en **9 idiomas** al instante.
- **Opciones avanzadas y mantenimiento sin esfuerzo:** modo opcional **Wi-Fi 6 (HE)** y aceleración de plano de datos en Intel (156–200 Mbps de bajada), actualizador automático Stable / Preview (espejos de GitHub + SHA-256) y watchdog del servicio.

## Arquitectura actual

`v3.3+` consolida toda la pila en **cliente Rust + GPUI → motor y servicio Rust unificados → radios C / C++ en modo usuario**:

| Capa | Componente | Función |
|---|---|---|
| **Frontend de escritorio** | `nekodrop.exe` (Rust + GPUI) | Renderizado GPU, materiales Fluent, vistas Radar / Lista / Cuadrícula / Finder, bandeja y notificaciones ricas |
| **Motor y servicio unificados** | `nekodrop-engine.exe` (Rust) | Binario único que ejecuta AirDrop, OPPO / Xiaomi Share, Quick Share, LocalSend y `NekoDropService` bajo demanda |
| **Procesos aislados** | `nekodrop-huaweishare.exe` · `nekodrop-plugin-host.exe` | Huawei Share compilado aparte (GPL-3.0); plugins de terceros aislados en AppContainer de Windows |
| **Capa de radio en modo usuario** | 5 backends C / C++ + proxy UMDF / WinUSB | Intel / MediaTek / Realtek (incl. Wi-Fi 7 y USB); firmware descargado por tarjeta en la instalación |

<sub>Nota: el antiguo cliente C# WPF en `app/` se conserva solo como referencia para `v3.2.x` y anteriores.</sub>

[![nekodrop · Arquitectura actual · Rust / C++](../architecture.svg)](../ARCHITECTURE.md)

[Arquitectura](../ARCHITECTURE.md) · [Cómo funciona](../HOW-IT-WORKS.md)

## Velocidad

**Motor AirDrop nativo Rust v3** (`v3.0.0+`): el mismo archivo de 846 MB al mismo iPhone pasó de 57,3 MB/s a **74,6 MB/s** (~30 % más rápido; otra prueba: 68,8 MB/s).

| Tarjeta / Escenario | Velocidad medida | Notas |
|---|---|---|
| **Intel AX201** (HE80 + MTU 1500) | Envío **53,00 MB/s** · Recepción **53,28 MB/s** | 846 MB en ~16 s, 99,85 % Block Ack, 0 pérdidas |
| **Intel AX211** (tras corrección A-MPDU) | Envío **20–58 MB/s** | Pruebas de la comunidad (antes 0,3–4 MB/s, [#133](../../../../pull/133)) |
| **MediaTek MT7922 / RZ616** | **~48 MB/s** | INFRA_AP HE80 + 256-token TX_FREE + A-MSDU ([#387](../../../../pull/387)) |
| **Realtek RTL8852BE** (bajo demanda) | **32–40 MB/s** bidireccional | Verificado en un PC ([#350](../../../../pull/350)) |
| **Intel BE200** (Wi-Fi 7) | Envío **~32 MB/s** · Recepción simultánea **25,8 MB/s** | Wi-Fi estable en todo momento ([#439](../../../../pull/439), [#528](../../../../pull/528)) |
| **Realtek RTL8922AE** (Wi-Fi 7, bajo demanda) | **22–33 MB/s** | Con Block Ack ([#256](../../../../pull/256)) |
| **Intel BE211** (Wi-Fi 7, Panther Lake) | Envío pico **24,6 MB/s** · Recepción **23,8 MB/s** | 18+ MB/s sostenidos ([#477](../../../../pull/477)) |
| **Realtek RTL8852CE** / **MT7902** | **~24,5 MB/s** / **~15 MB/s** | RTL8852CE bajo demanda; MT7902 RX A-MPDU bidireccional |
| **Descarga Wi-Fi simultánea Intel** | **156–200 Mbps** | Con aceleración de plano de datos (RX BA 64 slots + doble TAP) |

Metodología: [docs/TESTING.md](../TESTING.md).

## Tarjetas Wi-Fi compatibles

Usa la tarjeta PCIe / CNVi integrada en tu portátil o PC — sin adaptador USB externo. Las tarjetas se clasifican en cinco niveles según pruebas reales:

| Nivel | Criterios |
|---|---|
| <img src="../badges/tier-diamond.png" alt="Diamond" height="24"> | Wi-Fi simultáneo + AirDrop bidireccional estable con **≥ 20 MB/s en ambos sentidos** (con registros) |
| <img src="../badges/tier-platinum.png" alt="Platinum" height="24"> | Wi-Fi simultáneo + AirDrop bidireccional estable y devolución limpia del Wi-Fi a Windows |
| <img src="../badges/tier-gold.png" alt="Gold" height="24"> | AirDrop bidireccional estable en modo Bajo demanda y devolución limpia del Wi-Fi a Windows |
| <img src="../badges/tier-silver.png" alt="Silver" height="24"> | AirDrop bidireccional verificado en hardware real, con limitaciones conocidas o prueba inicial en un solo equipo |
| <img src="../badges/tier-bronze.png" alt="Bronze" height="24"> | Controlador compilado o firmware / DMA verificado, aún sin prueba completa con dispositivos Apple |
| <img src="../badges/tier-unsupported.png" alt="Unsupported" height="24"> | Sin firmware upstream ni ruta abierta en modo usuario |

| Fabricante | Backend | Tarjetas | Modos | Nivel |
|---|---|---|---|---|
| **Intel** | `iwxradio` | AX201 (Qu/QuZ CNVi estándar, ej. `43F0`) · AX211 (estándar) | Wi-Fi simultáneo / Bajo demanda | <img src="../badges/tier-diamond.png" alt="Diamond" height="24"> |
| **Intel** | `iwxradio` | AX200 · AX210 · AX203 (Arrow Lake) · AX411 / Killer AX1690 · 9560 · 9462 | Wi-Fi simultáneo / Bajo demanda | <img src="../badges/tier-platinum.png" alt="Platinum" height="24"> |
| **Intel** | `iwxradio` | Variante poco común AX201 SoF/HR2 ([notas](../AX201-SOF.md), `7AF0` + `SUBSYS_00748086`) | Wi-Fi simultáneo / Bajo demanda | <img src="../badges/tier-silver.png" alt="Silver" height="24"><br><sub>20 MHz automático en el canal 149</sub> |
| **Intel** | `iwxradio` | AX211 (Meteor Lake CNVi, `8086:7E40`, Ma) | Wi-Fi simultáneo / Bajo demanda | <img src="../badges/tier-silver.png" alt="Silver" height="24"><br><sub>Prueba en una unidad, lento fuera de ch 149</sub> |
| **Intel** | `iwxradio` | BE201 (Wi-Fi 7, CNVi, `8086:A840`) | Simultáneo (exp.) / Bajo demanda | <img src="../badges/tier-silver.png" alt="Silver" height="24"><br><sub>RX simultáneo se bloquea, reinicio de FW</sub> |
| **Intel** | `iwxradio` | BE200 (Wi-Fi 7, MLD, `8086:272B`) | Simultáneo (experimental) / Bajo demanda | <img src="../badges/tier-silver.png" alt="Silver" height="24"><br><sub>Recepción simultánea entre canales de hasta 25,8 MB/s sin cortar el Wi-Fi; envío A-MPDU ~32 MB/s</sub> |
| **Intel** | `iwxradio` | AX211 (Panther Lake, Sc CNVi, `8086:E440` subsistema `0094`, radio GF) | Simultáneo / Bajo demanda | <img src="../badges/tier-silver.png" alt="Silver" height="24"><br><sub>Ambos sentidos en un equipo; sin medición de velocidad aún</sub> |
| **Intel** | `iwxradio` | BE211 (Wi-Fi 7, Panther Lake, Sc CNVi, `8086:E440`, radio WH) | Simultáneo (experimental) / Bajo demanda | <img src="../badges/tier-silver.png" alt="Silver" height="24"><br><sub>Envío de hasta 24,6 MB/s, más de 18 MB/s sostenidos; recepción 23,8 MB/s</sub> |
| **MediaTek / AMD** | `mtradio` | MT7925 / AMD RZ717 | Wi-Fi simultáneo 5 GHz / Bajo demanda | <img src="../badges/tier-diamond.png" alt="Diamond" height="24"> |
| **MediaTek / AMD** | `mtradio` | MT7902 | Wi-Fi simultáneo 5 GHz / Bajo demanda | <img src="../badges/tier-platinum.png" alt="Platinum" height="24"> |
| **MediaTek / AMD** | `mtradio` | MT7927 / AMD RZ738 (`14C3:7927` / `6639` / `0738`, Wi-Fi 7) | Bajo demanda | <img src="../badges/tier-silver.png" alt="Silver" height="24"><br><sub>Experimental, probado en una tarjeta</sub> |
| **MediaTek / AMD** | `mtkradio` | MT7922 / AMD RZ616 | Wi-Fi simultáneo 5 GHz / Bajo demanda | <img src="../badges/tier-diamond.png" alt="Diamond" height="24"> |
| **MediaTek / AMD** | `mtkradio` | MT7921 / AMD RZ608 | Bajo demanda | <img src="../badges/tier-silver.png" alt="Silver" height="24"><br><sub>Bidireccional; envía a ~0,5 MB/s</sub> |
| **MediaTek** | `mtkradio` | MT7920 (`14C3:7920`) | Bajo demanda | <img src="../badges/tier-silver.png" alt="Silver" height="24"><br><sub>Experimental; probado en ambos sentidos en un equipo</sub> |
| **Realtek** | `devourer` | RTL8852CE | Bajo demanda | <img src="../badges/tier-gold.png" alt="Gold" height="24"> |
| **Realtek** | `rtw89radio` | [RTL8922AE (`10EC:8922`, Wi-Fi 7)](../RTL8922AE.md) | Solo bajo demanda | <img src="../badges/tier-gold.png" alt="Gold" height="24"><br><sub>Medido 22–33 MB/s</sub> |
| **Realtek** | `devourer` | RTL8852BE (`10EC:B852` / `B85B`) | Bajo demanda | <img src="../badges/tier-silver.png" alt="Silver" height="24"><br><sub>Probado en un PC, 32–40 MB/s en ambos sentidos</sub> |
| **Realtek** | `devourer` | RTL8822CE (`10EC:C822`) | Bajo demanda | <img src="../badges/tier-silver.png" alt="Silver" height="24"><br><sub>Probado en un PC en ambos sentidos; aún sin agregación de tramas</sub> |
| Otras | — | Qualcomm, Broadcom, Intel BE211 en Lunar Lake (`8086:A840`), Intel 9260 / 9560 antiguos (8.ª–9.ª gen.), USB | — | <img src="../badges/tier-unsupported.png" alt="Unsupported" height="24"> |

> **Ascenso y descenso:** Cualquier tarjeta sube de nivel (Bronze → Silver → Gold → Platinum → Diamond) al verificarse con informes de diagnóstico y pruebas de velocidad reales; las regresiones graves sin mantenimiento pueden bajarla de nivel.
> Las tarjetas no listadas no admiten AWDL. Lista completa de PCI IDs y guía de portado: **[Compatibilidad](../COMPATIBILITY.md)** · **[Estado y portado](../CARDS.md)**.

## Adaptar tu tarjeta Wi-Fi

Si tu adaptador no aparece en la lista, utiliza la [**skill `add-wifi-card`**](../../.agents/skills/add-wifi-card/SKILL.md) incluida en el repositorio o delega el trabajo al [**agente open-source `wifi-card-adapter`**](../../.claude/agents/wifi-card-adapter.md).

- La **skill** define el método paso a paso: identificar chip y revisión, evaluar si aplica un backend existente, compilar y validar AirDrop bidireccional y la restauración de Windows Wi-Fi (arranque → [rendimiento Block Ack / A-MPDU](../../.agents/skills/add-wifi-card/references/throughput.md) → modo simultáneo → estabilidad en suspensión/escaneo/devolución, más [flujo de pruebas remotas](../../.agents/skills/add-wifi-card/references/field-testing.md)).
- El **agente** ejecuta la skill de principio a fin: lee el ID de hardware o el issue, evalúa antes de editar, pasa las pruebas offline y entrega un resumen con instrucciones de prueba. Nunca instala controladores ni inicia la radio sin tu confirmación explícita.

1. Clona el repositorio y abre su raíz en tu asistente de programación (la skill ya viene incluida).

   ```powershell
   git clone https://github.com/zheznanohana/nekodrop.git
   cd nekodrop
   ```

2. Copia el primer ID de hardware completo en **Administrador de dispositivos → Adaptadores de red → Propiedades → Detalles → Id. de hardware** y anota tu versión de Windows (o usa el [informe de diagnóstico](../SUPPORT.md#reporting-a-problem-the-diagnostic-report)).
3. En Claude Code escribe «use wifi-card-adapter to adapt my card» o ejecuta `/add-wifi-card`; en Codex ejecuta `$add-wifi-card`. En otros asistentes señala [`.agents/skills/add-wifi-card/SKILL.md`](../../.agents/skills/add-wifi-card/SKILL.md).
4. ¿Prefieres no hacerlo tú mismo? Abre un issue con la plantilla [**New Wi-Fi card**](../../../../issues/new?template=new_card.yml) adjuntando el ID de hardware y un informe de diagnóstico.

> Use `add-wifi-card` to assess and adapt my Wi-Fi card. Its hardware ID is `<full hardware ID>` and my Windows version and build are `<version and build>`. First check whether an existing backend applies, with two-way AirDrop in On-Demand mode as the initial goal.

La compatibilidad real depende de las pruebas en Windows. Si planeas comprar una tarjeta para adaptarla para la comunidad, revisa el **[Programa de ayuda de hardware y registro público](../SPONSOR.md)**.

## Instalación y restauración

> [!WARNING]
> **Aviso legal:** Instalar o usar nekodrop reemplaza o toma el control del controlador de tu tarjeta Wi-Fi y de componentes de red del sistema, lo que conlleva riesgo de fallos de Wi-Fi, conflictos de controladores u otros problemas del sistema. **Se recomienda encarecidamente crear un punto de restauración de Windows antes de instalar o actualizar** (menú Inicio → «Crear un punto de restauración» → activar la protección en la unidad del sistema → «Crear») y respaldar tus datos importantes. Este software se proporciona «tal cual», sin garantía de ningún tipo; lo usas bajo tu propia responsabilidad.

1. Requisitos: **Windows 10 2004+ / Windows 11 x64**, tarjeta Wi-Fi compatible y Bluetooth activado.
2. Descarga `nekodrop-<version>-setup.exe` desde **[Releases](../../../../releases/latest)** o desde el sitio oficial **[nekodrop.studiozhe.com](https://nekodrop.studiozhe.com/)** y ejecútalo. *(El instalador `v3.3+` pesa solo **~19 MB** y descarga únicamente el firmware Wi-Fi de tu tarjeta con verificación SHA-256 en la primera instalación. Firmado con SignPath — actualmente certificado de prueba, ver [Política de firma](../CODE-SIGNING.md); si aparece Windows SmartScreen, haz clic en **Más información → Ejecutar de todas formas**. Ver [Privacidad](../PRIVACY.md).)*
3. Haz clic en el gato morado de la bandeja del sistema y activa **Permitir recepción**. En tu iPhone pon AirDrop en **Todos durante 10 minutos** (o inicia sesión con Apple ID para **Solo contactos**).
4. Para activar **OPPO Share**, **Xiaomi Share**, **Quick Share**, **Huawei Share**, **LocalSend** o **Reglas de retransmisión**, abre **Ajustes → Compartir y retransmisión**. (Desde la preview 2.7.4 una instalación limpia solo trae AirDrop: activa antes el módulo en **Ajustes → Plugins**; las actualizaciones conservan lo que ya tenías.)

**¿Algo falló?** Menú Inicio → **nekodrop - restore Windows Wi-Fi** devuelve la tarjeta Wi-Fi a Windows de inmediato. Más ayuda: [Solución de problemas](../SUPPORT.md).

## Capturas de pantalla

<table>
  <tr>
    <td align="center"><img src="../screenshots/gpui-home.png" width="295" alt="Nuevo panel principal Rust + GPUI: radar, arrastrar y soltar e historial"><br><sub>Nuevo inicio GPUI: fondo Fluent, radar y arrastrar para enviar</sub></td>
    <td align="center"><img src="../screenshots/gpui-settings.png" width="460" alt="Nueva ventana unificada de ajustes Rust + GPUI"><br><sub>Barra lateral unificada: fondo Mica, colores de acento y radio en vivo</sub></td>
  </tr>
</table>

Más capturas y guía completa: [Cómo usar nekodrop](../USAGE.md).

## Documentación

| Documento | Contenido |
|---|---|
| [Cómo usar nekodrop](../USAGE.md) | Funciones, instalación, modos, seguridad Wi-Fi, Solo contactos, Android / LocalSend / Retransmisión, actualizaciones y desinstalación |
| [Solución de problemas](../SUPPORT.md) | Errores frecuentes, restauración en un clic y generación de informe de diagnóstico anonimizado |
| [Compatibilidad de tarjetas](../COMPATIBILITY.md) · [Estado](../CARDS.md) | PCI IDs completos, firmwares, notas por tarjeta y guía de portado |
| [Tipos de archivo admitidos](../FILE-TYPES.md) | Reglas y límites al enviar archivos y carpetas |
| [Arquitectura](../ARCHITECTURE.md) · [Cómo funciona](../HOW-IT-WORKS.md) | Arquitectura actual en Rust, detalles internos, estado y compilación desde fuente |
| [Créditos](../CREDITS.md) | Colaboradores, código fuente de terceros y licencias |
| [Programa de ayuda de hardware y registro](../SPONSOR.md) | Reglas de subvención de tarjetas Wi-Fi, flujo de solicitud y registro público |
| [Guía de módulos](../MODULE-GUIDE.md) · [Referencia de módulos](../PLUGINS.md) | Cómo crear un módulo, permisos y ajustes, publicación en la tienda |
| [Privacidad](../PRIVACY.md) | A dónde se conecta nekodrop y qué datos envía |
| [Registro de cambios](../../CHANGELOG.md) | Historial completo de versiones Stable y Preview |

## Comunidad

Únete al grupo QQ de usuarios de nekodrop para conversar y compartir registros de pruebas reales: **1137780084**

<p>
  <img src="../community/qq-group.jpg" width="240" alt="Código QR del grupo QQ de nekodrop, número 1137780084">
</p>

Enlace comunitario: [LINUX DO](https://linux.do/).

## Colaboradores

[@ZyphrZero](https://github.com/ZyphrZero) probó AirDrop bidireccional, anchos de canal y modos Wi-Fi en la [variante AX201 SoF/HR2](../AX201-SOF.md).

Gracias a [@BaiBaiAi](https://github.com/BaiBaiAi), [@XXD051030](https://github.com/XXD051030), [@GGBond-cer](https://github.com/GGBond-cer), [@DaiJiequn](https://github.com/DaiJiequn), [@sh17632](https://github.com/sh17632), [@YiHoooong](https://github.com/YiHoooong), [@Yanlyn](https://github.com/Yanlyn), [@lincoo2019](https://github.com/lincoo2019), [@CarzyBilly](https://github.com/CarzyBilly), [@Aobing-code](https://github.com/Aobing-code), [@Futaoj](https://github.com/Futaoj), [@Benson5650](https://github.com/Benson5650), [@FaithAluten](https://github.com/FaithAluten), [@CaoLiang114](https://github.com/CaoLiang114), [@LiGonghao3](https://github.com/LiGonghao3), [@Zhanyuanium](https://github.com/Zhanyuanium), [@fysdm](https://github.com/fysdm), [@xiaohei2333](https://github.com/xiaohei2333), [@dddd-zdf](https://github.com/dddd-zdf), [@xiaoyueRX](https://github.com/xiaoyueRX), [@GUOLTAI](https://github.com/GUOLTAI), [@leod86](https://github.com/leod86), [@jebhi](https://github.com/jebhi), [@imReker](https://github.com/imReker), [@mitang-tal](https://github.com/mitang-tal), [@Kaleidoscope-C](https://github.com/Kaleidoscope-C), [@Valtarean](https://github.com/Valtarean), [@projecthorizon993](https://github.com/projecthorizon993), [@luna-kaze](https://github.com/luna-kaze), [@charleszhang309](https://github.com/charleszhang309), [@RayrenSX](https://github.com/RayrenSX), [@konik-yt](https://github.com/konik-yt), [@mihomoQ](https://github.com/mihomoQ), [@eitelkeit0708](https://github.com/eitelkeit0708), [@cute-aaa](https://github.com/cute-aaa), [@Anira-Dev](https://github.com/Anira-Dev), [@zero1025](https://github.com/zero1025), [@Windyskr](https://github.com/Windyskr), [@Shigz007](https://github.com/Shigz007), [@puppywang](https://github.com/puppywang), [@yiming564](https://github.com/yiming564), [@Ptnan7](https://github.com/Ptnan7), [@pedestrian139](https://github.com/pedestrian139), [@nyako-cake](https://github.com/nyako-cake), [@J1mmyLau](https://github.com/J1mmyLau) y a todos los que enviaron registros y pruebas. Ver [Créditos](../CREDITS.md#contributors).

Las traducciones de la interfaz (chino tradicional, japonés, coreano, francés, español, ruso y ucraniano) se gestionan en [Crowdin](https://crowdin.com/project/nekodrop). Las cadenas nuevas se completan primero con IA sin aprobar; agradecemos a los hablantes nativos que las revisen y mejoren desde el navegador.

Se agradecen los reportes de errores con un [informe de diagnóstico](../SUPPORT.md#reporting-a-problem-the-diagnostic-report) en [Issues](../../../../issues).

## Patrocinar

Las donaciones se destinan prioritariamente a subvencionar la compra de tarjetas Wi-Fi para colaboradores comunitarios que adapten y prueben nuevos adaptadores en hardware real. Consulta las reglas y el registro público en **[Programa de ayuda de hardware y registro público](../SPONSOR.md)**.

<a href="https://buymeacoffee.com/nanohana"><img alt="Buy Me a Coffee" src="https://img.shields.io/badge/Buy%20Me%20a%20Coffee-nanohana-FFDD00?style=for-the-badge&logo=buymeacoffee&logoColor=black"></a>
<a href="https://afdian.com/a/nanohana"><img alt="Afdian" src="https://img.shields.io/badge/Afdian-nanohana-946ce6?style=for-the-badge"></a>

## Licencia

**GPL-2.0** ([LICENSE](../../LICENSE)); los componentes de terceros incluidos mantienen sus propias licencias ([detalles](../CREDITS.md#license)).

### Aviso legal y descargo de responsabilidad

- **Proyecto independiente y marcas comerciales**: nekodrop es un proyecto open-source independiente, sin afiliación ni respaldo de Apple, Microsoft, Google, Huawei, Xiaomi, OPPO, vivo, Honor, Intel, MediaTek, Realtek ni ningún fabricante de dispositivos o chips. AirDrop, iPhone, iPad y Mac son marcas de Apple Inc.; Windows es marca de Microsoft Corporation; Intel es marca de Intel Corporation; Quick Share, Huawei Share, Xiaomi Share, LocalSend y demás nombres pertenecen a sus respectivos propietarios y se citan únicamente con fines descriptivos de compatibilidad.
- **Interoperabilidad y cumplimiento**: Este proyecto se basa exclusivamente en controladores open-source públicos, documentación pública e investigación de interoperabilidad, sin código ni documentación confidencial sujeta a NDA. Los usuarios son responsables de cumplir la normativa local de radiofrecuencia y ciberseguridad.
- **Cuentas opcionales, plugins y distribución**: Las funciones de inicio de sesión opcionales (como «Solo contactos») se activan voluntariamente en conexión local directa; este proyecto no recopila, almacena ni retransmite credenciales ni archivos. Los plugins de terceros, temas y cualquier binario distribuido fuera de los [GitHub Releases](https://github.com/zheznanohana/nekodrop/releases) oficiales o del sitio web oficial [nekodrop.studiozhe.com](https://nekodrop.studiozhe.com/) son responsabilidad exclusiva de sus autores y ajenos a este proyecto.
- **Sin garantía**: nekodrop toma temporalmente el control del adaptador Wi-Fi mediante un proxy en modo usuario. Es software experimental proporcionado «tal cual» (AS IS) bajo GPL-2.0, sin garantía de ningún tipo; el usuario asume todos los riesgos de cortes de red, inestabilidad del sistema o pérdida de datos.

## Historial de estrellas

<a href="https://star-history.com/#zheznanohana/nekodrop&Date">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/svg?repos=zheznanohana/nekodrop&type=Date&theme=dark" />
    <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/svg?repos=zheznanohana/nekodrop&type=Date" />
    <img alt="Star History Chart" src="https://api.star-history.com/svg?repos=zheznanohana/nekodrop&type=Date" />
  </picture>
</a>
