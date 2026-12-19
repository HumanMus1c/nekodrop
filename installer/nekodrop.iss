; nekodrop setup (Inno Setup 6). Built by scripts\build-installer.ps1 from build\stage.
; One exe installs everything: the client and service (self-contained, no .NET
; needed), the user-mode radios, awdld + Wintun, the native Rust AirDrop engine
; (nekodrop-airdrop.exe), native Rust protocol workers, the register-proxy
; driver, TAP-Windows, firewall rules and the service.
#define AppVersion "3.5.4"

[Setup]
AppId={{6C1F2E7A-4B8E-4E57-9C61-5E2B1D0A9F31}
AppName=nekodrop
AppVersion={#AppVersion}
AppPublisher=nekodrop project
DefaultDirName={autopf}\nekodrop
DisableProgramGroupPage=yes
PrivilegesRequired=admin
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0.19041
#ifdef WpfRollback
OutputBaseFilename=rollback-wpf-{#AppVersion}-setup
#else
OutputBaseFilename=nekodrop-{#AppVersion}-setup
#endif
OutputDir=..\build
SolidCompression=yes
WizardStyle=modern
SetupIconFile=../app/assets/nekodrop.ico
UninstallDisplayIcon={app}\nekodrop.exe
CloseApplications=yes
; [Run] starts the new version in the chosen mode; do not let Setup restart
; the old copy separately (it would not know the chosen mode).
RestartApplications=no

[Languages]
Name: "zh"; MessagesFile: "ChineseSimplified.isl"
Name: "en"; MessagesFile: "compiler:Default.isl"
Name: "zht"; MessagesFile: "ChineseTraditional.isl"
Name: "fr"; MessagesFile: "compiler:Languages\French.isl"
Name: "es"; MessagesFile: "compiler:Languages\Spanish.isl"
Name: "ko"; MessagesFile: "compiler:Languages\Korean.isl"
Name: "ja"; MessagesFile: "compiler:Languages\Japanese.isl"
Name: "ru"; MessagesFile: "compiler:Languages\Russian.isl"
Name: "uk"; MessagesFile: "compiler:Languages\Ukrainian.isl"

[CustomMessages]
Mcp=AI assistant (MCP)
zh.Mcp=AI 助手 (MCP)
zht.Mcp=AI 助手 (MCP)
ServiceDisabled=nekodrop was updated. AirDrop is paused because its Windows service is disabled.%n%nTo use it again, set nekodrop AirDrop to Automatic and start it in Windows Services.
zh.ServiceDisabled=nekodrop 已更新。Windows 服务仍处于禁用状态，AirDrop 暂停使用。%n%n如需恢复，请在 Windows「服务」中把 nekodrop AirDrop 的启动类型改为「自动」并启动。
zht.ServiceDisabled=nekodrop 已更新。Windows 服務仍處於停用狀態，AirDrop 暫停使用。%n%n如需恢復，請在 Windows「服務」中把 nekodrop AirDrop 的啟動類型改為「自動」並啟動。
zh.Installing=正在安装驱动、TAP 网卡、防火墙规则和 nekodrop 服务（约需 1 分钟）…
en.Installing=Installing the driver, TAP adapter, firewall rules and the nekodrop service (about a minute)…
zh.Failed=nekodrop 的系统组件没有装好：%n%n%1%n%n完整日志：%2
en.Failed=nekodrop's system parts did not install:%n%n%1%n%nFull log: %2
zh.StartNow=启动 nekodrop
en.StartNow=Start nekodrop
zh.Desktop=创建桌面快捷方式
en.Desktop=Create a desktop shortcut
zh.ClashEgress=TUN 模式下自动选择 Clash 出站网卡（需要时启用）
en.ClashEgress=Follow nekodrop Wi-Fi in Clash clients (optional for TUN)
zht.Installing=正在安裝驅動程式、TAP 網路介面、防火牆規則及 nekodrop 服務（約需 1 分鐘）…
zht.Failed=無法安裝 nekodrop 的系統元件：%n%n%1%n%n完整記錄：%2
zht.StartNow=啟動 nekodrop
zht.Desktop=建立桌面捷徑
zht.ClashEgress=TUN 模式下自動選擇 Clash 出站網路介面（需要時啟用）
fr.Installing=Installation du pilote, de l’adaptateur TAP, des règles du pare-feu et du service nekodrop (environ une minute)…
fr.Failed=Impossible d’installer les composants système de nekodrop :%n%n%1%n%nJournal complet : %2
fr.StartNow=Lancer nekodrop
fr.Desktop=Créer un raccourci sur le bureau
fr.ClashEgress=Suivre le Wi-Fi de nekodrop dans Clash (option pour TUN)
es.Installing=Instalando el controlador, el adaptador TAP, las reglas del firewall y el servicio de nekodrop (aprox. un minuto)…
es.Failed=No se pudieron instalar los componentes del sistema de nekodrop:%n%n%1%n%nRegistro completo: %2
es.StartNow=Iniciar nekodrop
es.Desktop=Crear un acceso directo en el escritorio
es.ClashEgress=Seguir el Wi-Fi de nekodrop en Clash (opcional para TUN)
ko.Installing=드라이버, TAP 어댑터, 방화벽 규칙 및 nekodrop 서비스를 설치하는 중입니다(약 1분 소요)…
ko.Failed=nekodrop 시스템 구성 요소를 설치하지 못했습니다.%n%n%1%n%n전체 로그: %2
ko.StartNow=nekodrop 실행
ko.Desktop=바탕 화면 바로 가기 만들기
ko.ClashEgress=Clash에서 nekodrop Wi-Fi 자동 선택 (TUN 사용 시 선택 사항)
ja.Installing=ドライバー、TAP アダプター、ファイアウォール規則、nekodrop サービスをインストールしています（約 1 分）…
ja.Failed=nekodrop のシステムコンポーネントをインストールできませんでした。%n%n%1%n%n完全なログ：%2
ja.StartNow=nekodrop を起動
ja.Desktop=デスクトップにショートカットを作成
ja.ClashEgress=Clash で nekodrop の Wi-Fi に追従（TUN 利用時のオプション）
ru.Installing=Установка драйвера, адаптера TAP, правил брандмауэра и службы nekodrop (около минуты)…
ru.Failed=Не удалось установить системные компоненты nekodrop:%n%n%1%n%nПолный журнал: %2
ru.StartNow=Запустить nekodrop
ru.Desktop=Создать ярлык на рабочем столе
ru.ClashEgress=Следовать за Wi-Fi nekodrop в клиентах Clash (для режима TUN)
ru.ServiceDisabled=nekodrop обновлён. AirDrop приостановлен, потому что его служба Windows отключена.%n%nЧтобы снова пользоваться им, выберите для службы nekodrop AirDrop тип запуска «Автоматически» и запустите её в «Службах» Windows.
uk.Installing=Встановлення драйвера, адаптера TAP, правил брандмауера та служби nekodrop (близько хвилини)…
uk.Failed=Не вдалося встановити системні компоненти nekodrop:%n%n%1%n%nПовний журнал: %2
uk.StartNow=Запустити nekodrop
uk.Desktop=Створити ярлик на робочому столі
uk.ClashEgress=Стежити за Wi-Fi nekodrop у клієнтах Clash (для режиму TUN)
uk.ServiceDisabled=nekodrop оновлено. AirDrop призупинено, бо його службу Windows вимкнено.%n%nЩоб знову користуватися ним, установіть для служби nekodrop AirDrop тип запуску «Автоматично» і запустіть її в «Службах» Windows.

[Tasks]
#ifndef WpfRollback
Name: "mcp"; Description: "{cm:Mcp}"
#endif
Name: "desktop"; Description: "{cm:Desktop}"

[Files]
#ifdef WpfRollback
Source: "..\build\stage-wpf\*"; DestDir: "{tmp}\nekodrop-stage"; Flags: recursesubdirs ignoreversion deleteafterinstall
#else
Source: "..\build\stage\nekodrop-mcp.exe"; DestDir: "{tmp}\nekodrop-stage"; Tasks: mcp; Flags: ignoreversion deleteafterinstall
Source: "..\build\stage\*"; Excludes: "nekodrop-mcp.exe"; DestDir: "{tmp}\nekodrop-stage"; Flags: recursesubdirs ignoreversion deleteafterinstall
#endif

[Icons]
; The AppUserModelID lets Windows show nekodrop's notifications under its own name.
; All Start menu entries live in one nekodrop folder (#326).
Name: "{autoprograms}\nekodrop\nekodrop"; Filename: "{app}\nekodrop.exe"; AppUserModelID: "nekodrop.app"
Name: "{autodesktop}\nekodrop"; Filename: "{app}\nekodrop.exe"; AppUserModelID: "nekodrop.app"; Tasks: desktop
; One-click rollback: gives the Wi-Fi card back to Intel's driver (restore.ps1).
Name: "{autoprograms}\nekodrop\nekodrop - restore Windows Wi-Fi"; Filename: "{app}\restore.cmd"; IconFilename: "{sys}\netshell.dll"; IconIndex: 0
; Diagnostic report for bug reports: logs and system details, redacted (report.ps1).
Name: "{autoprograms}\nekodrop\nekodrop - diagnostic report"; Filename: "{app}\report.cmd"; IconFilename: "{sys}\imageres.dll"; IconIndex: 76

[InstallDelete]
; Versions before 2.7.7 put the shortcuts straight into Programs.
Type: files; Name: "{autoprograms}\nekodrop.lnk"
Type: files; Name: "{autoprograms}\nekodrop - restore Windows Wi-Fi.lnk"
Type: files; Name: "{autoprograms}\nekodrop - diagnostic report.lnk"
; 2.5 and 2.6 also put these two there (#481); the plugin store replaced them.
Type: files; Name: "{autoprograms}\nekodrop - enable Clash TUN switching.lnk"
Type: files; Name: "{autoprograms}\nekodrop - disable Clash TUN switching.lnk"

[Run]
; Started as the signed-in user: the first start registers the Explorer
; "用 nekodrop 发送" menu, Send To and the notification protocol for that user.
Filename: "{app}\nekodrop.exe"; Parameters: "{code:GetClientParameters}"; Description: "{cm:StartNow}"; Flags: postinstall nowait skipifsilent runasoriginaluser; Check: ShouldLaunchClient

[UninstallRun]
Filename: "{app}\nekodrop-flclash-link.exe"; Parameters: "--disable"; Flags: waituntilterminated skipifdoesntexist runhidden; RunOnceId: "nekodrop-clashegress"
Filename: "{app}\nekodrop.exe"; Parameters: "--unregister"; Flags: waituntilterminated skipifdoesntexist runhidden; RunOnceId: "nekodrop-unregister"
; -Inno keeps the running uninstaller alive and lets Setup remove the shortcuts,
; the Add/Remove Programs entry and its own files after uninstall.ps1 returns.
Filename: "{sys}\WindowsPowerShell\v1.0\powershell.exe"; Parameters: "-NoProfile -ExecutionPolicy Bypass -File ""{app}\uninstall.ps1"" -Target ""{app}"" -Inno"; \
  Flags: runhidden waituntilterminated; RunOnceId: "nekodrop-uninstall"

[Code]
var
  InstallFailed: Boolean;
  ServiceDisabled: Boolean;

function CommandLineHas(const Switch: String): Boolean;
var
  I: Integer;
begin
  Result := False;
  for I := 1 to ParamCount do
    if CompareText(ParamStr(I), Switch) = 0 then
      Result := True;
end;

// True when modules.json (written by install.ps1 just now) lists Clash TUN switching.
// AC 3165 LAN-share-only installs keep the native Wi-Fi driver and skip AirDrop.
function LanShareOnlyInstall: Boolean;
begin
  Result := FileExists(ExpandConstant('{app}\lan-share-only'));
end;

function GetClientParameters(Param: String): String;
begin
  if LanShareOnlyInstall then
    Result := '--settings'
  else
    Result := '';
end;

function ClashModuleOn: Boolean;
var
  Json: AnsiString;
begin
  Result := LoadStringFromFile(ExpandConstant('{app}\modules.json'), Json) and (Pos('"clash"', String(Json)) > 0);
end;

function ShouldLaunchClient: Boolean;
begin
  Result := not InstallFailed and (not ServiceDisabled or LanShareOnlyInstall);
end;

function GetCustomSetupExitCode: Integer;
begin
  if InstallFailed then
    Result := 1
  else
    Result := 0;
end;

procedure CurStepChanged(CurStep: TSetupStep);
var
  Code: Integer;
  Lines: TArrayOfString;
  Err: String;
  LogPath: String;
  LaunchArgs: String;
  StartType: Cardinal;
  Watcher: String;
  WatcherCode: Integer;
  PowerShell: String;
  I: Integer;
begin
  if CurStep <> ssPostInstall then Exit;
  Watcher := ExpandConstant('{app}\nekodrop-flclash-link.exe');
  if FileExists(Watcher) then
    if (not ExecAsOriginalUser(Watcher, '--stop', ExpandConstant('{app}'), SW_HIDE, ewWaitUntilTerminated, WatcherCode)) or
        (WatcherCode <> 0) then
      Log('Could not signal the previous Clash TUN watcher.');
  WizardForm.StatusLabel.Caption := CustomMessage('Installing');
  LogPath := ExpandConstant('{commonappdata}\nekodrop\install.log');
  // The files are copied by now, so the bar stood full and still for the half
  // minute or more the driver, TAP and service take, and looked stuck (#45):
  // let it run while install.ps1 works.
  WizardForm.ProgressGauge.Style := npbstMarquee;
  PowerShell := ExpandConstant('{win}\sysnative\WindowsPowerShell\v1.0\powershell.exe');
  if not FileExists(PowerShell) then
    PowerShell := ExpandConstant('{sys}\WindowsPowerShell\v1.0\powershell.exe');
  try
    if not Exec(PowerShell,
        '-NoProfile -ExecutionPolicy Bypass -File "' + ExpandConstant('{tmp}\nekodrop-stage\install.ps1') +
        '" -Target "' + ExpandConstant('{app}') + '" -Modules auto',
        '', SW_HIDE, ewWaitUntilTerminated, Code) then
      Code := -1;
  finally
    WizardForm.ProgressGauge.Style := npbstNormal;
  end;
  if Code <> 0 then
  begin
    InstallFailed := True;
    // install.ps1 writes UTF-8 (with a BOM); LoadStringFromFile read it as ANSI,
    // which garbled Windows' own Chinese error text and showed the BOM as a stray character.
    Err := '';
    if LoadStringsFromFile(ExpandConstant('{commonappdata}\nekodrop\install-error.txt'), Lines) then
      for I := 0 to GetArrayLength(Lines) - 1 do
        Err := Err + Lines[I] + #13#10;
    Err := Trim(Err);
    if Err = '' then
      Err := 'install.ps1 exit code ' + IntToStr(Code);
    SuppressibleMsgBox(FmtMessage(CustomMessage('Failed'), [Err, LogPath]), mbError, MB_OK, IDOK);
  end
  else
  begin
    // Clash TUN switching stays on after an update when the plugin store had it on.
    if ClashModuleOn and FileExists(Watcher) then
      if not ExecAsOriginalUser(Watcher, '--enable', ExpandConstant('{app}'), SW_HIDE, ewNoWait, Code) then
        Log(Format('Could not enable the Clash TUN watcher (error %d).', [Code]));
    // The Wi-Fi recovery script disables the service; keep it that way (#199).
    if RegQueryDWordValue(HKLM, 'SYSTEM\CurrentControlSet\Services\NekoDropService', 'Start', StartType) and
        (StartType = 4) and not LanShareOnlyInstall then
    begin
      ServiceDisabled := True;
      Log('NekoDropService is disabled. Skipping client launch.');
      if not WizardSilent then
        SuppressibleMsgBox(CustomMessage('ServiceDisabled'), mbInformation, MB_OK, IDOK);
    end
    else if WizardSilent then
    begin
      // Non-postinstall [Run] entries execute before this hook copies the new client.
      LaunchArgs := '--background';
      if CommandLineHas('/SHOWAPP') then
        if LanShareOnlyInstall then LaunchArgs := '--settings' else LaunchArgs := '';
      if not ExecAsOriginalUser(ExpandConstant('{app}\nekodrop.exe'), LaunchArgs,
          ExpandConstant('{app}'), SW_SHOWNORMAL, ewNoWait, Code) then
        Log(Format('Could not start the installed client (error %d).', [Code]));
    end;
  end;
end;
