# Builds every part of nekodrop, stages it in build\stage, and makes
# build\nekodrop-<version>-setup.exe with Inno Setup 6 (or a zip without it).
#   radio\    nekodrop-radio.exe (Intel) + Intel firmware, nekodrop-radio-rtl.exe (RTL8852CE),
#             nekodrop-radio-rtw89.exe (RTL8922AE) + Realtek firmware,
#             nekodrop-radio-mt.exe (MT7902) + nekodrop-radio-mtk.exe (MT7922/MT7921/MT7920) + MediaTek firmware
#   awdl\     awdld.exe (winawdl's AWDL daemon, OWL) + wintun.dll
#   nekodrop-airdrop.exe, nekodrop-localsend.exe, nekodrop-mta.exe, nekodrop-quickshare.exe,
#   nekodrop-huaweishare.exe, nekodrop-xiaomi.exe  native Rust protocol workers
#   driver\   the register-proxy UMDF driver package (signed on the target PC)
#   nekodrop.exe (client), nekodrop-service-rs.exe (service), install/uninstall scripts
# -Offline skips the downloads (TAP-Windows) and uses what
# build\downloads already holds.
# -ClientBackend wpf is only for Phase 4 rollback. Never publish its output as Rust.
param([switch]$Offline, [switch]$BundleFirmware, [string]$TapVersion = '9.24.7-I601',
      [ValidateSet('rust','wpf')][string]$ClientBackend = 'rust', [switch]$CiRust)
$ErrorActionPreference = 'Stop'
. "$PSScriptRoot\toolchain.ps1"
$repo = Split-Path $PSScriptRoot -Parent
$wpf = $ClientBackend -eq 'wpf'
# Only the workflow may supply binaries from its parallel prerequisite jobs.
if ($CiRust -and ($wpf -or $env:GITHUB_ACTIONS -ne 'true' -or !$env:GITHUB_RUN_ID)) {
  throw '-CiRust requires a GitHub Actions native build'
}
$stageName = if ($wpf) { 'stage-wpf' } else { 'stage' }
$stage = Join-Path "$repo\build" $stageName
if ($wpf -and -not (Test-Path -LiteralPath "$repo\app\client\NekoDrop.csproj" -PathType Leaf)) {
  throw 'This checkout does not contain the Phase 4 WPF rollback client.'
}
$downloads = "$repo\build\downloads"
$tools = Initialize-Toolchain
foreach ($dir in "$repo\build", $stage) {
  if (Test-Path -LiteralPath $dir) {
    $entry = Get-Item -Force -LiteralPath $dir
    if (!$entry.PSIsContainer -or ($entry.Attributes -band [IO.FileAttributes]::ReparsePoint) -or
        $entry.FullName -ne [IO.Path]::GetFullPath($dir)) { throw "Unsafe build directory: $dir" }
  }
}
if (Test-Path -LiteralPath $stage) { Remove-Item -LiteralPath $stage -Recurse -Force }
New-Item -ItemType Directory -Force $stage, $downloads | Out-Null

'radio'
& "$PSScriptRoot\build-radio.ps1" | Out-Null
New-Item -ItemType Directory -Force "$stage\radio\firmware" | Out-Null
Copy-Item "$repo\build\iwxradio\winawdl_radio.exe" "$stage\radio\nekodrop-radio.exe"
if ($Offline -or $wpf -or $BundleFirmware) {
  Copy-Item "$repo\build\iwxradio\firmware\*" "$stage\radio\firmware\"
}

'radio (Realtek RTL8852BE/RTL8852CE)'
& "$PSScriptRoot\build-radio-rtl.ps1"
$rtlRadio = "$repo\build\rtlradio\winawdl_radio.exe"
if (-not (Test-Path $rtlRadio)) { throw "RTL radio binary missing: $rtlRadio" }
Copy-Item $rtlRadio "$stage\radio\nekodrop-radio-rtl.exe"

'radio (Realtek RTL8922AE)'
& "$PSScriptRoot\build-radio-rtw89.ps1" | Out-Null
$rtw89Build = "$repo\build\rtw89radio"
Copy-Item "$rtw89Build\nekodrop-radio-rtw89.exe" "$stage\radio\"
if ($Offline -or $wpf -or $BundleFirmware) {
  Copy-Item "$rtw89Build\firmware\rtw8922a_fw*.bin" "$stage\radio\firmware\"
}

'radio (MediaTek MT7902)'
& "$PSScriptRoot\build-radio-mt.ps1" | Out-Null
$mtBuild = "$repo\build\mtradio"
Copy-Item "$mtBuild\nekodrop-radio-mt.exe" "$stage\radio\"
if ($Offline -or $wpf -or $BundleFirmware) {
  Copy-Item "$mtBuild\firmware\WIFI_RAM_CODE_MT7902_1.bin", "$mtBuild\firmware\WIFI_MT7902_patch_mcu_1_1_hdr.bin" "$stage\radio\firmware\"
}
if ($Offline -or $wpf -or $BundleFirmware) {
  Copy-Item "$mtBuild\firmware\WIFI_RAM_CODE_MT7925_1_1.bin", "$mtBuild\firmware\WIFI_MT7925_PATCH_MCU_1_1_hdr.bin" "$stage\radio\firmware\"
}
if ($Offline -or $wpf -or $BundleFirmware) {
  Copy-Item "$mtBuild\firmware\WIFI_RAM_CODE_MT6639_2_1.bin", "$mtBuild\firmware\WIFI_MT6639_PATCH_MCU_2_1_hdr.bin" "$stage\radio\firmware\"
}

'radio (MediaTek MT7922/MT7921/MT7920)'
& "$PSScriptRoot\build-radio-mtk.ps1" | Out-Null
$mtkBuild = "$repo\build\mtkradio"
Copy-Item "$mtkBuild\nekodrop-radio-mtk.exe" "$stage\radio\"
if ($Offline -or $wpf -or $BundleFirmware) {
  Copy-Item "$mtkBuild\firmware\WIFI_MT7922_patch_mcu_1_1_hdr.bin", "$mtkBuild\firmware\WIFI_RAM_CODE_MT7922_1.bin",
          "$mtkBuild\firmware\WIFI_MT7961_patch_mcu_1a_2_hdr.bin", "$mtkBuild\firmware\WIFI_RAM_CODE_MT7961_1a.bin",
          "$mtkBuild\firmware\WIFI_MT7961_patch_mcu_1_2_hdr.bin", "$mtkBuild\firmware\WIFI_RAM_CODE_MT7961_1.bin" "$stage\radio\firmware\"
}

'awdl'
& "$PSScriptRoot\build-awdl.ps1" -MinGW "$repo\third_party\winlibs\mingw64\bin" | Out-Null
New-Item -ItemType Directory -Force "$stage\awdl" | Out-Null
Copy-Item "$repo\third_party\winawdl\build\awdl\awdld.exe", "$repo\third_party\winawdl\deps\wintun\wintun.dll" "$stage\awdl\"

'apple id sign-in (Contacts Only)'
$wd = "$repo\third_party\WirDrop"
if ($CiRust) {
  if (!(Test-Path -LiteralPath "$wd\Cargo.toml")) { throw 'Missing pinned WirDrop checkout' }
  foreach ($variant in 'appleid','appleid-plus') {
    $dest = New-Item -ItemType Directory -Force "$stage\$variant"
    $files = @("$variant.exe", 'appleid-anisette.exe', 'LICENSE')
    if ($variant -eq 'appleid-plus') { $files += 'apple_root_ca.der' }
    foreach ($file in $files) {
      Copy-Item -LiteralPath "$repo\build\ci-apple\$variant\$file" -Destination $dest.FullName
    }
  }
} elseif ((Get-Command cargo -ErrorAction SilentlyContinue) -and (Test-Path "$wd\Cargo.toml")) {
  & "$PSScriptRoot\build-appleid.ps1" -Stage $stage
} else { '  (no Rust or no third_party\WirDrop: Apple ID sign-in left out)' }

'driver'
& "$repo\driver\regproxy\build.ps1" | Out-Null
New-Item -ItemType Directory -Force "$stage\driver" | Out-Null
Copy-Item "$repo\driver\regproxy\build\winawdl_regproxy.inf", "$repo\driver\regproxy\build\winawdl_regproxy.dll" "$stage\driver\"
# WinUSB proxy for the USB Realtek cards (RTL8832CU): static INF, system winusb.sys.
Copy-Item "$repo\driver\winusb\nekodrop_winusb.inf" "$stage\driver\"
$now = Get-Date
& $tools.StampInf -f "$stage\driver\winawdl_regproxy.inf" -d * -v "0.1.$(($now - [datetime]'2026-01-01').Days).$($now.Hour * 60 + $now.Minute)" | Out-Null
& $tools.StampInf -f "$stage\driver\nekodrop_winusb.inf" -d * -v "0.1.$(($now - [datetime]'2026-01-01').Days).$($now.Hour * 60 + $now.Minute)" | Out-Null
& $tools.Inf2Cat "/driver:$stage\driver" /os:10_X64 /uselocaltime | Out-Null
if ($LASTEXITCODE -ne 0) { throw "Inf2Cat failed ($LASTEXITCODE)" }

'Explorer context menu (Windows 11 first level)'
$shellBuild = "$repo\build\shellext"
New-Item -ItemType Directory -Force "$shellBuild\pkg\Assets" | Out-Null
& $tools.Cl /nologo /utf-8 /O2 /EHsc /W4 /WX /LD /MT "$repo\app\shellext\shell.cpp" "/Fo$shellBuild\\" "/Fe$shellBuild\nekodrop-shell.dll" `
  /link /DEF:"$repo\app\shellext\shell.def" shell32.lib ole32.lib shlwapi.lib advapi32.lib user32.lib | Out-Null
if ($LASTEXITCODE -ne 0) { throw "context menu DLL build failed ($LASTEXITCODE)" }
Copy-Item "$shellBuild\nekodrop-shell.dll" $stage
Copy-Item "$repo\installer\sparse\AppxManifest.xml" "$shellBuild\pkg\"
Copy-Item "$repo\app\assets\logo150.png" "$shellBuild\pkg\Assets\logo.png"
$makeAppx = Join-Path (Split-Path $tools.SignTool) 'makeappx.exe'
New-Item -ItemType Directory -Force "$stage\shell" | Out-Null
& $makeAppx pack /o /nv /d "$shellBuild\pkg" /p "$stage\shell\nekodrop-shell.msix" | Out-Null
if ($LASTEXITCODE -ne 0) { throw "makeappx failed ($LASTEXITCODE)" }
# install.ps1 signs the package on the target PC with the certificate it makes there.
# signtool loads its signing and APPX libraries as side-by-side assemblies from its own folder.
$sdkBin = Split-Path $tools.SignTool
foreach ($f in 'signtool.exe', 'signtool.exe.manifest', 'mssign32.dll', 'wintrust.dll', 'wintrust.dll.ini',
               'appxsip.dll', 'appxpackaging.dll', 'opcservices.dll',
               'Microsoft.Windows.Build.Signing.mssign32.dll.manifest', 'Microsoft.Windows.Build.Signing.wintrust.dll.manifest',
               'Microsoft.Windows.Build.Appx.AppxSip.dll.manifest', 'Microsoft.Windows.Build.Appx.AppxPackaging.dll.manifest',
               'Microsoft.Windows.Build.Appx.OpcServices.dll.manifest') {
  Copy-Item "$sdkBin\$f" "$stage\shell\"
}


if ($wpf) {
  'WPF rollback client and matching managed plugin host'
  $publishArgs = '--self-contained', 'true', '-p:PublishSingleFile=false', '-p:DebugType=none'
  & dotnet publish "$repo\app\client\NekoDrop.csproj" -c Release -o $stage --nologo -v q @publishArgs
  if ($LASTEXITCODE) { throw 'WPF rollback publish failed' }
  $hostOutput = "$repo\build\publish-plugin-host-wpf"
  & dotnet publish "$repo\app\NekoDrop.PluginHost\NekoDrop.PluginHost.csproj" -c Release -o $hostOutput --nologo -v q @publishArgs
  if ($LASTEXITCODE) { throw 'WPF plugin host publish failed' }
  Copy-Item "$hostOutput\nekodrop-plugin-host.*" $stage -Force
  foreach ($component in 'nekodrop.exe','nekodrop.dll','nekodrop-plugin-host.exe','nekodrop-plugin-host.dll','PresentationFramework.dll','coreclr.dll') {
    if (!(Test-Path -LiteralPath "$stage\$component" -PathType Leaf)) { throw "Missing WPF rollback component: $component" }
  }
} elseif (!$CiRust) {
  'Typecheck and build reference UI for workspace tests (not packaged)'
  Push-Location "$repo\ui"
  try {
    if (-not $Offline) {
      & npm.cmd ci --no-audit --no-fund
      if ($LASTEXITCODE) { throw 'UI dependency install failed' }
    }
    & npm.cmd run typecheck
    if ($LASTEXITCODE) { throw 'UI type check failed' }
    & npm.cmd run build
    if ($LASTEXITCODE) { throw 'UI production build failed' }
  } finally { Pop-Location }

}
'Rust service and protocol workers'
if (!$CiRust) { & "$PSScriptRoot\build-rust-client.ps1" -Wpf:$wpf }
if ($wpf) {
Copy-Item "$repo\rust\target\release\nekodrop-airdrop.exe" "$stage\nekodrop-airdrop.exe" -Force
Copy-Item "$repo\rust\target\release\nekodrop-flclash-link.exe" "$stage\nekodrop-flclash-link.exe" -Force
Copy-Item "$repo\rust\target\release\nekodrop-cli.exe" "$stage\nekodrop-cli.exe" -Force
Copy-Item "$repo\rust\target\release\nekodrop-service.exe" "$stage\nekodrop-service-rs.exe" -Force
foreach ($protocol in 'localsend', 'mta', 'quickshare', 'huaweishare', 'xiaomi') {
  Copy-Item "$repo\rust\target\release\nekodrop-$protocol.exe" $stage -Force
  & "$stage\nekodrop-$protocol.exe" --selftest
  if ($LASTEXITCODE -ne 0) { throw "Rust nekodrop-$protocol self-test failed" }
}
# The AirDrop engine's identity (Windows CNG) and TLS handshake, offline.
& "$stage\nekodrop-airdrop.exe" --selftest
if ($LASTEXITCODE -ne 0) { throw 'Rust nekodrop-airdrop self-test failed' }
& "$stage\nekodrop-flclash-link.exe" --selftest
if ($LASTEXITCODE -ne 0) { throw 'Rust nekodrop-flclash-link self-test failed' }
& "$stage\nekodrop-service-rs.exe" --selftest
if ($LASTEXITCODE -ne 0) { throw 'Rust nekodrop-service-rs self-test failed' }
& "$stage\nekodrop-cli.exe" selftest
if ($LASTEXITCODE -ne 0) { throw 'Rust nekodrop-cli self-test failed' }
& "$stage\nekodrop-cli.exe" verify-manifests "$repo"
if ($LASTEXITCODE -ne 0) { throw 'Rust nekodrop-cli manifest verification failed' }
} else {
  $release = if ($CiRust) { "$repo\build\ci-client" } else { "$repo\rust\target\release" }
  foreach ($binary in 'nekodrop-engine.exe','nekodrop-mcp.exe','nekodrop-plugin-host.exe','nekodrop-huaweishare.exe') {
    Copy-Item -LiteralPath "$release\$binary" -Destination $stage -Force
  }
  Copy-Item "$release\nekodrop-gpui.exe" "$stage\nekodrop.exe" -Force
  # Exercise the packaged GPUI module CLI, without starting either sign-in
  # helper or writing modules.json into the installer payload.
  if (Test-Path -LiteralPath "$wd\Cargo.toml") {
    foreach ($helper in 'appleid\appleid.exe','appleid-plus\appleid-plus.exe',
                        'appleid\appleid-anisette.exe','appleid-plus\appleid-anisette.exe',
                        'appleid-plus\apple_root_ca.der') {
      if (!(Test-Path -LiteralPath "$stage\$helper" -PathType Leaf)) { throw "Missing $helper" }
    }
    $probe = Join-Path "$repo\build" ("module-probe-" + [Guid]::NewGuid().ToString('N'))
    New-Item -ItemType Directory -Path "$probe\appleid-plus" -Force | Out-Null
    $isAdmin = ([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole(
      [Security.Principal.WindowsBuiltInRole]::Administrator)
    try {
      Copy-Item -LiteralPath "$stage\nekodrop.exe" -Destination $probe
      Copy-Item -LiteralPath "$repo\installer\appleid-plus-trust.ps1" -Destination $probe
      Copy-Item -LiteralPath "$stage\appleid-plus\apple_root_ca.der" -Destination "$probe\appleid-plus"
      $selections = if ($isAdmin) { @('radar','radar,appleidplus','radar') } else { @('radar','radar,list','radar') }
      foreach ($selection in $selections) {
        $resultFile = Join-Path $probe 'result.txt'
        Remove-Item -LiteralPath $resultFile -Force -ErrorAction SilentlyContinue
        $proc = Start-Process -FilePath "$probe\nekodrop.exe" -WindowStyle Hidden -PassThru -Wait -ArgumentList @('--plugin-op','modules',$selection,'--result',$resultFile)
        if ($proc.ExitCode -ne 0) {
          $detail = if (Test-Path -LiteralPath $resultFile) { (Get-Content -LiteralPath $resultFile -Raw).Trim() } else { '' }
          throw "Module selection failed: $selection ($($proc.ExitCode)) $detail"
        }
        $actual = (Get-Content -LiteralPath "$probe\modules.json" -Raw | ConvertFrom-Json).modules -join ','
        if ($actual -ne $selection) { throw "Module selection: expected $selection, got $actual" }
        "GPUI modules: $actual"
      }
    } finally {
      if ($isAdmin -and (Test-Path -LiteralPath "$probe\appleid-plus-owned-root.txt" -PathType Leaf)) {
        try { & powershell.exe -NoProfile -NonInteractive -ExecutionPolicy Bypass -File "$probe\appleid-plus-trust.ps1" -Action Remove | Out-Null } catch { }
      }
      Remove-Item -LiteralPath $probe -Recurse -Force -ErrorAction SilentlyContinue
    }
  }
  Copy-Item "$release\nekodrop-flclash-shim.exe" "$stage\nekodrop-flclash-link.exe" -Force
  foreach ($binary in 'nekodrop-engine.exe','nekodrop-huaweishare.exe') {
    & "$stage\$binary" --selftest
    if ($LASTEXITCODE) { throw "$binary self-test failed" }
  }
  & "$stage\nekodrop-engine.exe" cli verify-manifests "$repo"
  if ($LASTEXITCODE) { throw 'Manifest verification failed' }
  foreach ($managed in 'coreclr.dll','hostfxr.dll','PresentationFramework.dll','nekodrop.dll','nekodrop-plugin-host.dll') {
    if (Test-Path -LiteralPath "$stage\$managed") { throw "Managed desktop artifact in staging: $managed" }
  }
}
Copy-Item "$repo\installer\install.ps1", "$repo\installer\uninstall.ps1", "$repo\installer\setup-tap.ps1",
          "$repo\installer\appleid-plus-trust.ps1",
          "$repo\installer\restore.ps1", "$repo\installer\restore.cmd",
          "$repo\installer\report.ps1", "$repo\installer\report.cmd" $stage
# uninstall.ps1 and setup-tap.ps1 have no self-test: parse them (and the rest)
# under Windows PowerShell 5.1 so a syntax error fails the build (#22).
foreach ($script in 'install.ps1', 'uninstall.ps1', 'setup-tap.ps1', 'restore.ps1', 'report.ps1', 'appleid-plus-trust.ps1') {
  & powershell.exe -NoProfile -Command "`$e = `$null; [void][Management.Automation.Language.Parser]::ParseFile('$stage\$script', [ref]`$null, [ref]`$e); if (`$e) { `$e | ForEach-Object { `$_.ToString() }; exit 1 }"
  if ($LASTEXITCODE -ne 0) { throw "$script does not parse" }
}
# Offline installer/rollback/report/uninstall self-tests under Windows PowerShell 5.1
# (no card or admin rights needed).
foreach ($script in 'install.ps1', 'uninstall.ps1', 'restore.ps1', 'report.ps1') {
  & powershell.exe -NoProfile -ExecutionPolicy Bypass -File "$stage\$script" -SelfTest
  if ($LASTEXITCODE -ne 0) { throw "$script self-test failed ($LASTEXITCODE)" }
}

# Refuse packages contaminated by legacy bridge or service outputs.
$legacy = Get-ChildItem -LiteralPath $stage -Recurse -File | Where-Object {
  $_.Name -match '^(python(w|[0-9]+)?\.(exe|dll|zip)|NekoDropService\.(exe|dll))$|\.(py|pyc|pyd)$'
}
if ($legacy) { throw "Legacy runtime in payload: $($legacy.FullName -join ', ')" }
'downloads'
$tap = "$downloads\tap-windows-$TapVersion.exe"
if (-not $Offline -and -not (Test-Path $tap)) {
  Invoke-WebRequest "https://build.openvpn.net/downloads/releases/tap-windows-$TapVersion-Win10.exe" -OutFile $tap -UseBasicParsing
}
if (Test-Path $tap) {
  $sig = Get-AuthenticodeSignature $tap
  if ($sig.Status -ne 'Valid' -or $sig.SignerCertificate.Subject -notmatch 'OpenVPN') {
    throw "tap-windows installer is not validly signed by OpenVPN: $($sig.Status)"
  }
  Copy-Item $tap "$stage\tap-windows.exe"
}

'licenses'
$intel = if ($env:NEKODROP_INTEL_FIRMWARE_ROOT) { $env:NEKODROP_INTEL_FIRMWARE_ROOT } else { "$repo\third_party\ForbiddenItlwm" }
Copy-Item "$repo\third_party\androp\LICENSE" "$stage\HuaweiShare-LICENSE.txt"
Copy-Item "$repo\third_party\androp\NOTICE.en.md" "$stage\HuaweiShare-NOTICE.md"
New-Item -ItemType Directory -Force "$stage\licenses" | Out-Null
Copy-Item "$intel\LICENSE" "$stage\licenses\ForbiddenItlwm-GPL-2.0.txt"
Copy-Item "$intel\iwlwifi-firmware-license" "$stage\licenses\iwlwifi-firmware.txt"
Copy-Item "$repo\third_party\winawdl\LICENSE" "$stage\licenses\winawdl-MIT.txt"
Copy-Item "$repo\third_party\winawdl\awdl\LICENSE" "$stage\licenses\awdld-GPL-3.0.txt"
Copy-Item "$repo\third_party\winawdl\airdrop\LICENSE" "$stage\licenses\airdrop-engine-MIT.txt"
Copy-Item "$repo\LICENSE" "$stage\licenses\nekodrop-GPL-2.0.txt"
Copy-Item "$rtw89Build\firmware\LICENCE.rtlwifi_firmware.txt" "$stage\licenses\rtlwifi-firmware.txt"
Copy-Item "$mtBuild\firmware\LICENCE.mediatek" "$stage\licenses\mediatek-firmware.txt"
Copy-Item "$repo\mtkradio\third_party\connac3\LICENSE" "$stage\licenses\mt7925-connac3-BSD-3-Clause-Clear.txt"
Copy-Item "$repo\mtradio\LICENSE.mt76" "$stage\licenses\mt76-BSD-3-Clause.txt"
Copy-Item "$repo\third_party\winawdl\deps\wintun\LICENSE.txt" "$stage\licenses\wintun.txt"
$devourerLicense = @("$repo\third_party\winawdl\upstream\devourer\LICENSE", "$repo\third_party\winawdl\radio\LICENSE") |
  Where-Object { Test-Path $_ } | Select-Object -First 1
if ($devourerLicense) { Copy-Item $devourerLicense "$stage\licenses\devourer-GPL-2.0.txt" }

$iscc = @("${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe", "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe",
          (Get-Command ISCC.exe -ErrorAction SilentlyContinue | Select-Object -ExpandProperty Source)) |
        Where-Object { $_ -and (Test-Path $_) } | Select-Object -First 1
if ($iscc) {
  $defines = @()
  if ($wpf) { $defines += '/DWpfRollback' }
  & $iscc @defines "$repo\installer\nekodrop.iss" | Out-Null
  if ($LASTEXITCODE -ne 0) { throw "Inno Setup failed ($LASTEXITCODE)" }
  $pattern = if ($wpf) { 'rollback-wpf-*-setup.exe' } else { 'nekodrop-*-setup.exe' }
  Get-ChildItem "$repo\build\$pattern" | Select-Object Name, Length
} else {
  $iss = "$repo\installer\nekodrop.iss"
  $definition = Select-String -LiteralPath $iss -Pattern '^\s*#define\s+AppVersion\s+"([^"]+)"' -CaseSensitive |
    Select-Object -First 1
  if (-not $definition) { throw "Could not parse #define AppVersion from $iss" }
  $appVersion = $definition.Matches[0].Groups[1].Value
  $prefix = if ($wpf) { 'rollback-wpf' } else { 'nekodrop' }
  $zip = "$repo\build\$prefix-$appVersion-windows-x64.zip"
  Compress-Archive "$stage\*" $zip -Force
  "Inno Setup not found: made $zip instead (unzip, then run install.ps1 as administrator)."
}
