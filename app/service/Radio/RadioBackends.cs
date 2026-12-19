// SPDX-License-Identifier: GPL-2.0-only
namespace NekoDrop.Service;

/*
 * How the service starts a card's radio, in three layers (docs/ALPHA-ARCHITECTURE.md):
 *
 *   Supervisor ── asks ──> IChipModule (adapter layer: one per chip family, same shape for all)
 *                              │  Adapt(): per-chip tuning of the start (channel, width, HE80)
 *                              │  Traits:  per-chip behaviour the Supervisor follows (stop, scans, panel hints…)
 *                              v
 *                          IVendorBackend (one per vendor: Intel, MediaTek, Realtek)
 *                              │  BuildArgs(): the vendor's radio command-line grammar
 *                              v
 *                          radio daemon (radio\*.exe), speaking winawdl's radio pipe to awdld
 *
 * RadioBackends creates a vendor's backend only when a card of that vendor is
 * detected (or picked by hand), so the service never builds the others.
 */

/// <summary>Who makes the card; one backend each.</summary>
public enum RadioVendor { Intel, MediaTek, Realtek }

/// <summary>Chip families: each has exactly one chip module (adapter).</summary>
public enum ChipKind
{
    /// <summary>Intel 22000 / AX210 / Bz families: nekodrop-radio.exe (iwxradio, from ForbiddenItlwm).</summary>
    Iwx,
    /// <summary>Realtek RTL8852CE / RTL8822CE / RTL8852BE: winawdl's devourer radio, nekodrop-radio-rtl.exe. Monitor and inject only.</summary>
    Rtl8852,
    /// <summary>Realtek RTL8821CE (10EC:C821, Jaguar2 C8821C, 1T1R): the same devourer radio
    /// over the register proxy, nekodrop-radio-rtl.exe. Monitor and inject only.</summary>
    Rtl8821,
    /// <summary>Realtek RTL8832CU (USB, C8852C die): the same devourer radio over WinUSB,
    /// nekodrop-radio-rtl.exe --usb vid:pid. Monitor and inject only.</summary>
    Rtl8852Usb,
    /// <summary>Realtek RTL8821CU (USB, 0BDA:C820, Jaguar2 C8821C, 1T1R): the RTL devourer radio
    /// over WinUSB, nekodrop-radio-rtl.exe --usb vid:pid. Monitor and inject only.</summary>
    Rtl8821Usb,
    /// <summary>Realtek RTL8922AE: nekodrop-radio-rtw89.exe (rtw89radio/). Monitor and inject only.</summary>
    Rtw89,
    /// <summary>MediaTek MT7902: nekodrop-radio-mt.exe (mtradio/, from Linux mt76), 5 GHz host station.</summary>
    Mt7902,
    /// <summary>MediaTek MT7925 / AMD RZ717: nekodrop-radio-mt.exe --mt7925 (Connac3 path), 5 GHz host station.</summary>
    Mt7925,
    /// <summary>MediaTek MT7922 / MT7921 (RZ616 / RZ608): nekodrop-radio-mtk.exe (mtkradio/).</summary>
    Mt792x,
    /// <summary>MediaTek MT7927 / AMD RZ738: nekodrop-radio-mt.exe --mt7927 (MT7925 path, MT7927 rings and bands). On demand.</summary>
    Mt7927,
}

/// <summary>What a card's start needs. Chip modules adapt it; the vendor backend turns it into a command line.</summary>
/// <param name="Profile">the card (CardCatalog): IDs, capabilities, and RadioFamily when chosen by hand</param>
/// <param name="Channel">the AWDL channel to start on (6, 44 or 149)</param>
/// <param name="Country">two letters learned from a peer or a network, "" if none</param>
/// <param name="StaConf">the Wi-Fi station's config file (Concurrent mode), or null</param>
/// <param name="Aggregate">A-MPDU sending (always true from the service since 0.1.35)</param>
/// <param name="FastUnlock">experimental fast passive-channel unlock is on in the settings</param>
/// <param name="CoexPlan">experimental coexistence plan is on</param>
/// <param name="BtCoexBalanced">balanced Bluetooth coexistence (always true from the service since 0.1.37)</param>
/// <param name="HighThroughput">the high-throughput setting (radio --he80, awdld -H)</param>
/// <param name="Ax201SofNarrow149">AX201 SoF/HR2 runs channel 149 at 20 MHz (on unless opted out)</param>
public sealed record RadioStart(AdapterProfile Profile, int Channel, string Country, string? StaConf,
                                bool Aggregate, bool FastUnlock, bool CoexPlan = false, bool BtCoexBalanced = false,
                                bool HighThroughput = false, bool Ax201SofNarrow149 = false)
{
    /// <summary>20 MHz on 2.4 GHz, 80 MHz on 5 GHz.</summary>
    public int Width { get; init; } = Channel <= 14 ? 20 : 80;
    /// <summary>Set by a chip module that narrowed the start: awdld must not advertise HE80.</summary>
    public bool AwdlHe80Off { get; init; }

    /// <summary>A country the firmware can use: two letters, not "ZZ" (unknown) or "00" (world).</summary>
    public string? FirmwareCountry => Country is { Length: 2 } c && c != "ZZ" && c != "00" ? c : null;
}

/// <summary>The experimental Settings options that depend on what the card's radio can do.</summary>
[Flags]
public enum RadioOptions
{
    None = 0,
    /// <summary>radio --fast-unlock</summary>
    FastUnlock = 1,
    /// <summary>radio --coex-plan</summary>
    CoexPlan = 2,
    /// <summary>radio --he80 and awdld -H -M 1500</summary>
    HighThroughput = 4,
    /// <summary>sta.conf ba=1 (Intel only; the MediaTek stations always have it) and tap_writers=1 (every station)</summary>
    DataPlaneAccel = 8,
    /// <summary>sta.conf he=1 (Intel station only; the MediaTek stations are not Wi-Fi 6 capable)</summary>
    StationWifi6 = 16,
}

/// <summary>How the service stops a chip's radio so the card is safe to hand back.</summary>
public enum RadioStop
{
    /// <summary>"quit" on stdin, wait 6 s, a non-zero exit marks the stop unclean (firmware/DMA reset in the radio).</summary>
    QuitCheckExit,
    /// <summary>"quit" on stdin, wait 6 s (orderly WFDMA/firmware power-down).</summary>
    Quit,
    /// <summary>Exits by itself once awdld drops the pipe: wait 3 s, then the exit code counts.</summary>
    ExitsOnPipeClose,
    /// <summary>Terminated.</summary>
    Kill,
}

/// <summary>
/// Per-chip behaviour the Supervisor follows instead of testing card kinds.
/// Every flag defaults to "an ordinary card", so a chip module names only its differences.
/// </summary>
public sealed record ChipTraits
{
    public RadioStop Stop { get; init; } = RadioStop.Kill;
    /// <summary>"firmware/DMA error:" in the first 30 s is an early firmware fault (Intel #50, #53).</summary>
    public bool EarlyFirmwareFault { get; init; }
    /// <summary>A full scan takes the radio off AWDL for ~10 s (MT792x #54, #56): background scans
    /// ("scan-bg"), backed-off automatic scans, and no auto-join right after AirDrop use.</summary>
    public bool SlowScan { get; init; }
    /// <summary>The radio takes "panel-open" / "panel-closed" on stdin (it keeps the card awake while the panel shows).</summary>
    public bool PanelHints { get; init; }
    /// <summary>A failed start puts the vendor driver back at once (MT7925).</summary>
    public bool RestoreDriverOnFailedStart { get; init; }
    /// <summary>Silent passive 5 GHz channels may fall back to another channel.</summary>
    public bool PassiveChannelFallback { get; init; } = true;
    /// <summary>The radio prints the card's validated factory MAC (MT7925 / MT7927 NIC_CAPA).</summary>
    public bool ReportsFirmwareMac { get; init; }
    /// <summary>The station and AWDL can switch modes in the running radio, without a restart (MT7925).</summary>
    public bool LiveStationModeSwitch { get; init; }
    /// <summary>A running Wi-Fi scan is let finish before the radio stops (MT7921/MT7922, #54).</summary>
    public bool FinishScanBeforeStop { get; init; }
    /// <summary>The radio receives one spatial stream, so awdld must not announce two: a peer's
    /// two-stream frames are all lost and only its slow retries arrive (MT7902, #354).</summary>
    public bool SingleStream { get; init; }
}

/// <summary>
/// The adapter in front of a vendor backend: one per chip family, all in this
/// one shape. Card-specific tuning and behaviour live here and nowhere else.
/// </summary>
public interface IChipModule
{
    ChipKind Kind { get; }
    RadioVendor Vendor { get; }
    /// <summary>The daemon's file name in the install folder's radio\ directory.</summary>
    string ExeName { get; }
    ChipTraits Traits { get; }
    /// <summary>The experimental options this chip's radio, or the awdld beside it, acts on.</summary>
    RadioOptions Supported(AdapterProfile profile);
    /// <summary>The channel this chip actually starts on when `channel` is asked for.</summary>
    int ChannelFor(int channel, string? country) => channel;
    /// <summary>Per-chip tuning of a start, before the vendor backend builds the command line.</summary>
    RadioStart Adapt(RadioStart s) => s;
    /// <summary>Chip-only flags; the vendor backend places them in its grammar.</summary>
    IEnumerable<string> ChipArgs(RadioStart s) => [];
    /// <summary>The radio takes --he80 for this start (MediaTek grammar).</summary>
    bool TakesHe80(RadioStart s) => false;
    /// <summary>awdld advertises HE80 exactly when the radio got --he80 (otherwise it follows the setting).</summary>
    bool AwdlHe80FollowsRadio => false;
}

/// <summary>One vendor's radio command-line grammar and its chip modules.</summary>
public interface IVendorBackend
{
    RadioVendor Vendor { get; }
    /// <summary>PCI vendor ID ("8086").</summary>
    string VendorId { get; }
    /// <summary>PCI vendor IDs of adapters shipping this vendor's chips (e.g. ITTIM "0B48" for MT7922).</summary>
    IReadOnlyList<string> PciVendorIds => [VendorId];
    /// <summary>USB vendor IDs of the adapters this vendor's chips ship in: the brand's VID
    /// ("2357" for TP-Link), which is not the chip maker's PCI vendor ID.</summary>
    IReadOnlyList<string> UsbVendorIds => [];
    IReadOnlyList<IChipModule> Chips { get; }
    /// <summary>Its command line. Pass only options the daemon accepts: unknown ones make it exit with status 2.</summary>
    IReadOnlyList<string> BuildArgs(IChipModule chip, RadioStart s);
}

/// <summary>The vendor backends, each created the first time a card of that vendor needs it.</summary>
public static class RadioBackends
{
    static readonly Dictionary<RadioVendor, Lazy<IVendorBackend>> Vendors = new()
    {
        [RadioVendor.Intel] = new(() => new IntelBackend()),
        [RadioVendor.MediaTek] = new(() => new MediaTekBackend()),
        [RadioVendor.Realtek] = new(() => new RealtekBackend()),
    };

    public static RadioVendor VendorOf(ChipKind chip) => chip switch
    {
        ChipKind.Iwx => RadioVendor.Intel,
        ChipKind.Rtl8852 or ChipKind.Rtl8821 or ChipKind.Rtl8852Usb or ChipKind.Rtl8821Usb or ChipKind.Rtw89 => RadioVendor.Realtek,
        ChipKind.Mt7902 or ChipKind.Mt7925 or ChipKind.Mt792x or ChipKind.Mt7927 => RadioVendor.MediaTek,
        _ => throw new NotSupportedException($"no vendor for chip {chip}"),
    };

    public static IVendorBackend Vendor(RadioVendor vendor) => Vendors[vendor].Value;
    public static IVendorBackend Vendor(ChipKind chip) => Vendor(VendorOf(chip));

    public static IChipModule Chip(ChipKind chip) =>
        Vendor(chip).Chips.FirstOrDefault(c => c.Kind == chip) ?? throw new NotSupportedException($"no chip module for {chip}");

    /// <summary>The chip module of a card (NPP-Radio v1 plugin module or built-in chip).</summary>
    public static IChipModule Module(this AdapterProfile profile) => profile.PluginModule ?? Chip(profile.Chip);

    /// <summary>Which vendor backends exist so far (self-test: only the detected vendor's).</summary>
    public static IEnumerable<RadioVendor> LoadedVendors => Vendors.Where(v => v.Value.IsValueCreated).Select(v => v.Key);
}
