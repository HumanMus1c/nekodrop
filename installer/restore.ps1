# One-click rollback: puts the PC's Wi-Fi back the way Windows had it, whatever
# state nekodrop left it in (service running or crashed, card held by the
# register proxy or by the shelved kernel driver). Needs nothing from nekodrop
# itself, so it also works when nekodrop's own files are broken or deleted.
#   1. stops nekodrop and turns its service off (it would take the card again)
#   2. binds the card vendor's driver again (the package Windows used before)
#   3. removes nekodrop's driver packages from the driver store
#   4. adds back saved Wi-Fi networks Windows lost (from nekodrop's backup)
#   5. turns the "nekodrop" TAP adapter off and makes sure WLAN AutoConfig runs
# To use nekodrop again, reinstall its driver package, then enable and start the
# service in Windows Services. Use -Uninstall to remove it completely.
# -SelfTest checks target card resolution and vendor driver-package selection
# against made-up devices and exits 0 (all pass) or 1; it needs no
# administrator rights and no card, and changes and writes nothing.
#
# Needs administrator rights. There is no "#Requires -RunAsAdministrator": it
# is checked while the script is parsed, before param(), so -SelfTest could not
# run on a build machine without them. The same check is made below instead,
# before anything is written.
# Log: %ProgramData%\nekodrop\restore.log
param([switch]$Uninstall, [switch]$SelfTest)
$ErrorActionPreference = 'Continue'

# ------------------------------------------------ standalone vendor rollback data
# Self-contained (never reads %ProgramFiles%\nekodrop). Keep $SupportedIntelIds
# in step with iwxradio/src/cards.h, app/service/CardCatalog.cs,
# driver/regproxy/winawdl_regproxy.inf, driver/winusb/nekodrop_winusb.inf,
# installer/report.ps1 and install.ps1.
$SupportedIntelIds = @('43F0', 'A0F0', '02F0', '06F0', '34F0', '3DF0', '4DF0', '2723', '2725', '7A70', '7AF0', '51F0', '51F1', '54F0', '7F70', '7740', 'A840', '7E40', 'E440')
$KnownCatalogIds = @($SupportedIntelIds | ForEach-Object { "8086:$_" }) + @('8086:272B', '10EC:C852', '10EC:C821', '10EC:B852', '10EC:B85B', '10EC:8922', '10EC:892B', '14C3:7902', '14C3:7920', '14C3:7961', '14C3:0608', '14C3:7922', '0B48:7922', '14C3:0616', '14C3:7925', '14C3:0717', '14C3:7927', '14C3:6639', '14C3:0738')
# The USB adapters the radio drives over WinUSB ('vendor:device'), kept in step
# with driver/winusb/nekodrop_winusb.inf and the installer/report tables.
$KnownUsbCatalogIds = @('2357:0150', '0BDA:C820')
$ProxyInfNames = @('winawdl_regproxy.inf', 'nekodrop-wlan.inf', 'nekodrop_winusb.inf')
$ProxyServices = @('WUDFRd', 'nekodrop-wlan', 'WinUSB')
$ProxyProvider = 'winairdrop project'
$VendorProfiles = @{
  '8086' = @{ Name = 'Intel';            ProviderPatterns = @('Intel', 'Killer', 'Rivet Networks'); DownloadHint = 'intel.com or Windows Update' }
  '10EC' = @{ Name = 'Realtek';          ProviderPatterns = @('Realtek');                           DownloadHint = 'your PC maker or Windows Update' }
  '14C3' = @{ Name = 'MediaTek';         ProviderPatterns = @('MediaTek', 'AMD');                   DownloadHint = 'your PC maker or Windows Update' }
  '0B48' = @{ Name = 'MediaTek';         ProviderPatterns = @('MediaTek', 'AMD');                   DownloadHint = 'your PC maker or Windows Update' }
  '17CB' = @{ Name = 'Qualcomm';         ProviderPatterns = @('Qualcomm');                          DownloadHint = 'your PC maker or Windows Update' }
  '168C' = @{ Name = 'Qualcomm Atheros'; ProviderPatterns = @('Qualcomm', 'Atheros');               DownloadHint = 'your PC maker or Windows Update' }
  '14E4' = @{ Name = 'Broadcom';         ProviderPatterns = @('Broadcom');                          DownloadHint = 'your PC maker or Windows Update' }
  '2357' = @{ Name = 'TP-Link';          ProviderPatterns = @('Realtek', 'TP-Link');                DownloadHint = 'tp-link.com or Windows Update' }
  '0BDA' = @{ Name = 'Realtek';          ProviderPatterns = @('Realtek');                           DownloadHint = 'realtek.com or Windows Update' }
}

function Get-PciVendorDevice([string]$InstanceId) {
  $id = "$InstanceId".Trim().ToUpper()
  if ($id -match '^PCI\\VEN_([0-9A-F]{4})&DEV_([0-9A-F]{4})(?:&|\\|$)') {
    $v = $Matches[1]; $d = $Matches[2]
    return [pscustomobject]@{
      VendorId   = $v
      DeviceId   = $d
      Key        = ($v + ':' + $d)
      HardwareId = "PCI\VEN_$v&DEV_$d"
    }
  }
  return $null
}

# The USB counterpart: the generic VID/PID the WinUSB INF matches, with the
# same 4-hex boundary. Returns $null for a PCI (or any non-USB) instance path.
function Get-UsbVendorDevice([string]$InstanceId) {
  $id = "$InstanceId".Trim().ToUpper()
  if ($id -match '^USB\\VID_([0-9A-F]{4})&PID_([0-9A-F]{4})(?:&|\\|$)') {
    $v = $Matches[1]; $d = $Matches[2]
    return [pscustomobject]@{
      VendorId   = $v
      DeviceId   = $d
      Key        = ($v + ':' + $d)
      HardwareId = "USB\VID_$v&PID_$d"
    }
  }
  return $null
}

# PCI first, then USB: the bus-agnostic vendor/device record for a card.
function Get-BusVendorDevice([string]$InstanceId) {
  $d = Get-PciVendorDevice $InstanceId
  if ($d) { return $d }
  return Get-UsbVendorDevice $InstanceId
}

function Get-VendorProfile([string]$VendorId) {
  $v = "$VendorId".Trim().ToUpper()
  if ($v -and $VendorProfiles.ContainsKey($v)) {
    $p = $VendorProfiles[$v]
    return [pscustomobject]@{
      VendorId         = $v
      Name             = $p.Name
      ProviderPatterns = @($p.ProviderPatterns)
      DownloadHint     = $p.DownloadHint
      Known            = $true
    }
  }
  return [pscustomobject]@{
    VendorId         = $v
    Name             = $(if ($v) { "vendor $v" } else { 'the vendor' })
    ProviderPatterns = @()
    DownloadHint     = 'your PC maker or Windows Update'
    Known            = $false
  }
}

function Get-NekodropPublishedInfs($StoreDrivers) {
  $seen = @{}
  $out = @()
  foreach ($d in @($StoreDrivers | Where-Object { $_ })) {
    $orig = [IO.Path]::GetFileName("$($d.OriginalName)".Trim())
    $pub = [IO.Path]::GetFileName("$($d.DriverName)".Trim())
    if ($orig -and $pub -and ($ProxyInfNames -contains $orig)) {
      $k = $pub.ToLower()
      if (-not $seen.ContainsKey($k)) {
        $seen[$k] = $true
        $out += $pub
      }
    }
  }
  return @($out)
}

function Test-NekodropInfContent([string]$Content) {
  if (-not $Content) { return $false }
  return ($Content -match '(?i)winawdl_regproxy|nekodrop-wlan|nekodrop_winusb|winairdrop project')
}

function Test-DeviceBoundToNekodrop($Device, [string[]]$NekodropPublishedInfs) {
  if (-not $Device) { return $false }
  $svc = "$($Device.Service)".Trim()
  if ($svc -and ($ProxyServices -notcontains $svc)) { return $false }
  $inf = [IO.Path]::GetFileName("$($Device.DriverInfPath)".Trim())
  $prov = "$($Device.DriverProvider)".Trim()
  $isOurInf = $false
  if ($inf) {
    if ($ProxyInfNames -contains $inf) { $isOurInf = $true }
    elseif ($NekodropPublishedInfs -and ($NekodropPublishedInfs -contains $inf)) { $isOurInf = $true }
  }
  $isOurProvider = ($prov -and ($prov -eq $ProxyProvider))
  return ($isOurInf -or $isOurProvider)
}

# Picks the Wi-Fi card to restore (PCI or USB):
#   1. any present device currently bound to nekodrop's proxy, kernel driver or
#      WinUSB (WUDFRd / nekodrop-wlan / WinUSB AND our published INF or provider,
#      never unrelated UMDF/WinUSB devices such as sensors or HID);
#   2. else any of the supported Intel PCI IDs;
#   3. else any other known catalog PCI ID (such as Realtek 10EC:C852);
#   4. else a known USB adapter (TP-Link 2357:0150).
function Resolve-RestoreTargetDevice($Devices, [string[]]$NekodropPublishedInfs = @()) {
  $pciDevs = @($Devices | Where-Object { $_ -and (Get-PciVendorDevice $_.InstanceId) })
  $usbDevs = @($Devices | Where-Object { $_ -and (Get-UsbVendorDevice $_.InstanceId) })
  foreach ($d in @($pciDevs + $usbDevs)) {
    if (Test-DeviceBoundToNekodrop $d $NekodropPublishedInfs) { return $d }
  }
  foreach ($d in $pciDevs) {
    $pci = Get-PciVendorDevice $d.InstanceId
    if ($pci.VendorId -eq '8086' -and ($SupportedIntelIds -contains $pci.DeviceId)) { return $d }
  }
  foreach ($d in $pciDevs) {
    $pci = Get-PciVendorDevice $d.InstanceId
    if ($KnownCatalogIds -contains $pci.Key) { return $d }
  }
  foreach ($d in $usbDevs) {
    $usb = Get-UsbVendorDevice $d.InstanceId
    if ($KnownUsbCatalogIds -contains $usb.Key) { return $d }
  }
  return $null
}

function Test-TrustedInfPath([string]$CandidatePath, [string]$Windir) {
  if (-not $CandidatePath -or -not $Windir) { return $false }
  $raw = $CandidatePath.Trim()
  if ($raw -notmatch '(?i)\.inf$') { return $false }
  # Normalize slash direction and reject relative traversal outside %windir%\INF.
  $normCand = $raw -replace '/', '\'
  $normWin = ($Windir.Trim() -replace '/', '\').TrimEnd('\')
  $infRoot = ($normWin + '\INF\').ToLower()
  try {
    $full = ([IO.Path]::GetFullPath($normCand) -replace '/', '\')
  } catch { return $false }
  # On non-Windows hosts GetFullPath would prepend '/', so handle Windows drive
  # paths directly when $normCand looks like a Windows absolute path.
  if ($normCand -match '^[A-Za-z]:\\') {
    if ($normCand -match '(^|\\)\.\.(\\|$)') { return $false }
    $full = $normCand
  }
  if (-not $full.ToLower().StartsWith($infRoot)) { return $false }
  $rel = $full.Substring($infRoot.Length)
  if (-not $rel -or $rel.Contains('\')) { return $false }
  return $true
}

function Parse-DriverVersion([string]$VersionText) {
  $token = ("$VersionText".Trim() -split '\s+')[-1]
  try {
    if ($token) { return ([version]$token) }
  } catch { }
  return ([version]'0.0.0.0')
}

# One INF's [Version] fields under the names pnputil's XML uses (DriverName,
# OriginalName, ProviderName, ClassName, DriverVersion), plus its text for a
# hardware-ID match. Our own INF is named by content, since the published
# oemNN.inf does not keep the original name.
function ConvertFrom-InfText([string]$Text, [string]$PublishedName) {
  if (-not $Text -or -not $PublishedName) { return $null }
  $section = ''; $ver = @{}; $strings = @{}
  foreach ($raw in ($Text -split "`r?`n")) {
    $line = ($raw -replace ';.*$', '').Trim()
    if (-not $line) { continue }
    if ($line -match '^\[(.+)\]$') { $section = $Matches[1].Trim().ToLower(); continue }
    if ($line -notmatch '^([^=]+?)\s*=\s*(.*)$') { continue }
    $k = $Matches[1].Trim().ToLower(); $v = $Matches[2].Trim()
    if ($section -eq 'version' -and -not $ver.ContainsKey($k)) { $ver[$k] = $v }
    elseif ($section -eq 'strings' -and -not $strings.ContainsKey($k)) { $strings[$k] = $v.Trim('"') }
  }
  $resolve = { param($v) if ("$v" -match '^%(.+)%$' -and $strings.ContainsKey($Matches[1].ToLower())) { $strings[$Matches[1].ToLower()] } else { "$v".Trim('"') } }
  $orig = ''
  if (Test-NekodropInfContent $Text) {
    $orig = if ($Text -match '(?i)nekodrop-wlan') { 'nekodrop-wlan.inf' }
            elseif ($Text -match '(?i)nekodrop_winusb') { 'nekodrop_winusb.inf' }
            else { 'winawdl_regproxy.inf' }
  }
  $dv = "$($ver['driverver'])" -split ','
  [pscustomobject]@{
    DriverName    = $PublishedName
    OriginalName  = $orig
    ProviderName  = (& $resolve $ver['provider'])
    ClassName     = (& $resolve $ver['class'])
    DriverVersion = $(if ($dv.Count -ge 2) { "$($dv[0].Trim()) $($dv[1].Trim())" } else { '' })
    InfText       = $Text
  }
}

# The driver store. pnputil's /format xml exists only on newer Windows 11
# (24H2 and later); on Windows 10 it fails, the store looked empty, and
# restore neither found the vendor's driver nor removed nekodrop's own
# packages. Then the INFs in %windir%\INF are read directly.
function Get-DriverStore([string]$Windir = $env:windir) {
  try {
    $x = [xml](pnputil /enum-drivers /format xml 2>$null | Out-String)
    if ($x -and $x.PnpUtil -and $x.PnpUtil.Driver) { return @($x.PnpUtil.Driver) }
  } catch { }
  $out = @()
  foreach ($f in @(Get-ChildItem -LiteralPath (Join-Path $Windir 'INF') -Filter 'oem*.inf' -File -ErrorAction SilentlyContinue)) {
    if ($f.Attributes -band [IO.FileAttributes]::ReparsePoint) { continue }
    $d = ConvertFrom-InfText (Get-Content -LiteralPath $f.FullName -Raw -ErrorAction SilentlyContinue) $f.Name
    if ($d) { $out += $d }
  }
  return @($out)
}

# Picks the vendor INF to bind back:
#   1. recorded path (vendor-inf.txt, then service.json's VendorInf), provided
#      it is under %windir%\INF, exists, and is not nekodrop's own INF (#12);
#   2. else the newest Net package in the driver store matching this PCI
#      vendor's provider patterns (never nekodrop's own INF or provider).
function Select-VendorInfPackage(
  $RecordedInfCandidates,
  $StoreDrivers,
  [string]$VendorId,
  [string]$Windir = $env:windir,
  [scriptblock]$PathExists = $null,
  [scriptblock]$ReadInfText = $null,
  [string]$HardwareId = ''
) {
  if (-not $PathExists) {
    $PathExists = {
      param($p)
      if (-not (Test-Path -LiteralPath $p)) { return $false }
      $item = Get-Item -LiteralPath $p -Force -ErrorAction SilentlyContinue
      if (-not $item) { return $false }
      return (-not ($item.Attributes -band [IO.FileAttributes]::ReparsePoint))
    }
  }
  if (-not $ReadInfText) {
    $ReadInfText = { param($p) Get-Content -LiteralPath $p -Raw -ErrorAction SilentlyContinue }
  }
  $nekodropInfs = @(Get-NekodropPublishedInfs $StoreDrivers)
  $winRoot = if ($Windir) { ($Windir.Trim() -replace '/', '\').TrimEnd('\') } else { '' }
  foreach ($cand in @($RecordedInfCandidates | Where-Object { $_ })) {
    $path = "$cand".Trim()
    if (-not $path) { continue }
    # kdriver-install.ps1 records DEVPKEY_Device_DriverInfPath as a bare leaf name (e.g. oem12.inf).
    if ($winRoot -and ($path -match '^(?i)[A-Za-z0-9][A-Za-z0-9._-]*\.inf$') -and (-not $path.Contains('..'))) {
      $path = "$winRoot\INF\$path"
    }
    if (-not (Test-TrustedInfPath $path $Windir)) { continue }
    $leaf = [IO.Path]::GetFileName($path)
    if (($ProxyInfNames -contains $leaf) -or ($nekodropInfs -contains $leaf)) { continue }
    if (-not (& $PathExists $path)) { continue }
    $txt = & $ReadInfText $path
    if (Test-NekodropInfContent "$txt") { continue }
    return $path
  }

  $profile = Get-VendorProfile $VendorId
  if (-not $profile.ProviderPatterns.Count) { return $null }
  $pattern = ($profile.ProviderPatterns | ForEach-Object { [regex]::Escape($_) }) -join '|'
  $pkg = @($StoreDrivers | Where-Object {
    if (-not $_) { return $false }
    if ("$($_.ClassName)".Trim() -ne 'Net') { return $false }
    $orig = [IO.Path]::GetFileName("$($_.OriginalName)".Trim())
    $pub = [IO.Path]::GetFileName("$($_.DriverName)".Trim())
    $prov = "$($_.ProviderName)".Trim()
    if (($ProxyInfNames -contains $orig) -or ($nekodropInfs -contains $pub)) { return $false }
    if ($prov -eq $ProxyProvider) { return $false }
    # Read from the INF itself (Windows 10): it must name this card, so a
    # vendor package for another chip is never bound.
    if ($HardwareId -and $_.PSObject.Properties['InfText'] -and
        "$($_.InfText)" -notmatch ('(?i)' + [regex]::Escape($HardwareId) + '(?![0-9a-f])')) { return $false }
    return ($prov -match $pattern)
  }) | Sort-Object { Parse-DriverVersion $_.DriverVersion } -Descending | Select-Object -First 1
  if ($pkg -and $pkg.DriverName -and $winRoot) {
    $pubName = [IO.Path]::GetFileName("$($pkg.DriverName)".Trim())
    if ($pubName) { return "$winRoot\INF\$pubName" }
  }
  return $null
}

# Earlier backups recorded only the WLAN GUID. Use that GUID's PnP owner when
# the vendor driver returned with a new GUID.
function Test-WlanBackupOwner($Index, [string]$InstanceId, [guid]$CurrentGuid) {
  if (-not $Index -or -not $InstanceId) { return $false }
  if ($Index.InstanceId) { return $Index.InstanceId -eq $InstanceId }
  $old = [guid]::Empty
  if (-not [guid]::TryParse([string]$Index.Interface, [ref]$old)) { return $false }
  if ($old -eq $CurrentGuid) { return $true }
  $key = "HKLM:\SYSTEM\CurrentControlSet\Control\Network\{4d36e972-e325-11ce-bfc1-08002be10318}\$($old.ToString('B'))\Connection"
  return (Get-ItemPropertyValue -LiteralPath $key -Name PnpInstanceID -ErrorAction SilentlyContinue) -eq $InstanceId
}

if ($SelfTest) {
  $fail = @()
  $wifiGuid = [guid]'11111111-1111-1111-1111-111111111111'
  if (Test-WlanBackupOwner @{ InstanceId='USB\other'; Interface=$wifiGuid } 'PCI\selected' $wifiGuid) { $fail += 'imported backup belonging to another device' }
  if (-not (Test-WlanBackupOwner @{ Interface=$wifiGuid } 'PCI\selected' $wifiGuid)) { $fail += 'rejected matching legacy backup' }
  function Dev([string]$id, [string]$svc = '', [string]$inf = '', [string]$prov = '', [string]$name = '') {
    [pscustomobject]@{ InstanceId = $id; Service = $svc; DriverInfPath = $inf; DriverProvider = $prov; FriendlyName = $name }
  }
  function Drv([string]$pub, [string]$orig, [string]$prov, [string]$cls, [string]$ver) {
    [pscustomobject]@{ DriverName = $pub; OriginalName = $orig; ProviderName = $prov; ClassName = $cls; DriverVersion = $ver }
  }

  # 1. Supported Intel IDs and strict 4-hex boundary check.
  if ($SupportedIntelIds.Count -ne 19 -or $SupportedIntelIds -notcontains 'E440') { $fail += "expected 19 Intel IDs including E440, got $($SupportedIntelIds.Count)" }
  if ($KnownCatalogIds -notcontains '8086:A840') { $fail += '8086:A840 missing from known catalog IDs' }
  # An MT7927 on its vendor driver is still found when the proxy binding is gone.
  $mt7927Id = 'PCI\VEN_14C3&DEV_7927&SUBSYS_E0FE105B&REV_00\6&1'
  $picked = Resolve-RestoreTargetDevice @((Dev $mt7927Id 'mtkwecx' 'oem58.inf' 'MediaTek, Inc.')) @()
  if (-not $picked -or $picked.InstanceId -ne $mt7927Id) { $fail += '14C3:7927 not selected for restore' }
  foreach ($d in $SupportedIntelIds) {
    $id = "PCI\VEN_8086&DEV_$d&SUBSYS_00748086&REV_00\3&11583659&0&A3"
    $pci = Get-PciVendorDevice $id
    if (-not $pci -or $pci.Key -ne "8086:$d" -or $pci.HardwareId -ne "PCI\VEN_8086&DEV_$d") { $fail += "8086:$d did not parse" }
    $picked = Resolve-RestoreTargetDevice @((Dev $id 'Netwtw10' 'oem10.inf' 'Intel')) @()
    if (-not $picked -or $picked.InstanceId -ne $id) { $fail += "8086:$d not selected for restore" }
  }
  if ($null -ne (Get-PciVendorDevice 'PCI\VEN_8086&DEV_43F01&SUBSYS_00748086')) { $fail += '5-digit device ID DEV_43F01 parsed' }
  if ($null -ne (Get-PciVendorDevice 'PCI\VEN_8086&DEV_A8401&SUBSYS_00E48086')) { $fail += '5-digit device ID DEV_A8401 parsed' }
  if ($null -ne (Get-PciVendorDevice 'USB\VID_0BDA&PID_8812\1')) { $fail += 'USB ID parsed as PCI' }

  # Shared mock driver store.
  $store = @(
    (Drv 'oem10.inf' 'netwtw10.inf'        'Intel'                       'Net'          '01/10/2024 22.190.0.4'),
    (Drv 'oem11.inf' 'netwtw14.inf'        'Intel Corporation'           'Net'          '08/15/2024 23.80.0.7'),
    (Drv 'oem12.inf' 'netwtw12.inf'        'Killer'                      'Net'          '05/01/2024 23.50.0.6'),
    (Drv 'oem20.inf' 'rtwlane601.inf'      'Realtek Semiconductor Corp.' 'Net'          '04/01/2024 6001.16.126.300'),
    (Drv 'oem21.inf' 'rtwlane602.inf'      'Realtek Semiconductor Corp.' 'Net'          '09/01/2024 6001.16.150.100'),
    (Drv 'oem30.inf' 'mtkwl6ex.inf'        'MediaTek, Inc.'              'Net'          '06/01/2024 3.3.0.900'),
    (Drv 'oem31.inf' 'qcwlan64.inf'        'Qualcomm Technologies, Inc.' 'Net'          '06/01/2024 2.0.0.1000'),
    (Drv 'oem32.inf' 'bcmwl63a.inf'        'Broadcom'                    'Net'          '06/01/2024 7.77.119.0'),
    (Drv 'oem40.inf' 'ibtusb.inf'          'Intel Corporation'           'Bluetooth'    '09/01/2025 99.0.0.1'),
    (Drv 'oem42.inf' 'winawdl_regproxy.inf' 'winairdrop project'         'WinAwdlRadio' '03/01/2026 0.1.0.1'),
    (Drv 'oem43.inf' 'nekodrop-wlan.inf'   'winairdrop project'          'Net'          '03/01/2026 99.9.9.9'),
    (Drv 'oem5.inf'  'sensors.inf'         'Microsoft'                   'Sensor'       '01/01/2024 10.0.19041.1')
  )
  $pubProxy = @(Get-NekodropPublishedInfs $store)
  if ($pubProxy.Count -ne 2 -or $pubProxy -notcontains 'oem42.inf' -or $pubProxy -notcontains 'oem43.inf') {
    $fail += "nekodrop published INFs wrong: $($pubProxy -join ', ')"
  }

  # 2. Intel driver-store selection (newest version, Killer supported, Bluetooth and nekodrop ignored).
  $intelPkg = Select-VendorInfPackage @() $store '8086' 'C:\Windows' { param($p) $false } { param($p) '' }
  if ($intelPkg -ne 'C:\Windows\INF\oem11.inf') { $fail += "Intel store fallback picked '$intelPkg', want oem11.inf" }
  $killerOnly = @(
    (Drv 'oem12.inf' 'netwtw12.inf' 'Killer' 'Net' '05/01/2024 23.50.0.6'),
    (Drv 'oem21.inf' 'rtwlane602.inf' 'Realtek Semiconductor Corp.' 'Net' '09/01/2024 6001.16.150.100')
  )
  $killerPkg = Select-VendorInfPackage @() $killerOnly '8086' 'C:\Windows' { param($p) $false } { param($p) '' }
  if ($killerPkg -ne 'C:\Windows\INF\oem12.inf') { $fail += "Killer OEM Intel fallback picked '$killerPkg', want oem12.inf" }
  $rivetOnly = @((Drv 'oem13.inf' 'netwtw10.inf' 'Rivet Networks' 'Net' '05/01/2024 22.90.0.1'))
  $rivetPkg = Select-VendorInfPackage @() $rivetOnly '8086' 'C:\Windows' { param($p) $false } { param($p) '' }
  if ($rivetPkg -ne 'C:\Windows\INF\oem13.inf') { $fail += "Rivet Networks Intel fallback picked '$rivetPkg', want oem13.inf" }

  # 3. Realtek 10EC:C852 and 10EC:8922 selection and driver-store fallback (never picks Intel's package).
  $rtlDevs = @(
    (Dev 'PCI\VEN_10EC&DEV_8168&SUBSYS_86771043\4&1' 'rt640x64' 'oem9.inf' 'Realtek'),
    (Dev 'PCI\VEN_10EC&DEV_C852&SUBSYS_C85210EC\4&2' 'rtwlane602' 'oem21.inf' 'Realtek Semiconductor Corp.')
  )
  $pickedRtl = Resolve-RestoreTargetDevice $rtlDevs $pubProxy
  if (-not $pickedRtl -or $pickedRtl.InstanceId -notmatch 'DEV_C852') { $fail += 'Realtek 10EC:C852 not selected' }
  $rtw89Devs = @(
    (Dev 'PCI\VEN_10EC&DEV_8168&SUBSYS_86771043\4&1' 'rt640x64' 'oem9.inf' 'Realtek'),
    (Dev 'PCI\VEN_10EC&DEV_8922&SUBSYS_892210EC\4&2' 'rtwlane711' 'oem18.inf' 'Realtek Semiconductor Corp.')
  )
  $pickedRtw89 = Resolve-RestoreTargetDevice $rtw89Devs $pubProxy
  if (-not $pickedRtw89 -or $pickedRtw89.InstanceId -notmatch 'DEV_8922') { $fail += 'Realtek 10EC:8922 not selected' }
  $rtlPkg = Select-VendorInfPackage @() $store '10EC' 'C:\Windows' { param($p) $false } { param($p) '' }
  if ($rtlPkg -ne 'C:\Windows\INF\oem21.inf') { $fail += "Realtek store fallback picked '$rtlPkg', want oem21.inf" }
  $intelOnlyStore = @((Drv 'oem11.inf' 'netwtw14.inf' 'Intel Corporation' 'Net' '08/15/2024 23.80.0.7'))
  if ($null -ne (Select-VendorInfPackage @() $intelOnlyStore '10EC' 'C:\Windows' { param($p) $false } { param($p) '' })) {
    $fail += 'Realtek fallback selected an Intel driver package'
  }

  # 4. Other known vendor profiles (MediaTek, Qualcomm, Broadcom) and unknown vendor -> $null.
  if ((Select-VendorInfPackage @() $store '14C3' 'C:\Windows' { param($p) $false } { param($p) '' }) -ne 'C:\Windows\INF\oem30.inf') { $fail += 'MediaTek fallback failed' }
  if ((Select-VendorInfPackage @() $store '17CB' 'C:\Windows' { param($p) $false } { param($p) '' }) -ne 'C:\Windows\INF\oem31.inf') { $fail += 'Qualcomm fallback failed' }
  if ((Select-VendorInfPackage @() $store '14E4' 'C:\Windows' { param($p) $false } { param($p) '' }) -ne 'C:\Windows\INF\oem32.inf') { $fail += 'Broadcom fallback failed' }
  if ($null -ne (Select-VendorInfPackage @() $store '1AE0' 'C:\Windows' { param($p) $false } { param($p) '' })) { $fail += 'unknown vendor selected a driver package' }

  # 5. Unknown PCI device bound to WUDFRd + nekodrop's INF IS selected, while
  # unrelated WUDFRd PCI device (sensors.inf) is strictly ignored.
  $mixedDevs = @(
    (Dev 'PCI\VEN_8086&DEV_9D3A&SUBSYS_00008086\3&1' 'WUDFRd' 'oem5.inf' 'Microsoft' 'PCI Sensor'),
    (Dev 'PCI\VEN_14C3&DEV_7922&SUBSYS_7922103C\4&1' 'WUDFRd' 'oem42.inf' 'winairdrop project' 'WinAwdl Radio')
  )
  $pickedBound = Resolve-RestoreTargetDevice $mixedDevs $pubProxy
  if (-not $pickedBound -or $pickedBound.InstanceId -notmatch 'DEV_7922') { $fail += 'device bound to nekodrop proxy was not selected' }
  $sensorOnly = @((Dev 'PCI\VEN_8086&DEV_9D3A&SUBSYS_00008086\3&1' 'WUDFRd' 'oem5.inf' 'Microsoft' 'PCI Sensor'))
  if ($null -ne (Resolve-RestoreTargetDevice $sensorOnly $pubProxy)) { $fail += 'unrelated WUDFRd sensor device was wrongly selected' }
  $kdrvOnly = @((Dev 'PCI\VEN_1234&DEV_5678&SUBSYS_00001234\4&1' 'nekodrop-wlan' 'oem43.inf' 'winairdrop project' 'nekodrop WLAN'))
  if ($null -eq (Resolve-RestoreTargetDevice $kdrvOnly $pubProxy)) { $fail += 'device bound to nekodrop-wlan was not selected' }
  $provOnly = @((Dev 'PCI\VEN_1234&DEV_5679&SUBSYS_00001234\4&1' 'WUDFRd' 'oem99.inf' 'winairdrop project' 'WinAwdl Radio'))
  if ($null -eq (Resolve-RestoreTargetDevice $provOnly @())) { $fail += 'device with winairdrop project provider was not selected' }
  $failedBind = @((Dev 'PCI\VEN_1234&DEV_567A&SUBSYS_00001234\4&1' '' 'oem42.inf' 'winairdrop project' 'WinAwdl Radio'))
  if ($null -eq (Resolve-RestoreTargetDevice $failedBind $pubProxy)) { $fail += 'device with failed proxy bind (empty service, our INF/provider) was not selected' }
  $vendorBound = @((Dev 'PCI\VEN_1234&DEV_567B&SUBSYS_00001234\4&1' 'VendorWlan' 'oem42.inf' 'winairdrop project' 'Vendor WLAN'))
  if ($null -ne (Resolve-RestoreTargetDevice $vendorBound $pubProxy)) { $fail += 'device running an unrelated vendor service was wrongly selected' }

  # 6. Precedence: vendor-inf.txt > service.json > driver store, plus poisoned
  # VendorInf (#12) and untrusted path rejection.
  $mockFiles = @{
    'C:\Windows\INF\oem77.inf' = '[Version] Provider = %INTEL%'
    'C:\Windows\INF\oem78.inf' = '[Version] Provider = %INTEL%'
    'C:\Windows\INF\oem79.inf' = '[Version] Provider = "winairdrop project" ; winawdl_regproxy'
    'C:\Windows\INF\oem80.inf' = '[Strings] ServiceDesc = "nekodrop-wlan driver"'
    'C:\Windows\INF\oem42.inf' = '[Version] Provider = %BENIGN%'
    'C:\Temp\evil.inf'         = '[Version] Provider = %INTEL%'
  }
  $existsFn = { param($p) $mockFiles.ContainsKey($p) }
  $readFn   = { param($p) if ($mockFiles.ContainsKey($p)) { $mockFiles[$p] } else { '' } }
  $p1 = Select-VendorInfPackage @('C:\Windows\INF\oem77.inf', 'C:\Windows\INF\oem78.inf') $store '8086' 'C:\Windows' $existsFn $readFn
  if ($p1 -ne 'C:\Windows\INF\oem77.inf') { $fail += "vendor-inf.txt did not win over service.json: got '$p1'" }
  $p2 = Select-VendorInfPackage @('C:\Windows\INF\oem79.inf', 'C:\Windows\INF\oem78.inf') $store '8086' 'C:\Windows' $existsFn $readFn
  if ($p2 -ne 'C:\Windows\INF\oem78.inf') { $fail += "poisoned winawdl_regproxy INF was not rejected: got '$p2'" }
  $p3 = Select-VendorInfPackage @('C:\Windows\INF\oem79.inf', 'C:\Windows\INF\oem80.inf') $store '8086' 'C:\Windows' $existsFn $readFn
  if ($p3 -ne 'C:\Windows\INF\oem11.inf') { $fail += "all-poisoned recorded INFs did not fall back to store: got '$p3'" }
  $p4 = Select-VendorInfPackage @('C:\Windows\INF\oem42.inf') $store '8086' 'C:\Windows' $existsFn $readFn
  if ($p4 -ne 'C:\Windows\INF\oem11.inf') { $fail += "published proxy oem42.inf was not rejected: got '$p4'" }
  $p5 = Select-VendorInfPackage @('C:\Temp\evil.inf', 'C:\Windows\INF\..\Temp\evil.inf') $store '8086' 'C:\Windows' $existsFn $readFn
  if ($p5 -ne 'C:\Windows\INF\oem11.inf') { $fail += "untrusted VendorInf path outside %windir%\INF was not rejected: got '$p5'" }
  $p6 = Select-VendorInfPackage @('oem77.inf') $store '8086' 'C:\Windows' $existsFn $readFn
  if ($p6 -ne 'C:\Windows\INF\oem77.inf') { $fail += "bare leaf vendor-inf.txt entry did not resolve: got '$p6'" }
  $p7 = Select-VendorInfPackage @('oem42.inf', 'oem79.inf') $store '8086' 'C:\Windows' $existsFn $readFn
  if ($p7 -ne 'C:\Windows\INF\oem11.inf') { $fail += "bare leaf poisoned proxy INF was not rejected: got '$p7'" }

  # 7. Windows 10: the store read from INF files (no pnputil /format xml).
  $mtk = ConvertFrom-InfText ("[Version]`r`nSignature=`"`$Windows NT`$`"`r`nClass=Net ; network`r`nProvider=%MTK%`r`nDriverVer=07/12/2024,5.4.0.3049`r`n[MTK.NTamd64]`r`n%Desc%=Install,PCI\VEN_14C3&DEV_7922&SUBSYS_59111A3B`r`n[Strings]`r`nMTK=`"MediaTek, Inc.`"") 'oem12.inf'
  if (-not $mtk -or $mtk.ProviderName -ne 'MediaTek, Inc.' -or $mtk.ClassName -ne 'Net' -or $mtk.OriginalName -ne '' -or
      (Parse-DriverVersion $mtk.DriverVersion) -ne [version]'5.4.0.3049') { $fail += "MediaTek INF fields: $($mtk | Out-String)" }
  $mt02 = ConvertFrom-InfText "[Version]`nClass=Net`nProvider=`"MediaTek, Inc.`"`nDriverVer=01/01/2026,9.0.0.0`n[M]`n%D%=I,PCI\VEN_14C3&DEV_7902" 'oem13.inf'
  $ours = ConvertFrom-InfText "[Version]`nClass=WinAwdlRadio`nProvider=%Provider%`n[Strings]`nProvider=`"winairdrop project`"`n; winawdl_regproxy" 'oem88.inf'
  if ($ours.OriginalName -ne 'winawdl_regproxy.inf' -or $ours.ProviderName -ne 'winairdrop project') { $fail += 'our proxy INF not recognized from its text' }
  $infStore = @($mtk, $mt02, $ours)
  if (@(Get-NekodropPublishedInfs $infStore) -join ',' -ne 'oem88.inf') { $fail += 'our published proxy INF not found in an INF-file store' }
  $pick = Select-VendorInfPackage @() $infStore '14C3' 'C:\Windows' { param($p) $false } { param($p) '' } -HardwareId 'PCI\VEN_14C3&DEV_7922'
  if ($pick -ne 'C:\Windows\INF\oem12.inf') { $fail += "MT7922 package from INF files not picked (a newer MT7902 one must not win): got '$pick'" }
  if ($null -ne (Select-VendorInfPackage @() @($mt02, $ours) '14C3' 'C:\Windows' { param($p) $false } { param($p) '' } -HardwareId 'PCI\VEN_14C3&DEV_7922')) { $fail += 'a package for another chip was picked' }

  # 8. USB adapters (TP-Link RTL8832CU, 2357:0150): parsing, WinUSB binding and
  #    vendor hand-back, with the same 4-hex boundary.
  $usbId = 'USB\VID_2357&PID_0150\00E04C000001'
  $usb = Get-UsbVendorDevice $usbId
  if (-not $usb -or $usb.Key -ne '2357:0150' -or $usb.HardwareId -ne 'USB\VID_2357&PID_0150') { $fail += '2357:0150 did not parse as USB' }
  if ($null -ne (Get-UsbVendorDevice 'USB\VID_2357&PID_01500\1')) { $fail += '5-digit PID_01500 parsed as USB' }
  if ($null -ne (Get-UsbVendorDevice 'PCI\VEN_10EC&DEV_C852\1')) { $fail += 'PCI ID parsed as USB' }
  if ((Get-BusVendorDevice $usbId).Key -ne '2357:0150') { $fail += 'bus-agnostic parse missed the USB adapter' }
  if ((Get-BusVendorDevice 'PCI\VEN_10EC&DEV_C852\1').Key -ne '10EC:C852') { $fail += 'bus-agnostic parse missed the PCI card' }
  # Bound to WinUSB with our package -> selected; on the vendor driver -> found
  # by its known ID; an unrelated WinUSB gadget -> ignored.
  $usbStore = @((Drv 'oem44.inf' 'nekodrop_winusb.inf' 'winairdrop project' 'USBDevice' '03/01/2026 0.1.0.1'))
  $usbPub = @(Get-NekodropPublishedInfs $usbStore)
  if ($usbPub -join ',' -ne 'oem44.inf') { $fail += 'WinUSB published INF not found' }
  $usbBound = Dev $usbId 'WinUSB' 'oem44.inf' 'winairdrop project' 'TP-Link RTL8832CU (WinUSB)'
  $pickedUsb = Resolve-RestoreTargetDevice @($usbBound) $usbPub
  if (-not $pickedUsb -or $pickedUsb.InstanceId -ne $usbId) { $fail += 'USB adapter bound to WinUSB was not selected' }
  $usbVendor = Dev $usbId 'rtwlanu' 'oem43.inf' 'TP-Link' 'TP-Link RTL8832CU'
  $pickedUsbVendor = Resolve-RestoreTargetDevice @($usbVendor) @()
  if (-not $pickedUsbVendor -or $pickedUsbVendor.InstanceId -ne $usbId) { $fail += 'USB adapter on its vendor driver was not selected by ID' }
  $usbGadget = Dev 'USB\VID_1234&PID_5678\1' 'WinUSB' 'oem60.inf' 'Microsoft' 'Some WinUSB gadget'
  if ($null -ne (Resolve-RestoreTargetDevice @($usbGadget) @())) { $fail += 'an unrelated WinUSB gadget was wrongly selected' }
  # Vendor hand-back: the TP-Link (or Realtek) Net package, never our WinUSB one.
  $usbVendorStore = @(
    (Drv 'oem43.inf' 'netrtwlanu.inf' 'TP-Link' 'Net' '06/01/2024 10.0.0.1'),
    (Drv 'oem44.inf' 'nekodrop_winusb.inf' 'winairdrop project' 'USBDevice' '03/01/2026 0.1.0.1')
  )
  $usbPkg = Select-VendorInfPackage @() $usbVendorStore '2357' 'C:\Windows' { param($p) $false } { param($p) '' } -HardwareId 'USB\VID_2357&PID_0150'
  if ($usbPkg -ne 'C:\Windows\INF\oem43.inf') { $fail += "TP-Link USB vendor fallback picked '$usbPkg', want oem43.inf" }
  $usbRealtekStore = @((Drv 'oem45.inf' 'netrtwlanu.inf' 'Realtek Semiconductor Corp.' 'Net' '06/01/2024 10.0.0.2'))
  $usbRtlPkg = Select-VendorInfPackage @() $usbRealtekStore '2357' 'C:\Windows' { param($p) $false } { param($p) '' }
  if ($usbRtlPkg -ne 'C:\Windows\INF\oem45.inf') { $fail += "Realtek USB vendor fallback picked '$usbRtlPkg', want oem45.inf" }
  $winusbInf = ConvertFrom-InfText "[Version]`nClass=USBDevice`nProvider=%Provider%`nCatalogFile=nekodrop_winusb.cat`n[Strings]`nProvider=`"winairdrop project`"`n; nekodrop_winusb" 'oem44.inf'
  if ($winusbInf.OriginalName -ne 'nekodrop_winusb.inf' -or $winusbInf.ProviderName -ne 'winairdrop project') { $fail += 'our WinUSB INF not recognized from its text' }
  # The Realtek RTL8821CU USB adapter (0BDA:C820, MI_02 WLAN function).
  $usb8821Id = 'USB\VID_0BDA&PID_C820&MI_02\7&1D92DF5B&0&0002'
  $usb8821 = Get-UsbVendorDevice $usb8821Id
  if (-not $usb8821 -or $usb8821.Key -ne '0BDA:C820' -or $usb8821.HardwareId -ne 'USB\VID_0BDA&PID_C820') { $fail += '0BDA:C820 did not parse as USB' }
  if ($KnownUsbCatalogIds -notcontains '0BDA:C820') { $fail += '0BDA:C820 missing from the known USB catalog' }
  if (-not $VendorProfiles.ContainsKey('0BDA')) { $fail += '0BDA USB vendor profile missing' }

  if ($fail) { $fail | ForEach-Object { Write-Host "FAIL $_" }; exit 1 }
  Write-Host 'restore.ps1 self-test: target resolution, multi-vendor driver selection and poisoned-INF guards passed'
  exit 0
}

# --------------------------------------------------------------- elevation
# What "#Requires -RunAsAdministrator" did, before anything is written.
$isAdmin = ([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole(
  [Security.Principal.WindowsBuiltInRole]::Administrator)
if (-not $isAdmin) {
  Write-Host 'restore.ps1 needs administrator rights: run it from an administrator PowerShell, or double-click restore.cmd.'
  exit 1
}

$state = Join-Path $env:ProgramData 'nekodrop'
New-Item -ItemType Directory -Force $state | Out-Null
if ((Get-Item -LiteralPath $state -Force).Attributes -band [IO.FileAttributes]::ReparsePoint) {
  throw "Refusing reparse point: $state"
}
$restoreLog = Join-Path $state 'restore.log'
if ((Test-Path -LiteralPath $restoreLog) -and ((Get-Item -LiteralPath $restoreLog -Force).Attributes -band [IO.FileAttributes]::ReparsePoint)) {
  throw "Refusing reparse point: $restoreLog"
}
Start-Transcript $restoreLog -Force | Out-Null

'1. Stopping nekodrop'
$svc = Get-Service NekoDropService -ErrorAction SilentlyContinue
if ($svc) {
  Stop-Service NekoDropService -Force -ErrorAction SilentlyContinue
  Set-Service NekoDropService -StartupType Disabled
  '   service stopped and disabled'
}
Get-Process nekodrop-radio, nekodrop-radio-rtl, nekodrop-radio-rtw89, nekodrop-radio-mt, nekodrop-radio-mtk, awdld -ErrorAction SilentlyContinue | Stop-Process -Force
Get-CimInstance Win32_Process -Filter "Name='python.exe'" |
  Where-Object { $_.CommandLine -like '*airdrop*engine.py*' } |
  ForEach-Object { Stop-Process -Id $_.ProcessId -Force -ErrorAction SilentlyContinue }

'2. Giving the Wi-Fi card back to its vendor driver'
$storeDrivers = @(Get-DriverStore)
$nekodropInfs = @(Get-NekodropPublishedInfs $storeDrivers)

$presentCards = @(Get-PnpDevice -PresentOnly | Where-Object { $_ -and (Get-BusVendorDevice $_.InstanceId) })
$cardCandidates = foreach ($p in $presentCards) {
  $busInfo = Get-BusVendorDevice $p.InstanceId
  $svcName = "$($p.Service)".Trim()
  $needProps = ($ProxyServices -contains $svcName) -or ($KnownCatalogIds -contains $busInfo.Key) -or
               ($KnownUsbCatalogIds -contains $busInfo.Key) -or
               ("$($p.Class)" -in 'WinAwdlRadio', 'USBDevice', 'Net', 'Unknown', '')
  if (-not $needProps) { continue }
  $propSvc = (Get-PnpDeviceProperty -InstanceId $p.InstanceId -KeyName DEVPKEY_Device_Service -ErrorAction SilentlyContinue).Data
  $propInf = (Get-PnpDeviceProperty -InstanceId $p.InstanceId -KeyName DEVPKEY_Device_DriverInfPath -ErrorAction SilentlyContinue).Data
  $propProv = (Get-PnpDeviceProperty -InstanceId $p.InstanceId -KeyName DEVPKEY_Device_DriverProvider -ErrorAction SilentlyContinue).Data
  [pscustomobject]@{
    InstanceId     = $p.InstanceId
    FriendlyName   = $p.FriendlyName
    Status         = $p.Status
    Service        = $(if ($propSvc) { "$propSvc" } else { $svcName })
    DriverInfPath  = $(if ($propInf) { "$propInf" } else { '' })
    DriverProvider = $(if ($propProv) { "$propProv" } else { '' })
  }
}
# Step 3 runs with or without a card: a card already back on its vendor driver
# (or taken out) still left nekodrop's packages in the driver store (#72).
$removePackages = {
  '3. Removing nekodrop''s driver packages'
  try {
    @(Get-DriverStore) |
      Where-Object { [IO.Path]::GetFileName("$($_.OriginalName)".Trim()) -in $ProxyInfNames } |
      ForEach-Object { pnputil /delete-driver $_.DriverName /uninstall /force | Out-Null; "   removed $($_.OriginalName) ($($_.DriverName))" }
  } catch { }
}
$dev = Resolve-RestoreTargetDevice $cardCandidates $nekodropInfs
if (-not $dev) {
  '   no Wi-Fi card nekodrop knows or holds is present; nothing to give back'
  & $removePackages
} else {
  $busInfo = Get-BusVendorDevice $dev.InstanceId
  $profile = Get-VendorProfile $busInfo.VendorId
  "   card: $($dev.InstanceId), now $($dev.FriendlyName) ($($dev.Status))"
  # Vendor package: the one nekodrop recorded before taking the card (validated
  # so a poisoned proxy INF is never reused), else the newest matching Net
  # package in the driver store for this card's vendor.
  $recorded = @()
  foreach ($f in (Join-Path $state 'vendor-inf.txt'), (Join-Path $state 'service.json')) {
    if (-not (Test-Path -LiteralPath $f)) { continue }
    $text = Get-Content -LiteralPath $f -Raw -ErrorAction SilentlyContinue
    if ($f -like '*.json') { try { $text = ($text | ConvertFrom-Json).VendorInf } catch { $text = $null } }
    if ($text) { $recorded += $text.Trim() }
  }
  $vendor = Select-VendorInfPackage $recorded $storeDrivers $busInfo.VendorId $env:windir -HardwareId $busInfo.HardwareId
  $bound = $false
  if ($vendor) {
    "   binding $vendor"
    $hwid = $busInfo.HardwareId
    # INSTALLFLAG_FORCE: the vendor's INF ranks higher anyway, but the proxy is bound now.
    $job = Start-Job -ScriptBlock {
      param($h, $v)
      Add-Type -Namespace NekoRestore -Name NewDev -MemberDefinition @'
[System.Runtime.InteropServices.DllImport("newdev.dll", CharSet = System.Runtime.InteropServices.CharSet.Unicode, SetLastError = true)]
public static extern bool UpdateDriverForPlugAndPlayDevicesW(System.IntPtr hwnd, string hardwareId, string infPath, uint flags, out bool reboot);
'@
      $r = $false
      [NekoRestore.NewDev]::UpdateDriverForPlugAndPlayDevicesW([IntPtr]::Zero, $h, $v, 1, [ref]$r)
    } -ArgumentList $hwid, $vendor
    # The call has been seen to block for minutes: wait at most 90 s, then check.
    if (Wait-Job $job -Timeout 90) { $bound = [bool](Receive-Job $job | Select-Object -Last 1) }
    Remove-Job $job -Force -ErrorAction SilentlyContinue
  } else {
    "   $($profile.Name)'s driver package was not found in the driver store"
  }

  & $removePackages

  # If the bind did not take, let Plug and Play choose again: with nekodrop's
  # packages gone, the vendor's is the best match left.
  $now = Get-PnpDevice -InstanceId $dev.InstanceId -ErrorAction SilentlyContinue
  $service = (Get-PnpDeviceProperty -InstanceId $dev.InstanceId -KeyName DEVPKEY_Device_Service -ErrorAction SilentlyContinue).Data
  if (-not $bound -or $service -in $ProxyServices) {
    '   re-detecting the card'
    pnputil /remove-device $dev.InstanceId | Out-Null
    pnputil /scan-devices | Out-Null
    Start-Sleep 5
  }
}

'4. Saved Wi-Fi networks'
# The service backs up Windows' saved networks before taking the card; add
# back any the Wi-Fi interface lacks now (it can come back under a new GUID).
$backupRoot = Join-Path $state 'wlan-backup'
$backup = $null
if ($dev -and (Test-Path -LiteralPath $backupRoot)) {
  Start-Service WlanSvc -ErrorAction SilentlyContinue
  for ($i = 0; $i -lt 30; $i++) {
    $adapters = @(Get-NetAdapter -Physical -ErrorAction SilentlyContinue | Where-Object { $_.PnPDeviceID -eq $dev.InstanceId -and $_.Status -ne 'Not Present' })
    if ($adapters.Count -eq 1) { break }
    Start-Sleep 1
  }
  if ($adapters.Count -eq 1) {
    $wifi = $adapters[0]
    # The primary backup remains flat. A second owner's snapshot is stored in a subdirectory.
    $folders = @(Get-Item -LiteralPath $backupRoot) + @(Get-ChildItem -LiteralPath $backupRoot -Directory | Where-Object { $_.Name -match '^[A-Fa-f0-9]{64}$' })
    foreach ($folder in $folders) {
      if ($folder.Attributes -band [IO.FileAttributes]::ReparsePoint) { continue }
      try { $index = Get-Content -LiteralPath (Join-Path $folder.FullName 'index.json') -Raw -Encoding UTF8 -ErrorAction Stop | ConvertFrom-Json -ErrorAction Stop } catch { continue }
      if (Test-WlanBackupOwner $index $dev.InstanceId $wifi.InterfaceGuid) { $backup = $folder.FullName; break }
    }
  }
}
if ($backup) {
  # The interface's own profiles, read back through netsh (its text output is localized).
  $tmp = Join-Path $state 'wlan-current'
  Remove-Item $tmp -Recurse -Force -ErrorAction SilentlyContinue
  New-Item -ItemType Directory -Force $tmp | Out-Null
  netsh wlan export profile interface="$($wifi.Name)" folder="$tmp" | Out-Null
  $have = @(Get-ChildItem $tmp -Filter *.xml | ForEach-Object { try { ([xml](Get-Content $_.FullName -Raw)).WLANProfile.name } catch { } })
  Remove-Item $tmp -Recurse -Force -ErrorAction SilentlyContinue
  $added = 0
  foreach ($f in Get-ChildItem $backup -Filter *.xml) {
    try { $name = ([xml](Get-Content $f.FullName -Raw)).WLANProfile.name } catch { continue }
    if ($have -contains $name) { continue }
    netsh wlan add profile filename="$($f.FullName)" interface="$($wifi.Name)" user=all | Out-Null
    if ($LASTEXITCODE -eq 0) { $added++ }
  }
  "   restored $added saved network(s)"
} else {
  '   no matching backup or Windows WLAN interface for this card'
}

'5. Network'
Get-NetAdapter -Name nekodrop -ErrorAction SilentlyContinue | Disable-NetAdapter -Confirm:$false -ErrorAction SilentlyContinue
Set-Service WlanSvc -StartupType Automatic -ErrorAction SilentlyContinue
Start-Service WlanSvc -ErrorAction SilentlyContinue

''
$after = if ($dev) {
  Get-PnpDevice -PresentOnly -ErrorAction SilentlyContinue | Where-Object { $_.InstanceId -eq $dev.InstanceId } | Select-Object -First 1
}
if (-not $after -and $dev) {
  $after = Get-PnpDevice -PresentOnly -ErrorAction SilentlyContinue | Where-Object {
    $busInfo -and (Get-BusVendorDevice $_.InstanceId) -and (Get-BusVendorDevice $_.InstanceId).Key -eq $busInfo.Key
  } | Select-Object -First 1
}
if ($after) {
  $afterBus = Get-BusVendorDevice $after.InstanceId
  $afterProfile = Get-VendorProfile $(if ($afterBus) { $afterBus.VendorId } else { '' })
  $service = (Get-PnpDeviceProperty -InstanceId $after.InstanceId -KeyName DEVPKEY_Device_Service -ErrorAction SilentlyContinue).Data
  "Wi-Fi card: $($after.FriendlyName), driver service $service, status $($after.Status)"
  if ($service -in $ProxyServices) {
    if ($afterProfile.VendorId -eq '8086') {
      'The card is still not on Intel''s driver. Restart the PC; if Wi-Fi is still missing, install Intel''s Wi-Fi driver from intel.com or Windows Update.'
    } else {
      "The card is still not on $($afterProfile.Name)'s driver. Restart the PC; if Wi-Fi is still missing, install $($afterProfile.Name)'s Wi-Fi driver from $($afterProfile.DownloadHint)."
    }
  } else {
    'Done: Windows Wi-Fi is back. A restart is not needed, but does no harm.'
  }
}
if ($Uninstall) {
  $un = Join-Path $env:ProgramFiles 'nekodrop\uninstall.ps1'
  if (Test-Path $un) { 'Uninstalling nekodrop'; & $un }
}
Stop-Transcript | Out-Null
