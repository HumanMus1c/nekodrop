// SPDX-License-Identifier: GPL-2.0-only
namespace NekoDrop.Service;

/// <summary>
/// What a card family can do in nekodrop. The service asks these instead of
/// assuming Intel, so a card that cannot keep Wi-Fi beside AirDrop (no station
/// in its radio) runs on demand, and radio options it lacks are never passed.
/// </summary>
/// <param name="SupportsConcurrentWifi">the radio runs a Wi-Fi station beside AWDL (mode Concurrent)</param>
/// <param name="SupportsFastSend">the radio takes --tx-window (experimental faster sending)</param>
/// <param name="SupportsAggregate">the radio takes --aggregate (A-MPDU sending, always on since 0.1.35)</param>
/// <param name="MinBarBytes">the smallest register BAR the register proxy must map (driver/regproxy MIN_BAR_LEN)</param>
/// <param name="StationOn24GHz">the radio's station joins 2.4 GHz networks too; without it a dual-band
/// network is joined at its 5 GHz access point</param>
/// <param name="SupportsHotMacRotation">the radio accepts runtime RADIO_LINK_SET_ADDRESS without
/// restarting its firmware listener (false on late_listener BE200/BE201 so concurrent Wi-Fi is never dropped)</param>
public sealed record AdapterCapabilities(bool SupportsConcurrentWifi, bool SupportsFastSend, bool SupportsAggregate,
                                         uint MinBarBytes, bool StationOn24GHz = true,
                                         bool SupportsHotMacRotation = true)
{
    /// <summary>
    /// The Intel cards nekodrop runs today. Also what the service assumes before
    /// it has seen a card, so a missing or unreadable card behaves as before.
    /// </summary>
    public static readonly AdapterCapabilities IntelDefault = new(true, true, true, 0x2000);
}

/// <summary>
/// One Wi-Fi adapter nekodrop knows, on PCI or USB: who makes it, which radio
/// drives it, what it can do, which nekodrop INF takes it, and how the vendor's
/// own driver is told apart from that INF when the card is given back.
/// </summary>
/// <param name="VendorId">PCI vendor ID or USB VID, four upper-case hex digits ("8086", "2357")</param>
/// <param name="DeviceId">PCI device ID or USB PID, four upper-case hex digits ("43F0", "0150")</param>
/// <param name="VendorName">for logs and messages ("Intel's INF is not known")</param>
/// <param name="FamilyName">the chip family, for logs and --status ("AX200")</param>
/// <param name="Chip">its chip family: which chip module (Radio/RadioBackends.cs) and vendor backend drive it</param>
/// <param name="Capabilities">what the service may ask of it (mode, radio options, BAR)</param>
/// <param name="ProxyInfName">nekodrop's INF for the card in the install folder's driver\ directory
/// (the register proxy on PCI, WinUSB on USB)</param>
/// <param name="ProxyService">the service a card bound to that INF runs under</param>
/// <param name="ProxyProvider">the Provider in that INF: how it is told apart once Windows renamed it oemNN.inf</param>
/// <param name="VendorProviderPatterns">substrings of the vendor driver's ProviderName (OEM repackages included)</param>
/// <param name="Active">false: listed for diagnostics and the self-test only, never taken</param>
public sealed record AdapterProfile(string VendorId, string DeviceId, string VendorName, string FamilyName,
                                    ChipKind Chip, AdapterCapabilities Capabilities,
                                    string ProxyInfName, string ProxyService, string ProxyProvider,
                                    string[] VendorProviderPatterns, bool Active, string? RadioFamily = null,
                                    PluginChipModule? PluginModule = null,
                                    RadioAdapterMatch? PluginMatch = null)
{
    /// <summary>The bus the card sits on: "PCI" (register proxy) or "USB" (WinUSB).</summary>
    public string Bus { get; init; } = CardCatalog.PciBus;

    /// <summary>The hardware ID Windows binds a driver to (UpdateDriverForPlugAndPlayDevices).</summary>
    public string HardwareId => CardCatalog.HardwareIdOf(Bus, VendorId, DeviceId);

    /// <summary>The proxy INF's name without extension, as found inside a renamed oemNN.inf (issue #12).</summary>
    public string ProxyInfStem => Path.GetFileNameWithoutExtension(ProxyInfName);
}

/// <summary>
/// The service's single list of Wi-Fi cards and what each can do. Pure data and
/// logic (no SetupAPI, registry or files), so `NekoDropService --selftest` checks
/// it on a build machine without a card or administrator rights.
///
/// Keep the active Intel IDs in step with `kDeviceIds` in iwxradio/src/cards.h,
/// the register proxy's INF, `$SupportedIntelIds` in installer/report.ps1 and the
/// check in installer/install.ps1 (docs/HARDWARE.md).
/// </summary>
public static class CardCatalog
{
    /// <summary>The buses a card can sit on; every profile and ID parser names one of these.</summary>
    public const string PciBus = "PCI", UsbBus = "USB";

    // nekodrop's one register proxy (driver/regproxy): selects the largest
    // memory BAR (>= 8 KiB) so it covers both Intel (8 KiB BAR0) and
    // Realtek RTL8852CE (1 MiB BAR2).
    const string ProxyInf = "winawdl_regproxy.inf";
    const string ProxyService = "WUDFRd";
    const string ProxyProvider = "winairdrop project";
    // The USB adapter's function driver: Windows' own WinUSB (winusb.sys), which
    // exposes the device to user mode instead of mapping a register BAR.
    const string UsbProxyInf = "nekodrop_winusb.inf";
    const string UsbProxyService = "WinUSB";
    // Killer (Rivet Networks) cards are Intel chips with Intel's driver repackaged.
    static readonly string[] IntelProviders = ["Intel", "Killer", "Rivet Networks"];
    // Intel BE200 (Bz/Gl, Wi-Fi 7, FM radio): concurrent Wi-Fi via late_listener
    // (matching BE201) + fast-send window (--tx-window 64) + A-MPDU sending (--aggregate,
    // the BE211's MLD path from #477; measured on a BE200 with an iPhone, 2026-12-16).
    static readonly AdapterCapabilities Be200Caps = new(true, true, true, 0x2000, SupportsHotMacRotation: false);
    // BE201 (FM radio, integrated CNVi): iwxradio creates the AWDL listener only after the
    // station associates, which is what lets the firmware run both (docs/BE200.md).
    static readonly AdapterCapabilities Be201Caps = new(true, false, false, 0x2000, SupportsHotMacRotation: false);
    /* Be211Caps: the BE211 (Panther Lake CNVi, 8086:E440, WH radio) runs the Bz/MLD path in
     * iwxradio, so it inherits BE200's concurrency: the AWDL listener is created after the
     * station associates (late_listener) and radio_main gives it the buffered macro-TDMA
     * yield (4.5 s AWDL bursts / 0.5 s Wi-Fi drains). Fast send works (--tx-window 64).
     * A-MPDU sending is on and is what makes this card usable in the AirDrop direction:
     * the peer is only available 37.5% of the time, so single MPDUs measured 3.0-3.9 MB/s,
     * while chained ones measured 18 MB/s sustained and 24.6 MB/s peak (iPhone 16 Pro,
     * 2.4 GHz-free 5 GHz channel 149, 2026-12-13). Hot MAC rotation stays off because the
     * listener lives on the firmware's PHY 0. */
    static readonly AdapterCapabilities Be211Caps = new(true, true, true, 0x2000, SupportsHotMacRotation: false);

    /* The card completes no frame that waits for an acknowledgement on 2.4 GHz
     * (mtradio's --test-kinds), and a station's every frame does: 5 GHz only.
     * mtradio's adopt_identity() does not yet drain/reset peer BA/WCID state
     * across runtime MAC changes, so hot rotation stays disabled (-R) here. */
    static readonly AdapterCapabilities MediaTekCaps = new(true, false, false, 0x10000, StationOn24GHz: false, SupportsHotMacRotation: false);
    static readonly AdapterCapabilities Mt7925Caps = new(true, false, false, 0x200000, StationOn24GHz: false, SupportsHotMacRotation: false);
    /* MT7927: the MT7925 radio with the MT7927's rings and bands; no station yet, so on demand. */
    static readonly AdapterCapabilities Mt7927Caps = new(false, false, false, 0x200000, StationOn24GHz: false, SupportsHotMacRotation: false);
    static readonly AdapterCapabilities Rtw89Caps = new(false, false, false, 0x100000);
    /* winawdl_radio (RTL8852 PCIe / RTL8832CU USB) does not reset outgoing BA /
     * reorder state on a second RADIO_LINK_SET_ADDRESS, so keep hot rotation off (-R). */
    static readonly AdapterCapabilities Rtl8852Caps = new(false, false, false, 0x10000, SupportsHotMacRotation: false);
    /* RTL8821CE (PCIe, Jaguar2 C8821C): 64 KiB BAR2 on the 88xx ring plane; no station,
     * no fast send and no HE80 (1T1R 802.11ac). */
    static readonly AdapterCapabilities Rtl8821Caps = new(false, false, false, 0x10000, SupportsHotMacRotation: false);
    /* RTL8832CU (USB): monitor and inject only, and WinUSB maps no register BAR. */
    static readonly AdapterCapabilities RtlUsbCaps = new(false, false, false, 0, SupportsHotMacRotation: false);
    /* RTL8821CU (USB, Jaguar2 C8821C): the same devourer radio over WinUSB, monitor/inject only,
     * 1T1R, no HE80; WinUSB maps no register BAR. */
    static readonly AdapterCapabilities Rtl8821UsbCaps = new(false, false, false, 0, SupportsHotMacRotation: false);
    static readonly string[] MediaTekProviders = ["MediaTek"];
    /* Same Connac2 / mt7921 family as MT7902: 2.4 GHz ACKed TX is unverified on
     * MT7922, so Concurrent Wi-Fi stays 5 GHz only. MT7921 (7961 / RZ608) runs
     * On-Demand only until verified safe across Windows reboots (#72): Windows
     * keeps the vendor driver at boot and when idle, and Dispose() always hands
     * the card back on shutdown. */
    static readonly AdapterCapabilities MtkRadioCaps = new(true, false, false, 0x100000, StationOn24GHz: false);
    static readonly AdapterCapabilities MtkRadioOnDemandCaps = new(false, false, false, 0x100000, StationOn24GHz: false);
    static readonly string[] MtkRadioProviders = ["MediaTek", "AMD"];

    static AdapterProfile Intel(string device, string family) =>
        new("8086", device, "Intel", family, ChipKind.Iwx, AdapterCapabilities.IntelDefault,
            ProxyInf, ProxyService, ProxyProvider, IntelProviders, Active: true);

    /// <summary>Every card listed, taken or not.</summary>
    public static readonly IReadOnlyList<AdapterProfile> AllProfiles =
    [
        // Qu/QuZ CNVi: AX201, 9560 class.
        Intel("43F0", "AX201 / 9560 (Qu/QuZ)"), Intel("A0F0", "AX201 / 9560 (Qu/QuZ)"),
        Intel("02F0", "AX201 / 9560 (Qu/QuZ)"), Intel("06F0", "AX201 / 9560 (Qu/QuZ)"),
        Intel("34F0", "AX201 / 9560 (Qu/QuZ)"), Intel("3DF0", "AX201 / 9560 (Qu/QuZ)"),
        Intel("4DF0", "AX201 / 9560 (Qu/QuZ)"),
        Intel("2723", "AX200"),
        // The AX210 family (Ty/So): AX210, AX211, AX411.
        Intel("2725", "AX210 / AX211 / AX411"), Intel("7A70", "AX210 / AX211 / AX411"),
        Intel("7AF0", "AX210 / AX211 / AX411"), Intel("51F0", "AX210 / AX211 / AX411"),
        Intel("51F1", "AX210 / AX211 / AX411"), Intel("54F0", "AX210 / AX211 / AX411"),
        Intel("7F70", "AX210 / AX211 / AX411"),
        // Intel AX203 on Arrow Lake (Bz family, HR radio): experimental, run on
        // real hardware by the project.
        Intel("7740", "AX203 (Bz)"),
        // Intel BE211 (Sc CNVi, Panther Lake, 8086:E440, WH radio): experimental, ported
        // locally. The same PCI ID on the 0094 subsystem is Intel's AX211 (GF radio) and
        // is classified separately below.
        new AdapterProfile("8086", "E440", "Intel", "BE211 (Panther Lake WH, experimental)", ChipKind.Iwx, Be211Caps,
            ProxyInf, ProxyService, ProxyProvider, IntelProviders, Active: true),
        // Intel BE201 (Bz CNVi, FM radio): iwxradio identifies it by PCI ID.
        new AdapterProfile("8086", "A840", "Intel", "BE201 (experimental)", ChipKind.Iwx, Be201Caps,
            ProxyInf, ProxyService, ProxyProvider, IntelProviders, Active: true),
        // Intel AX211 on Meteor Lake (Ma MAC, MLD firmware API): experimental.
        Intel("7E40", "AX211 (Ma, experimental)"),
        // Intel BE200 (Bz/Gl, Wi-Fi 7): experimental, untested on hardware; taken like
        // the other cards (the maintainer's call: restore gives the card back in one
        // step). Concurrent & on-demand, and --family be200 picks the Bz/MLD path in iwxradio.
        new AdapterProfile("8086", "272B", "Intel", "BE200 (experimental)", ChipKind.Iwx, Be200Caps,
            ProxyInf, ProxyService, ProxyProvider, IntelProviders, Active: true, RadioFamily: "be200"),
        // Built-in on-demand backend (winawdl's devourer, nekodrop-radio-rtl.exe):
        // monitor and inject only (no station, so Concurrent runs OnDemand), and
        // its registers sit in a 1 MiB BAR (>= 64 KiB).
        new AdapterProfile("10EC", "C852", "Realtek", "RTL8852CE", ChipKind.Rtl8852,
            Rtl8852Caps,
            ProxyInf, ProxyService, ProxyProvider, ["Realtek"], Active: true),
        // RTL8822CE (10EC:C822, #437): Jaguar3 on the same 88xx BD ring plane, 2T2R /
        // 80 MHz, no HE. Same Devourer backend and the same user-mode proxy as the
        // 8852, on-demand only. Two provider patterns: Realtek's own driver and the
        // in-box Microsoft one, because this card ships on netrtwlane.inf.
        new AdapterProfile("10EC", "C822", "Realtek", "RTL8822CE (experimental)", ChipKind.Rtl8852,
            Rtl8852Caps,
            ProxyInf, ProxyService, ProxyProvider, ["Realtek", "Microsoft"], Active: true),
        // RTL8821CE (10EC:C821): Jaguar2/8821C, 1T1R 802.11ac, on the same 88xx
        // BD ring plane as the 8822CE. Same Devourer backend and user-mode proxy,
        // on-demand only; BAR2 is 64 KiB, which Rtl8852Caps already allows. This
        // card also ships on the in-box netrtwlane.inf, so accept Microsoft too.
        new AdapterProfile("10EC", "C821", "Realtek", "RTL8821CE (experimental)", ChipKind.Rtl8821,
            Rtl8821Caps,
            ProxyInf, ProxyService, ProxyProvider, ["Realtek", "Microsoft"], Active: true),
        new AdapterProfile("10EC", "B852", "Realtek", "RTL8852BE", ChipKind.Rtl8852,
            Rtl8852Caps,
            ProxyInf, ProxyService, ProxyProvider, ["Realtek"], Active: true),
        new AdapterProfile("10EC", "B85B", "Realtek", "RTL8852BE", ChipKind.Rtl8852,
            Rtl8852Caps,
            ProxyInf, ProxyService, ProxyProvider, ["Realtek"], Active: true),
        // Built-in Realtek RTL8922AE (rtw89radio/, nekodrop-radio-rtw89.exe):
        // AWDL monitor and inject only (on-demand), 1 MiB BAR0.
        new AdapterProfile("10EC", "8922", "Realtek", "RTL8922AE", ChipKind.Rtw89, Rtw89Caps,
            ProxyInf, ProxyService, ProxyProvider, ["Realtek"], Active: true),
        new AdapterProfile("10EC", "892B", "Realtek", "RTL8922AE-VS", ChipKind.Rtw89, Rtw89Caps,
            ProxyInf, ProxyService, ProxyProvider, ["Realtek"], Active: true),
        // MediaTek MT7902 (nekodrop-radio-mt.exe, ported from Linux mt76/mt7921):
        // Concurrent with a 5 GHz network (the radio's host-side station shares the
        // card's one channel with AWDL); 1 MiB BAR0.
        new AdapterProfile("14C3", "7902", "MediaTek", "MT7902", ChipKind.Mt7902, MediaTekCaps,
            ProxyInf, ProxyService, ProxyProvider, MediaTekProviders, Active: true),
        new AdapterProfile("14C3", "7925", "MediaTek", "MT7925", ChipKind.Mt7925, Mt7925Caps,
            ProxyInf, ProxyService, ProxyProvider, MediaTekProviders, Active: true),
        // AMD RZ717 is the MT7925 under AMD's ID (#195): same chip, firmware and radio.
        new AdapterProfile("14C3", "0717", "MediaTek", "MT7925 (RZ717)", ChipKind.Mt7925, Mt7925Caps,
            ProxyInf, ProxyService, ProxyProvider, MtkRadioProviders, Active: true),
        // MediaTek MT7927 (Filogic 380, Wi-Fi 7): experimental, on demand. Linux mt76 drives
        // all three IDs (6639 on Foxconn/AzureWave modules, 0738 as AMD RZ738) the same way.
        new AdapterProfile("14C3", "7927", "MediaTek", "MT7927 (experimental)", ChipKind.Mt7927, Mt7927Caps,
            ProxyInf, ProxyService, ProxyProvider, MediaTekProviders, Active: true),
        new AdapterProfile("14C3", "6639", "MediaTek", "MT7927 (experimental)", ChipKind.Mt7927, Mt7927Caps,
            ProxyInf, ProxyService, ProxyProvider, MediaTekProviders, Active: true),
        new AdapterProfile("14C3", "0738", "MediaTek", "MT7927 (RZ738, experimental)", ChipKind.Mt7927, Mt7927Caps,
            ProxyInf, ProxyService, ProxyProvider, MtkRadioProviders, Active: true),
        // MediaTek MT7922 / MT7921 / MT7920 (nekodrop-radio-mtk.exe, mtkradio/):
        // Concurrent with a 5 GHz network (experimental, host-side station shares
        // the card's one channel with AWDL) & On-Demand; 1 MiB BAR0.
        new AdapterProfile("14C3", "0616", "MediaTek", "MT7922 (RZ616)", ChipKind.Mt792x, MtkRadioCaps,
            ProxyInf, ProxyService, ProxyProvider, MtkRadioProviders, Active: true),
        new AdapterProfile("14C3", "7922", "MediaTek", "MT7922", ChipKind.Mt792x, MtkRadioCaps,
            ProxyInf, ProxyService, ProxyProvider, MtkRadioProviders, Active: true),
        new AdapterProfile("0B48", "7922", "MediaTek", "MT7922", ChipKind.Mt792x, MtkRadioCaps,
            ProxyInf, ProxyService, ProxyProvider, MtkRadioProviders, Active: true),
        new AdapterProfile("14C3", "7920", "MediaTek", "MT7920", ChipKind.Mt792x, MtkRadioCaps,
            ProxyInf, ProxyService, ProxyProvider, MtkRadioProviders, Active: true),
        new AdapterProfile("14C3", "7961", "MediaTek", "MT7921", ChipKind.Mt792x, MtkRadioOnDemandCaps,
            ProxyInf, ProxyService, ProxyProvider, MtkRadioProviders, Active: true),
        new AdapterProfile("14C3", "0608", "MediaTek", "MT7921 (RZ608)", ChipKind.Mt792x, MtkRadioOnDemandCaps,
            ProxyInf, ProxyService, ProxyProvider, MtkRadioProviders, Active: true),
        // TP-Link RTL8832CU (USB, C8852C die): the RTL8852 devourer radio over WinUSB
        // (nekodrop-radio-rtl.exe --usb 2357:0150). On demand only, and no BAR to map.
        new AdapterProfile("2357", "0150", "TP-Link", "RTL8832CU (USB)", ChipKind.Rtl8852Usb, RtlUsbCaps,
            UsbProxyInf, UsbProxyService, ProxyProvider, ["Realtek", "TP-Link"], Active: true) { Bus = UsbBus },
        // Realtek RTL8821CU (USB 0BDA:C820, MI_02 WLAN function): Jaguar2 C8821C, 1T1R 11ac, on the
        // same devourer radio over WinUSB (nekodrop-radio-rtl.exe --usb 0bda:c820). On demand only,
        // 40 MHz HT MCS7/40 on 5 GHz (20 MHz on 2.4 GHz), one spatial stream, no register BAR; experimental.
        new AdapterProfile("0BDA", "C820", "Realtek", "RTL8821CU (USB, experimental)", ChipKind.Rtl8821Usb, Rtl8821UsbCaps,
            UsbProxyInf, UsbProxyService, ProxyProvider, ["Realtek"], Active: true) { Bus = UsbBus },
    ];

    /// <summary>The cards the service takes.</summary>
    public static readonly IReadOnlyList<AdapterProfile> ActiveProfiles = AllProfiles.Where(p => p.Active).ToArray();

    /// <summary>
    /// Reads the vendor and device IDs from a PnP instance or hardware ID
    /// ("PCI\VEN_8086&amp;DEV_43F0&amp;SUBSYS_00748086&amp;REV_00\3&amp;11583659&amp;0&amp;A3"),
    /// in any case. The device ID must end at '&amp;', '\' or the end, so
    /// "DEV_43F01" is not "DEV_43F0".
    /// </summary>
    public static bool TryParsePciId(string instanceId, out string vendorId, out string deviceId) =>
        RadioHardwareId.TryParsePciId(instanceId, out vendorId, out deviceId);

    /// <summary>
    /// Reads the VID and PID from a USB PnP instance or hardware ID
    /// ("USB\VID_2357&amp;PID_0150\00e04c000001"), in any case, with the same
    /// four-hex-digit boundary as PCI: "PID_01501" is not "PID_0150".
    /// </summary>
    public static bool TryParseUsbId(string instanceId, out string vendorId, out string deviceId) =>
        TryParseId(instanceId, "USB\\VID_", "&PID_", out vendorId, out deviceId);

    /// <summary>The bus ("PCI" or "USB") and IDs of a PnP instance or hardware ID; false for any other bus.</summary>
    public static bool TryParseBusId(string instanceId, out string bus, out string vendorId, out string deviceId)
    {
        if (TryParsePciId(instanceId, out vendorId, out deviceId)) { bus = PciBus; return true; }
        if (TryParseUsbId(instanceId, out vendorId, out deviceId)) { bus = UsbBus; return true; }
        bus = "";
        return false;
    }

    /// <summary>The hardware ID Windows binds a driver to: "PCI\VEN_8086&amp;DEV_43F0" or "USB\VID_2357&amp;PID_0150".</summary>
    public static string HardwareIdOf(string bus, string vendorId, string deviceId) =>
        bus == UsbBus ? $"USB\\VID_{vendorId}&PID_{deviceId}" : $"PCI\\VEN_{vendorId}&DEV_{deviceId}";

    static bool TryParseId(string instanceId, string vendorPrefix, string devicePrefix, out string vendorId, out string deviceId)
    {
        vendorId = deviceId = "";
        var s = instanceId ?? "";
        if (s.Length < vendorPrefix.Length + 4 + devicePrefix.Length + 4 ||
            !s.StartsWith(vendorPrefix, StringComparison.OrdinalIgnoreCase)) return false;
        var v = s.Substring(vendorPrefix.Length, 4);
        if (!IsHex4(v) || string.Compare(s, vendorPrefix.Length + 4, devicePrefix, 0, devicePrefix.Length,
                                         StringComparison.OrdinalIgnoreCase) != 0) return false;
        var at = vendorPrefix.Length + 4 + devicePrefix.Length;
        var d = s.Substring(at, 4);
        if (!IsHex4(d)) return false;
        if (s.Length > at + 4 && s[at + 4] is not ('&' or '\\')) return false;
        vendorId = v.ToUpperInvariant();
        deviceId = d.ToUpperInvariant();
        return true;
    }

    static bool IsHex4(string s) => RadioHardwareId.IsHex4(s);

    const string Ax201SofHrId = @"PCI\VEN_8086&DEV_7AF0&SUBSYS_00748086";
    const string Ax201SofHr7A70Id = @"PCI\VEN_8086&DEV_7A70&SUBSYS_00748086";
    internal static readonly AdapterProfile Ax201SofHr = Intel("7AF0", "AX201 (SoF/HR2)");
    internal static readonly AdapterProfile Ax201SofHr7A70 = Intel("7A70", "AX201 (SoF/HR2)");

    internal static bool IsAx201SofHr(AdapterProfile? profile) =>
        profile == Ax201SofHr || profile == Ax201SofHr7A70;

    static bool MatchesPrefixId(string instanceId, string prefix) =>
        instanceId.StartsWith(prefix, StringComparison.OrdinalIgnoreCase) &&
        (instanceId.Length == prefix.Length || instanceId[prefix.Length] is '&' or '\\');

    /// <summary>0BDA:C820 is composite: &amp;MI_02 is its WLAN function; MI_00 is
    /// Bluetooth and any other interface must not be classified as the Wi-Fi card.</summary>
    static bool IsRtl8821NonWlanFunction(string instanceId)
    {
        const string prefix = "USB\\VID_0BDA&PID_C820&MI_";
        if (!instanceId.StartsWith(prefix, StringComparison.OrdinalIgnoreCase)) return false;
        var rest = instanceId.Substring(prefix.Length);
        var cut = rest.IndexOfAny(['&', '\\']);
        var functionId = cut >= 0 ? rest[..cut] : rest;
        return functionId.Length == 2 && !functionId.Equals("02", StringComparison.OrdinalIgnoreCase);
    }

    /// <summary>8086:A840 on these subsystems is an AX211 (GF radio), not a BE201 (Intel's netwtw6e.inf, #383).</summary>
    static readonly System.Text.RegularExpressions.Regex Ax211BzId = new(
        @"^PCI\\VEN_8086&DEV_A840&SUBSYS_009[048C]8086(?=&|\\|$)",
        System.Text.RegularExpressions.RegexOptions.IgnoreCase | System.Text.RegularExpressions.RegexOptions.CultureInvariant);
    internal static readonly AdapterProfile Ax211Bz = Intel("A840", "AX211 (Bz, experimental)");
    /// <summary>8086:7740 on these subsystems is the Wi-Fi 7 BE201 (FM radio), not the AX203/AX211 (Intel's netwtw6e.inf, #347).</summary>
    static readonly System.Text.RegularExpressions.Regex Be201ArlId = new(
        @"^PCI\\VEN_8086&DEV_7740&SUBSYS_00E[048C]8086(?=&|\\|$)",
        System.Text.RegularExpressions.RegexOptions.IgnoreCase | System.Text.RegularExpressions.RegexOptions.CultureInvariant);
    internal static readonly AdapterProfile Be201Arl = new AdapterProfile("8086", "7740", "Intel", "BE201 (experimental)", ChipKind.Iwx, Be201Caps,
        ProxyInf, ProxyService, ProxyProvider, IntelProviders, Active: true);
    /// <summary>8086:E440 on subsystem 0094 is Intel's AX211 (GF radio), not the BE211 (WH).</summary>
    internal static readonly AdapterProfile Ax211Sc = Intel("E440", "AX211 (Panther Lake GF, experimental)");
    /// <summary>Whether the profile is the BE211 (WH radio), not the AX211 that shares 8086:E440.</summary>
    public static bool IsBe211(AdapterProfile profile) => profile.VendorId == "8086" && profile.DeviceId == "E440" && profile != Ax211Sc;
    /// <summary>Whether the profile is the BE200: 8086:272B, or the BE200 model chosen in settings.</summary>
    public static bool IsBe200(AdapterProfile profile) =>
        profile.VendorId == "8086" &&
        (string.Equals(profile.DeviceId, "272B", StringComparison.OrdinalIgnoreCase) || profile.RadioFamily == "be200");

    /// <summary>The profile of a card the service takes, or null (unknown, Ethernet, or listed but not active).</summary>
    public static AdapterProfile? MatchActive(string instanceId) => Classify(instanceId) is { Active: true } p ? p : null;

    /// <summary>Any listed profile (built-in or NPP-Radio v1 plugin), active or not.</summary>
    public static AdapterProfile? Classify(string instanceId)
    {
        if (TryParseBusId(instanceId, out var bus, out var vendor, out var device))
        {
            if (IsRtl8821NonWlanFunction(instanceId)) return null;
            if (MatchesPrefixId(instanceId, Ax201SofHrId)) return Ax201SofHr;
            if (MatchesPrefixId(instanceId, Ax201SofHr7A70Id)) return Ax201SofHr7A70;
            if (Ax211BzId.IsMatch(instanceId)) return Ax211Bz;
            // Arrow Lake-H CNVi: the FM subsystem IDs are the Wi-Fi 7 BE201 (#347);
            // everything else on 7740 stays the built-in AX203 (HR).
            if (Be201ArlId.IsMatch(instanceId)) return Be201Arl;
            /* 8086:E440 carries the WH radio (BE211) on most Panther Lake boards and the
             * GF radio (AX211) on subsystem 0094. Both are taken now: the WH radio's Sc
             * port is in this build, so the card no longer has to be refused here. */
            if (MatchesPrefixId(instanceId, @"PCI\VEN_8086&DEV_E440&SUBSYS_00948086")) return Ax211Sc;
            if (AllProfiles.FirstOrDefault(profile => profile.Bus == bus && profile.VendorId == vendor && profile.DeviceId == device) is { } builtin)
                return builtin;
        }
        return RadioPluginHost.FindProfile(instanceId);
    }

    /// <summary>
    /// The mode the card can run: one whose radio has no station cannot keep
    /// Wi-Fi beside AirDrop, so Concurrent becomes OnDemand (Windows keeps
    /// Wi-Fi, the card is taken only for AirDrop). Every Intel card supports
    /// Concurrent, so for them this is the requested mode unchanged.
    /// </summary>
    public static NetMode EffectiveMode(NetMode requested, AdapterCapabilities caps) =>
        requested == NetMode.Concurrent && !caps.SupportsConcurrentWifi ? NetMode.OnDemand : requested;

    /// <summary>Executable name under radio\ (or full plugin path) and arguments for launching a card's radio daemon.</summary>
    public sealed record RadioLaunch(string ExeName, IReadOnlyList<string> Args, bool? AwdlHe80Override, string? ExePath = null);

    /// <summary>
    /// The radio daemon and its arguments for a card: its chip module adapts the
    /// start, its vendor's backend (or NPP-Radio v1 plugin) builds the command line.
    /// </summary>
    public static RadioLaunch BuildRadioLaunch(
        AdapterProfile profile, int channel,
        string country, string? staConf, bool aggregate, bool fastUnlock, bool coexPlan = false,
        bool btCoexBalanced = false, bool highThroughput = false, bool ax201SofChannel149Test20MHz = false)
    {
        var chip = profile.Module();
        var start = chip.Adapt(new RadioStart(profile, channel, country, staConf, aggregate, fastUnlock, coexPlan,
                                              btCoexBalanced, highThroughput, ax201SofChannel149Test20MHz));
        IReadOnlyList<string> args;
        string? exePath = null;
        if (profile.PluginModule is { } plugin)
        {
            args = plugin.BuildArgs(start);
            exePath = plugin.ExeFullPath;
        }
        else
        {
            args = RadioBackends.Vendor(chip.Vendor).BuildArgs(chip, start);
        }
        // awdld advertises HE80 only where the radio takes --he80 too.
        bool? awdlHe80 = start.AwdlHe80Off || !chip.Supported(profile).HasFlag(RadioOptions.HighThroughput) ? false
            : chip.AwdlHe80FollowsRadio ? args.Contains("--he80") : null;
        return new RadioLaunch(chip.ExeName, args, awdlHe80, exePath);
    }

    /// <summary>The experimental options a card's radio acts on (Settings greys out the rest).</summary>
    public static RadioOptions SupportedOptions(AdapterProfile profile) => profile.Module().Supported(profile);

    /// <summary>One model the user can pick when a card is not recognized by its ID.</summary>
    /// <param name="Key">stored in service.json and passed to the radio as --family (Intel)</param>
    public sealed record ManualModel(string Key, string Name, string VendorId, ChipKind Chip,
                                     AdapterCapabilities Capabilities, string[] VendorProviderPatterns)
    {
        /// <summary>The bus the model's cards sit on: "PCI" or "USB".</summary>
        public string Bus { get; init; } = PciBus;
        /// <summary>The maker's name for logs, where it is not the chip vendor's ("TP-Link"); "" derives it from the ID.</summary>
        public string VendorName { get; init; } = "";
    }

    static readonly AdapterCapabilities RealtekCaps = new(false, false, false, 0x10000);

    /// <summary>
    /// The models a card can be run as by hand (Settings, "Wi-Fi card"): each
    /// backend's families. The Intel keys are the radio's --family names
    /// (iwxradio/src/cards.h family_device).
    /// </summary>
    public static readonly IReadOnlyList<ManualModel> ManualModels =
    [
        new("qu", "Intel AX201 / 9560 (Qu, CNVi)", "8086", ChipKind.Iwx, AdapterCapabilities.IntelDefault, IntelProviders),
        new("ax200", "Intel AX200", "8086", ChipKind.Iwx, AdapterCapabilities.IntelDefault, IntelProviders),
        new("ax210", "Intel AX210 (discrete)", "8086", ChipKind.Iwx, AdapterCapabilities.IntelDefault, IntelProviders),
        new("so", "Intel AX211 / AX411 (So, CNVi)", "8086", ChipKind.Iwx, AdapterCapabilities.IntelDefault, IntelProviders),
        new("be200", "Intel BE200 (experimental)", "8086", ChipKind.Iwx, Be200Caps, IntelProviders),
        new("rtl8852ce", "Realtek RTL8852CE", "10EC", ChipKind.Rtl8852, RealtekCaps, ["Realtek"]),
        new("rtl8852be", "Realtek RTL8852BE", "10EC", ChipKind.Rtl8852, RealtekCaps, ["Realtek"]),
        new("rtl8922ae", "Realtek RTL8922AE", "10EC", ChipKind.Rtw89, Rtw89Caps, ["Realtek"]),
        new("mt7902", "MediaTek MT7902", "14C3", ChipKind.Mt7902, MediaTekCaps, MediaTekProviders),
        new("mt7925", "MediaTek MT7925", "14C3", ChipKind.Mt7925, Mt7925Caps, MediaTekProviders),
        new("mt7927", "MediaTek MT7927 (experimental)", "14C3", ChipKind.Mt7927, Mt7927Caps, MtkRadioProviders),
        new("mt7922", "MediaTek MT7922 / MT7921 / MT7920 (RZ616 / RZ608)", "14C3", ChipKind.Mt792x, MtkRadioCaps, MtkRadioProviders),
        new("rtl8832cu", "TP-Link RTL8832CU (USB)", "2357", ChipKind.Rtl8852Usb, RtlUsbCaps, ["Realtek", "TP-Link"])
            { Bus = UsbBus, VendorName = "TP-Link" },
        new("rtl8821cu", "Realtek RTL8821CU (USB, experimental)", "0BDA", ChipKind.Rtl8821Usb, Rtl8821UsbCaps, ["Realtek"])
            { Bus = UsbBus, VendorName = "Realtek" },
    ];

    /// <summary>
    /// A profile for a card the user matched to a model by hand, or null when
    /// the model is unknown or the card's bus or vendor is not the model's.
    /// </summary>
    public static AdapterProfile? ManualProfile(string instanceOrHardwareId, string modelKey)
    {
        if (!TryParseBusId(instanceOrHardwareId, out var bus, out var v, out var d)) return null;
        var m = ManualModels.FirstOrDefault(x => x.Key == modelKey);
        if (m is null || m.Bus != bus || m.VendorId != v || (m.Key == "mt7925" && d is not ("7925" or "0717"))) return null;
        if (m.Key == "mt7927" && d is not ("7927" or "6639" or "0738")) return null;
        if (m.Chip == ChipKind.Rtw89 && d is not ("8922" or "892B")) return null;
        // An MT7925 or MT7927 picked as its MT7902 sibling still runs its own path (same daemon, --mt7925 / --mt7927).
        var chip = m.Chip == ChipKind.Mt7902 && d is "7925" or "0717" ? ChipKind.Mt7925
                 : m.Chip == ChipKind.Mt7902 && d is "7927" or "6639" or "0738" ? ChipKind.Mt7927 : m.Chip;
        var caps = chip == ChipKind.Mt7927 ? Mt7927Caps
                 : chip == ChipKind.Mt792x && d is "7961" or "0608" ? MtkRadioOnDemandCaps
                 : m.Capabilities;
        var vendorName = m.VendorName != "" ? m.VendorName : v switch { "8086" => "Intel", "14C3" => "MediaTek", _ => "Realtek" };
        var (inf, service) = bus == UsbBus ? (UsbProxyInf, UsbProxyService) : (ProxyInf, ProxyService);
        return new AdapterProfile(v, d, vendorName, m.Name + " (chosen in settings)", chip,
                                  caps, inf, service, ProxyProvider, m.VendorProviderPatterns,
                                  Active: true, RadioFamily: m.Chip == ChipKind.Iwx ? m.Key : null) { Bus = bus };
    }

    /// <summary>
    /// Whether a bound driver's provider is the card vendor's own driver: never
    /// the register proxy, otherwise any of the vendor's provider names.
    /// </summary>
    public static bool IsVendorProviderMatch(AdapterProfile profile, string provider)
    {
        if (string.IsNullOrWhiteSpace(provider)) return false;
        if (string.Equals(provider.Trim(), profile.ProxyProvider, StringComparison.OrdinalIgnoreCase)) return false;
        return profile.VendorProviderPatterns.Any(p => provider.Contains(p, StringComparison.OrdinalIgnoreCase));
    }

    /// <summary>Offline checks of the list and the functions above; returns the failures (empty: all passed).</summary>
    public static IReadOnlyList<string> SelfTest()
    {
        var fail = new List<string>();
        void Check(bool ok, string what) { if (!ok) fail.Add(what); }

        // Load on demand: detecting a MediaTek card creates the MediaTek backend and no other
        // (only checkable when nothing has asked for a backend yet, as in --selftest).
        if (!RadioBackends.LoadedVendors.Any())
        {
            var mtkCard = MatchActive(@"PCI\VEN_14C3&DEV_7922&SUBSYS_00000000\4&1");
            Check(mtkCard?.Module() is { Kind: ChipKind.Mt792x } &&
                  RadioBackends.LoadedVendors.SequenceEqual([RadioVendor.MediaTek]),
                  "a MediaTek card loaded " + string.Join(", ", RadioBackends.LoadedVendors));
        }

        // The chip modules carry every card-specific behaviour the Supervisor follows.
        foreach (var (chip, want) in new (ChipKind, ChipTraits)[]
        {
            (ChipKind.Iwx, new() { Stop = RadioStop.QuitCheckExit, EarlyFirmwareFault = true }),
            (ChipKind.Rtl8852, new() { Stop = RadioStop.ExitsOnPipeClose }),
            (ChipKind.Rtl8821, new() { Stop = RadioStop.ExitsOnPipeClose, SingleStream = true }),
            (ChipKind.Rtl8852Usb, new() { Stop = RadioStop.ExitsOnPipeClose }),
            (ChipKind.Rtl8821Usb, new() { Stop = RadioStop.ExitsOnPipeClose, SingleStream = true }),
            (ChipKind.Rtw89, new() { Stop = RadioStop.QuitCheckExit }),
            (ChipKind.Mt7902, new() { Stop = RadioStop.Quit, SingleStream = true }),
            (ChipKind.Mt7925, new() { Stop = RadioStop.Quit, PanelHints = true, RestoreDriverOnFailedStart = true, PassiveChannelFallback = false,
                                      ReportsFirmwareMac = true, LiveStationModeSwitch = true }),
            (ChipKind.Mt792x, new() { Stop = RadioStop.QuitCheckExit, SlowScan = true, FinishScanBeforeStop = true }),
            (ChipKind.Mt7927, new() { Stop = RadioStop.Quit, PanelHints = true, RestoreDriverOnFailedStart = true, PassiveChannelFallback = false,
                                      ReportsFirmwareMac = true }),
        })
            Check(RadioBackends.Chip(chip).Traits == want, $"chip {chip} traits {RadioBackends.Chip(chip).Traits}");
        // The MT7925 path follows the chip, under either ID and when picked as its MT7902 sibling.
        foreach (var id in new[] { @"PCI\VEN_14C3&DEV_7925", @"PCI\VEN_14C3&DEV_0717" })
            Check(MatchActive(id)?.Chip == ChipKind.Mt7925 && ManualProfile(id, "mt7902")?.Chip == ChipKind.Mt7925 &&
                  ManualProfile(id, "mt7925")?.Chip == ChipKind.Mt7925, $"{id}: not the MT7925 chip");
        Check(ManualProfile(@"PCI\VEN_14C3&DEV_9999", "mt7902")?.Chip == ChipKind.Mt7902, "manual mt7902 on 14C3:9999");
        Check(RadioBackends.Chip(ChipKind.Mt7925).ChannelFor(6, "TW") == 149 && RadioBackends.Chip(ChipKind.Mt7925).ChannelFor(6, "JP") == 44 &&
              RadioBackends.Chip(ChipKind.Mt7925).ChannelFor(149, "JP") == 149 && RadioBackends.Chip(ChipKind.Mt7902).ChannelFor(6, "TW") == 6,
              "chip start channels");

        // The Intel IDs checked below, plus the Ma AX211 (7E40), BE200, RTL8852CE, RTL8852BE (B852/B85B),
        // RTL8922AE (8922/892B), RTL8821CE (C821), MT7902, MT7925 and its RZ717 ID (#195),
        // five MT7922/MT7921/MT7920 IDs, three MT7927 IDs, the RTL8832CU USB adapter and
        // the RTL8821CU USB adapter: 41 active profiles.
        string[] intel = ["43F0", "A0F0", "02F0", "06F0", "34F0", "3DF0", "4DF0",
                          "2723", "2725", "7A70", "7AF0", "51F0", "51F1", "54F0", "7F70", "7740", "A840", "7E40", "E440"];
        Check(ActiveProfiles.Count == intel.Length + 22, $"{ActiveProfiles.Count} active profiles, expected {intel.Length + 22}");
        Check(AllProfiles.Count == ActiveProfiles.Count, $"{AllProfiles.Count} total profiles, expected {ActiveProfiles.Count}");
        foreach (var dev in intel)
        {
            var subsystem = dev switch { "A840" => "00E4", "E440" => "4110", _ => "0090" }; // A840 with 0090 and E440 with 0094 are AX211, checked below
            var id = $"PCI\\VEN_8086&DEV_{dev}&SUBSYS_{subsystem}8086&REV_00\\3&11583659&0&A3";
            var p = MatchActive(id);
            if (p is null) { fail.Add($"8086:{dev} is not taken"); continue; }
            Check(p.HardwareId == $"PCI\\VEN_8086&DEV_{dev}", $"8086:{dev} hardware ID {p.HardwareId}");
            Check(p.VendorName == "Intel" && p.Chip == ChipKind.Iwx, $"8086:{dev} vendor {p.VendorName} backend {p.Chip}");
            var expectedCaps = dev == "A840" ? Be201Caps : dev == "E440" ? Be211Caps : AdapterCapabilities.IntelDefault;
            Check(p.Capabilities == expectedCaps, $"8086:{dev} capabilities {p.Capabilities}");
            Check(p.Capabilities.MinBarBytes == 0x2000, $"8086:{dev} BAR {p.Capabilities.MinBarBytes:x}");
            Check(p.ProxyInfName == "winawdl_regproxy.inf" && p.ProxyInfStem == "winawdl_regproxy",
                  $"8086:{dev} proxy INF {p.ProxyInfName}");
            Check(p.ProxyService == "WUDFRd" && p.ProxyProvider == "winairdrop project", $"8086:{dev} proxy service/provider");
            foreach (var m in Enum.GetValues<NetMode>())
            {
                var expected = m == NetMode.Concurrent && !expectedCaps.SupportsConcurrentWifi ? NetMode.OnDemand : m;
                var actual = EffectiveMode(m, p.Capabilities);
                Check(actual == expected, $"8086:{dev} mode {m} became {actual}, expected {expected}");
            }
        }

        var e440Wh = MatchActive(@"PCI\VEN_8086&DEV_E440&SUBSYS_41108086");
        var e440WhOem = MatchActive(@"PCI\VEN_8086&DEV_E440&SUBSYS_01148086");
        var e440Gf = MatchActive(@"PCI\VEN_8086&DEV_E440&SUBSYS_00948086");
        Check(e440Wh is { FamilyName: "BE211 (Panther Lake WH, experimental)" } &&
              e440WhOem is { FamilyName: "BE211 (Panther Lake WH, experimental)" } &&
              e440Gf == Ax211Sc && e440Gf.Capabilities == AdapterCapabilities.IntelDefault,
              "E440: WH subsystems become BE211, 0094 stays the AX211");
        Check(e440Wh is { } wh && wh.Capabilities == Be211Caps && wh.Capabilities.SupportsConcurrentWifi,
              "E440 WH does not carry Be211Caps with Concurrent Wi-Fi");
        Check(e440Wh is not null &&
              SameLaunch(BuildRadioLaunch(e440Wh, 149, "CN", null, true, false),
                         "nekodrop-radio.exe", "149", "--width", "80", "--country", "CN",
                         "--tx-window", "64", "--aggregate", "--bz-block-ack"),
              "E440 WH launch args carry --aggregate and --bz-block-ack, as the BE200's do");

        // Parsing: case, boundaries, other buses.
        Check(TryParsePciId("pci\\ven_8086&dev_43f0&subsys_00748086\\3&1", out var v1, out var d1) && v1 == "8086" && d1 == "43F0",
              "lower-case instance ID not parsed");
        Check(MatchActive("pci\\ven_8086&dev_43f0&subsys_00748086\\3&1") is not null, "lower-case instance ID not taken");
        Check(TryParsePciId("PCI\\VEN_8086&DEV_43F0", out _, out _), "bare hardware ID not parsed");
        Check(TryParsePciId("PCI\\VEN_8086&DEV_43F0\\3&1", out _, out _), "ID ending in '\\' not parsed");
        Check(!TryParsePciId("PCI\\VEN_8086&DEV_43F01&SUBSYS_0", out _, out _), "five-digit device ID parsed");
        Check(!TryParsePciId("PCI\\VEN_8086&DEV_43F", out _, out _), "three-digit device ID parsed");
        Check(!TryParsePciId("PCI\\VEN_80G6&DEV_43F0", out _, out _), "non-hex vendor ID parsed");
        Check(!TryParsePciId("PCI\\VEN_8086&SUBSYS_00748086", out _, out _), "ID without DEV_ parsed");
        Check(!TryParsePciId("USB\\VID_0BDA&PID_8812\\1", out _, out _), "USB ID parsed");
        Check(!TryParsePciId("", out _, out _), "empty ID parsed");
        Check(TryParseUsbId("usb\\vid_2357&pid_0150\\00e04c000001", out var uv, out var ud) && uv == "2357" && ud == "0150",
              "lower-case USB instance ID not parsed");
        Check(TryParseUsbId("USB\\VID_2357&PID_0150", out _, out _), "bare USB hardware ID not parsed");
        Check(TryParseUsbId("USB\\VID_2357&PID_0150&MI_00", out _, out _), "USB hardware ID ending in '&' not parsed");
        Check(!TryParseUsbId("USB\\VID_2357&PID_01501", out _, out _), "five-digit PID parsed");
        Check(!TryParseUsbId("USB\\VID_2357&PID_015", out _, out _), "three-digit PID parsed");
        Check(!TryParseUsbId("USB\\VID_23G7&PID_0150", out _, out _), "non-hex VID parsed");
        Check(!TryParseUsbId("USB\\VID_2357&REV_0150", out _, out _), "USB ID without PID_ parsed");
        Check(!TryParseUsbId("PCI\\VEN_8086&DEV_43F0", out _, out _), "PCI ID parsed as USB");
        Check(TryParseBusId(@"USB\VID_2357&PID_0150\1", out var ub, out _, out _) && ub == UsbBus, "USB bus not reported");
        Check(TryParseBusId(@"PCI\VEN_8086&DEV_43F0", out var pb, out _, out _) && pb == PciBus, "PCI bus not reported");
        Check(!TryParseBusId(@"ACPI\PNP0A08\0", out _, out _, out _) && !TryParseBusId("", out _, out _, out _),
              "another bus parsed");

        const string sofHrId = @"PCI\VEN_8086&DEV_7AF0&SUBSYS_00748086";
        var sofHr = MatchActive(sofHrId + @"&REV_11\3&1");
        Check(sofHr?.FamilyName == "AX201 (SoF/HR2)" &&
              MatchActive(sofHrId.ToLowerInvariant()) == sofHr && MatchActive(sofHrId + @"\3&1") == sofHr,
              "7AF0:00748086 SoF/HR2 variant not identified");
        foreach (var other in new[] { @"PCI\VEN_8086&DEV_7AF0", sofHrId + "0", sofHrId.Replace("00748086", "00908086"),
                                      sofHrId.Replace("00748086", "00741028"), @"PCI\VEN_8086&DEV_7AF0\SUBSYS_00748086",
                                      sofHrId.Replace("7AF0", "43F0") })
            Check(MatchActive(other) != sofHr, $"identified {other} as the SoF/HR2 variant");

        const string sofHr7A70Id = @"PCI\VEN_8086&DEV_7A70&SUBSYS_00748086";
        var sofHr7A70 = MatchActive(sofHr7A70Id + @"&REV_11\3&1");
        Check(sofHr7A70 == Ax201SofHr7A70 && sofHr7A70?.DeviceId == "7A70" &&
              sofHr7A70?.FamilyName == "AX201 (SoF/HR2)" && IsAx201SofHr(sofHr7A70) &&
              MatchActive(sofHr7A70Id.ToLowerInvariant()) == sofHr7A70 && MatchActive(sofHr7A70Id + @"\3&1") == sofHr7A70,
              "7A70:00748086 SoF/HR2 variant not identified");
        foreach (var other in new[] { @"PCI\VEN_8086&DEV_7A70", sofHr7A70Id + "0", sofHr7A70Id.Replace("00748086", "00908086"),
                                      sofHr7A70Id.Replace("00748086", "00741028"), @"PCI\VEN_8086&DEV_7A70\SUBSYS_00748086" })
            Check(!IsAx201SofHr(MatchActive(other)) && MatchActive(other)?.Capabilities == AdapterCapabilities.IntelDefault,
                  $"identified {other} as the SoF/HR2 variant");

        // Built-in Realtek RTL8852CE: active, Devourer backend, forced to on demand.
        const string rtl = "PCI\\VEN_10EC&DEV_C852&SUBSYS_C85210EC\\4&1";
        var r = MatchActive(rtl);
        if (r is null) fail.Add("10EC:C852 is not active");
        else
        {
            Check(Classify(rtl) == r, "10EC:C852 Classify and MatchActive disagree");
            Check(MatchActive("pci\\ven_10ec&dev_c852&subsys_c85210ec\\4&1") == r, "lower-case 10EC:C852 not taken");
            Check(r.HardwareId == "PCI\\VEN_10EC&DEV_C852", $"10EC:C852 hardware ID {r.HardwareId}");
            Check(r.VendorName == "Realtek" && r.Chip == ChipKind.Rtl8852, $"10EC:C852 vendor {r.VendorName} backend {r.Chip}");
            Check(!r.Capabilities.SupportsConcurrentWifi && !r.Capabilities.SupportsFastSend &&
                  !r.Capabilities.SupportsAggregate, "10EC:C852 capabilities");
            Check(r.Capabilities.MinBarBytes == 0x10000, $"10EC:C852 BAR {r.Capabilities.MinBarBytes:x}");
            Check(EffectiveMode(NetMode.Concurrent, r.Capabilities) == NetMode.OnDemand, "10EC:C852 Concurrent not forced to OnDemand");
            Check(EffectiveMode(NetMode.OnDemand, r.Capabilities) == NetMode.OnDemand, "10EC:C852 OnDemand changed");
            Check(EffectiveMode(NetMode.Off, r.Capabilities) == NetMode.Off, "10EC:C852 Off changed");
            Check(IsVendorProviderMatch(r, "Realtek Semiconductor Corp."), "Realtek provider not matched");
            Check(!IsVendorProviderMatch(r, "Intel"), "Intel provider matched as Realtek's");
            Check(!IsVendorProviderMatch(r, "winairdrop project"), "proxy provider matched as Realtek's");
        }
        // Built-in Realtek RTL8822CE (#437): same backend as the 8852, on demand only.
        const string rtl8822 = "PCI\\VEN_10EC&DEV_C822&SUBSYS_37501A3B&REV_00\\6&4FEFEC1&0&0030020B";
        var r822 = MatchActive(rtl8822);
        if (r822 is null) fail.Add("10EC:C822 is not active");
        else
        {
            Check(Classify(rtl8822) == r822, "10EC:C822 Classify and MatchActive disagree");
            Check(MatchActive("pci\\ven_10ec&dev_c822") == r822, "lower-case 10EC:C822 not taken");
            Check(r822.HardwareId == "PCI\\VEN_10EC&DEV_C822", $"10EC:C822 hardware ID {r822.HardwareId}");
            Check(r822.VendorName == "Realtek" && r822.Chip == ChipKind.Rtl8852,
                  $"10EC:C822 vendor {r822.VendorName} backend {r822.Chip}");
            Check(r822.FamilyName == "RTL8822CE (experimental)", $"10EC:C822 family name {r822.FamilyName}");
            Check(r822.ProxyService == "WUDFRd" && r822.ProxyProvider == "winairdrop project",
                  $"10EC:C822 proxy service/provider {r822.ProxyService} / {r822.ProxyProvider}");
            Check(EffectiveMode(NetMode.Concurrent, r822.Capabilities) == NetMode.OnDemand, "10EC:C822 Concurrent not forced to OnDemand");
            Check(EffectiveMode(NetMode.OnDemand, r822.Capabilities) == NetMode.OnDemand, "10EC:C822 OnDemand changed");
            Check(EffectiveMode(NetMode.Off, r822.Capabilities) == NetMode.Off, "10EC:C822 Off changed");
            Check(IsVendorProviderMatch(r822, "Realtek Semiconductor Corp."), "Realtek provider not matched for 10EC:C822");
            Check(IsVendorProviderMatch(r822, "Microsoft"), "in-box Microsoft provider not matched for 10EC:C822");
            Check(!IsVendorProviderMatch(r822, "Intel"), "Intel provider matched as 10EC:C822's");
            Check(!IsVendorProviderMatch(r822, "winairdrop project"), "proxy provider matched as 10EC:C822's");
        }
        // Built-in Realtek RTL8821CE: Jaguar2 on the 88xx plane, on demand only.
        const string rtl8821ce = "PCI\\VEN_10EC&DEV_C821&SUBSYS_C02417AA&REV_00\\00E04CFFFEC8210100";
        var c821 = MatchActive(rtl8821ce);
        if (c821 is null) fail.Add("10EC:C821 is not active");
        else
        {
            Check(Classify(rtl8821ce) == c821, "10EC:C821 Classify and MatchActive disagree");
            Check(MatchActive("pci\\ven_10ec&dev_c821") == c821, "lower-case 10EC:C821 not taken");
            Check(c821.HardwareId == "PCI\\VEN_10EC&DEV_C821", $"10EC:C821 hardware ID {c821.HardwareId}");
            Check(c821.VendorName == "Realtek" && c821.Chip == ChipKind.Rtl8821,
                  $"10EC:C821 vendor {c821.VendorName} backend {c821.Chip}");
            Check(c821.FamilyName == "RTL8821CE (experimental)", $"10EC:C821 family name {c821.FamilyName}");
            Check(c821.Capabilities == Rtl8821Caps && !c821.Capabilities.SupportsConcurrentWifi &&
                  !c821.Capabilities.SupportsFastSend && !c821.Capabilities.SupportsAggregate &&
                  c821.Capabilities.MinBarBytes == 0x10000, $"10EC:C821 capabilities {c821.Capabilities}");
            Check(c821.ProxyService == "WUDFRd" && c821.ProxyProvider == "winairdrop project",
                  $"10EC:C821 proxy service/provider {c821.ProxyService} / {c821.ProxyProvider}");
            Check(EffectiveMode(NetMode.Concurrent, c821.Capabilities) == NetMode.OnDemand, "10EC:C821 Concurrent not forced to OnDemand");
            Check(EffectiveMode(NetMode.OnDemand, c821.Capabilities) == NetMode.OnDemand, "10EC:C821 OnDemand changed");
            Check(EffectiveMode(NetMode.Off, c821.Capabilities) == NetMode.Off, "10EC:C821 Off changed");
            Check(IsVendorProviderMatch(c821, "Realtek Semiconductor Corp."), "Realtek provider not matched for 10EC:C821");
            Check(IsVendorProviderMatch(c821, "Microsoft"), "in-box Microsoft provider not matched for 10EC:C821");
            Check(!IsVendorProviderMatch(c821, "Intel"), "Intel provider matched as 10EC:C821's");
            Check(!IsVendorProviderMatch(c821, "winairdrop project"), "proxy provider matched as 10EC:C821's");
        }
        foreach (var dev in new[] { "B852", "B85B" })
        {
            var id = $"PCI\\VEN_10EC&DEV_{dev}&SUBSYS_54711A3B&REV_00\\4&1";
            var beRtl = MatchActive(id);
            if (beRtl is null) { fail.Add($"10EC:{dev} is not active"); continue; }
            Check(Classify(id) == beRtl, $"10EC:{dev} Classify and MatchActive disagree");
            Check(beRtl.VendorName == "Realtek" && beRtl.FamilyName == "RTL8852BE" && beRtl.Chip == ChipKind.Rtl8852,
                  $"10EC:{dev} vendor/family/backend");
            Check(!beRtl.Capabilities.SupportsConcurrentWifi && beRtl.Capabilities.MinBarBytes == 0x10000, $"10EC:{dev} capabilities");
            Check(EffectiveMode(NetMode.Concurrent, beRtl.Capabilities) == NetMode.OnDemand, $"10EC:{dev} Concurrent not forced to OnDemand");
        }
        Check(ManualProfile(@"PCI\VEN_10EC&DEV_B852", "rtl8852be") is { Chip: ChipKind.Rtl8852, RadioFamily: null },
              "manual rtl8852be profile");

        // Radio launch planning for Intel (Iwx) and Realtek (Devourer).
        static bool SameLaunch(RadioLaunch got, string exe, params string[] args) =>
            got.ExeName == exe && got.Args.SequenceEqual(args);

        foreach (var (variant, variantId, devId) in new[] { (sofHr, sofHrId, "7AF0"), (sofHr7A70, sofHr7A70Id, "7A70") })
        {
            if (variant is null) { fail.Add($"SoF/HR2 ({devId}) missing"); continue; }
            Check(variant.DeviceId == devId && IsAx201SofHr(variant) &&
                  variant.Chip == ChipKind.Iwx && variant.Capabilities is
                  { SupportsConcurrentWifi: true, SupportsFastSend: true, SupportsAggregate: true,
                    MinBarBytes: 0x2000, StationOn24GHz: true } &&
                  EffectiveMode(NetMode.Concurrent, variant.Capabilities) == NetMode.Concurrent,
                  $"SoF/HR2 ({devId}) must use the user-mode Intel backend with station support");
            RadioLaunch Plan(AdapterProfile profile, int channel, bool probe, string? staConf = null) =>
                BuildRadioLaunch(profile, channel, "CN", staConf, true, false, highThroughput: true, ax201SofChannel149Test20MHz: probe);
            var narrow = Plan(variant, 149, true);
            Check(narrow.AwdlHe80Override is false &&
                  SameLaunch(narrow, "nekodrop-radio.exe", "149", "--width", "20", "--country", "CN", "--tx-window", "64", "--aggregate"),
                  $"SoF/HR2 ({devId}) width probe must keep channel 149 and disable HE80 on both daemons");
            var ch44 = Plan(variant, 44, true);
            Check(ch44.AwdlHe80Override is false &&
                  SameLaunch(ch44, "nekodrop-radio.exe", "44", "--width", "20", "--country", "CN", "--tx-window", "64", "--aggregate"),
                  $"SoF/HR2 ({devId}) must use 20 MHz on channel 44 too");
            const string stationConfig = @"C:\run\sta.conf";
            var withStation = Plan(variant, 149, true, stationConfig);
            Check(withStation.AwdlHe80Override is false && SameLaunch(withStation, "nekodrop-radio.exe", "149", "--width", "20", "--country", "CN",
                                                      "--sta-config", stationConfig, "--tx-window", "64", "--aggregate"),
                  $"SoF/HR2 ({devId}) width probe must preserve the station config and disable HE80 on both daemons");
            var generic = MatchActive($@"PCI\VEN_8086&DEV_{devId}")!;
            Check(MatchActive(variantId.Replace("00748086", "00741028")) == generic && generic.Capabilities == AdapterCapabilities.IntelDefault,
                  $"{devId} with the same subsystem device but another subsystem vendor must keep its generic capabilities");
            var defaults = new ServiceConfig();
            var defaultLaunch = BuildRadioLaunch(variant, 149, "CN", null, true, false, highThroughput: defaults.HighThroughput,
                                                 ax201SofChannel149Test20MHz: defaults.Ax201SofChannel149Test20MHz ?? true);
            Check(defaults.Ax201SofChannel149Test20MHz is null && defaultLaunch.AwdlHe80Override is false &&
                  SameLaunch(defaultLaunch, "nekodrop-radio.exe", "149", "--width", "20", "--country", "CN", "--tx-window", "64", "--aggregate"),
                  $"SoF/HR2 ({devId}) clean configuration must use 20 MHz on channel 149");
            var optOut = System.Text.Json.JsonSerializer.Deserialize<ServiceConfig>("{\"Ax201SofChannel149Test20MHz\":false}")!;
            Check(optOut.Ax201SofChannel149Test20MHz is false, "SoF/HR2 20 MHz opt-out not read from service.json");
            var normal = Plan(variant, 149, false);
            Check(normal.AwdlHe80Override is null && normal.Args.SequenceEqual(Plan(generic, 149, false).Args) &&
                  SameLaunch(normal, "nekodrop-radio.exe", "149", "--width", "80", "--country", "CN", "--tx-window", "64", "--aggregate", "--he80"),
                  $"SoF/HR2 ({devId}) default launch changed");
            foreach (var (profile, channel) in new[] { (generic, 149), (generic, 44), (variant, 6) })
            {
                var original = Plan(profile, channel, false);
                var enabled = Plan(profile, channel, true);
                Check(original.AwdlHe80Override is null && enabled.AwdlHe80Override is null &&
                      original.Args.SequenceEqual(enabled.Args), $"SoF/HR2 ({devId}) probe escaped its scope");
            }
        }

        var iwx = ActiveProfiles[0];
        Check(iwx.Chip == ChipKind.Iwx, $"ActiveProfiles[0] backend {iwx.Chip}, expected Iwx");
        Check(SameLaunch(BuildRadioLaunch(iwx, 6, "", null, false, false),
                         "nekodrop-radio.exe", "6", "--width", "20", "--tx-window", "64"),
              "Iwx ch 6 default launch args");
        Check(SameLaunch(BuildRadioLaunch(iwx, 149, "JP", @"C:\run\sta.conf", true, true),
                         "nekodrop-radio.exe", "149", "--width", "80", "--country", "JP",
                         "--sta-config", @"C:\run\sta.conf", "--tx-window", "64", "--aggregate", "--fast-unlock"),
              "Iwx full flags launch args");
        Check(SameLaunch(BuildRadioLaunch(iwx, 149, "", @"C:\run\sta.conf", false, false, true),
                         "nekodrop-radio.exe", "149", "--width", "80", "--sta-config", @"C:\run\sta.conf",
                         "--tx-window", "64", "--coex-plan"),
              "Iwx coexistence plan launch args");
        Check(SameLaunch(BuildRadioLaunch(iwx, 149, "", null, false, false, btCoexBalanced: true),
                         "nekodrop-radio.exe", "149", "--width", "80", "--tx-window", "64", "--bt-coex", "1"),
              "Iwx balanced Bluetooth coexistence launch args");
        Check(SameLaunch(BuildRadioLaunch(iwx, 149, "", null, true, false, highThroughput: true),
                         "nekodrop-radio.exe", "149", "--width", "80", "--tx-window", "64", "--aggregate", "--he80"),
              "Iwx high-throughput launch args");
        if (r is not null)
        {
            Check(SameLaunch(BuildRadioLaunch(r, 6, "JP", @"C:\run\sta.conf", true, true),
                             "nekodrop-radio-rtl.exe", "6", "--width", "20"),
                  "Devourer ch 6 must strip all Intel flags");
            Check(SameLaunch(BuildRadioLaunch(r, 149, "", null, false, false, btCoexBalanced: true),
                             "nekodrop-radio-rtl.exe", "149", "--width", "80"),
                  "Devourer must not get --bt-coex");
            Check(SameLaunch(BuildRadioLaunch(r, 149, "", null, false, false),
                             "nekodrop-radio-rtl.exe", "149", "--width", "80"),
                  "Devourer ch 149 default launch args");
        }

        // Built-in Realtek RTL8922AE (10EC:8922): active, Rtw89 backend, forced to on demand, 1 MiB BAR.
        const string rtw89Id = "PCI\\VEN_10EC&DEV_8922&SUBSYS_892210EC&REV_01\\4&1";
        var r89 = MatchActive(rtw89Id);
        if (r89 is null) fail.Add("10EC:8922 is not active");
        else
        {
            Check(Classify(rtw89Id) == r89, "10EC:8922 Classify and MatchActive disagree");
            Check(MatchActive("pci\\ven_10ec&dev_8922&subsys_892210ec&rev_01\\4&1") == r89, "lower-case 10EC:8922 not taken");
            Check(r89.HardwareId == "PCI\\VEN_10EC&DEV_8922", $"10EC:8922 hardware ID {r89.HardwareId}");
            Check(r89.VendorName == "Realtek" && r89.FamilyName == "RTL8922AE" && r89.Chip == ChipKind.Rtw89,
                  $"10EC:8922 vendor {r89.VendorName} family {r89.FamilyName} backend {r89.Chip}");
            Check(!r89.Capabilities.SupportsConcurrentWifi && !r89.Capabilities.SupportsFastSend &&
                  !r89.Capabilities.SupportsAggregate, "10EC:8922 capabilities");
            Check(r89.Capabilities.MinBarBytes == 0x100000, $"10EC:8922 BAR {r89.Capabilities.MinBarBytes:x}");
            Check(EffectiveMode(NetMode.Concurrent, r89.Capabilities) == NetMode.OnDemand, "10EC:8922 Concurrent not forced to OnDemand");
            Check(EffectiveMode(NetMode.OnDemand, r89.Capabilities) == NetMode.OnDemand, "10EC:8922 OnDemand changed");
            Check(EffectiveMode(NetMode.Off, r89.Capabilities) == NetMode.Off, "10EC:8922 Off changed");
            Check(IsVendorProviderMatch(r89, "Realtek Semiconductor Corp."), "10EC:8922 Realtek provider not matched");
            Check(!IsVendorProviderMatch(r89, "Intel"), "Intel provider matched as Realtek 8922's");
            Check(!IsVendorProviderMatch(r89, "winairdrop project"), "proxy provider matched as Realtek 8922's");
            Check(SameLaunch(BuildRadioLaunch(r89, 6, "ZZ", @"C:\run\sta.conf", true, true, true, true, highThroughput: true),
                             "nekodrop-radio-rtw89.exe", "6", "--width", "20"),
                  "Rtw89 ch 6 launch args must strip unsupported flags and ZZ country");
            Check(SameLaunch(BuildRadioLaunch(r89, 149, "00", null, false, false),
                             "nekodrop-radio-rtw89.exe", "149", "--width", "80"),
                  "Rtw89 ch 149 launch args must omit 00 country");
            Check(SameLaunch(BuildRadioLaunch(r89, 149, "CA", @"C:\run\sta.conf", true, true, true, true, highThroughput: true),
                             "nekodrop-radio-rtw89.exe", "149", "--width", "80", "--country", "CA"),
                  "Rtw89 ch 149 launch args with CA country");
        }
        var mr89 = ManualProfile("PCI\\VEN_10EC&DEV_8922", "rtl8922ae");
        Check(mr89 is { Chip: ChipKind.Rtw89, RadioFamily: null }, "manual rtl8922ae profile");
        Check(ManualProfile(@"PCI\VEN_10EC&DEV_C852", "rtl8922ae") is null, "manual rtl8922ae rejects other Realtek device IDs");

        // Built-in TP-Link RTL8832CU (USB 2357:0150): active, the devourer radio over WinUSB,
        // on demand only, no register BAR, and --usb vid:pid on every launch.
        const string usbId = "USB\\VID_2357&PID_0150\\00e04c000001";
        var usb = MatchActive(usbId);
        if (usb is null) fail.Add("2357:0150 (USB) is not active");
        else
        {
            Check(Classify(usbId) == usb, "2357:0150 Classify and MatchActive disagree");
            Check(MatchActive("usb\\vid_2357&pid_0150\\00e04c000001") == usb, "lower-case 2357:0150 not taken");
            Check(MatchActive(@"USB\VID_2357&PID_0150") == usb, "bare USB hardware ID not taken");
            Check(usb.Bus == UsbBus && usb.HardwareId == "USB\\VID_2357&PID_0150", $"2357:0150 hardware ID {usb.HardwareId}");
            Check(usb.VendorName == "TP-Link" && usb.FamilyName == "RTL8832CU (USB)" && usb.Chip == ChipKind.Rtl8852Usb,
                  $"2357:0150 vendor {usb.VendorName} family {usb.FamilyName} backend {usb.Chip}");
            Check(usb.Capabilities == RtlUsbCaps && !usb.Capabilities.SupportsConcurrentWifi && !usb.Capabilities.SupportsFastSend &&
                  !usb.Capabilities.SupportsAggregate && usb.Capabilities.MinBarBytes == 0,
                  $"2357:0150 capabilities {usb.Capabilities}");
            Check(usb.ProxyInfName == "nekodrop_winusb.inf" && usb.ProxyInfStem == "nekodrop_winusb" &&
                  usb.ProxyService == "WinUSB" && usb.ProxyProvider == "winairdrop project",
                  $"2357:0150 INF {usb.ProxyInfName}, service {usb.ProxyService}");
            Check(EffectiveMode(NetMode.Concurrent, usb.Capabilities) == NetMode.OnDemand, "2357:0150 Concurrent not forced to OnDemand");
            Check(EffectiveMode(NetMode.OnDemand, usb.Capabilities) == NetMode.OnDemand, "2357:0150 OnDemand changed");
            Check(EffectiveMode(NetMode.Off, usb.Capabilities) == NetMode.Off, "2357:0150 Off changed");
            Check(SupportedOptions(usb) == RadioOptions.HighThroughput, "2357:0150 supported options");
            Check(IsVendorProviderMatch(usb, "Realtek Semiconductor Corp."), "2357:0150 Realtek provider not matched");
            Check(IsVendorProviderMatch(usb, "TP-Link Technologies Co., Ltd."), "2357:0150 TP-Link provider not matched");
            Check(!IsVendorProviderMatch(usb, "Intel"), "Intel provider matched as the USB adapter's");
            Check(!IsVendorProviderMatch(usb, "winairdrop project"), "proxy provider matched as the USB adapter's");
            Check(SameLaunch(BuildRadioLaunch(usb, 6, "", null, false, false),
                             "nekodrop-radio-rtl.exe", "6", "--width", "20", "--usb", "2357:0150"),
                  "USB ch 6 launch args");
            Check(SameLaunch(BuildRadioLaunch(usb, 149, "JP", @"C:\run\sta.conf", true, true, true, true, highThroughput: true),
                             "nekodrop-radio-rtl.exe", "149", "--width", "80", "--usb", "2357:0150"),
                  "USB launch args must strip every Intel flag and keep --usb");
            Check(BuildRadioLaunch(usb, 149, "JP", null, true, false, highThroughput: true).AwdlHe80Override is null,
                  "USB high throughput must reach awdld only");
        }
        // The USB model by hand, and the bus boundary in both directions.
        var musb = ManualProfile(@"USB\VID_2357&PID_0150", "rtl8832cu");
        Check(musb is { Bus: UsbBus, Chip: ChipKind.Rtl8852Usb, RadioFamily: null, VendorName: "TP-Link" } &&
              musb.HardwareId == "USB\\VID_2357&PID_0150" && musb.ProxyInfName == "nekodrop_winusb.inf" &&
              musb.ProxyService == "WinUSB" && musb.Capabilities == RtlUsbCaps &&
              SameLaunch(BuildRadioLaunch(musb, 44, "", null, false, false),
                         "nekodrop-radio-rtl.exe", "44", "--width", "80", "--usb", "2357:0150"),
              "manual rtl8832cu profile");
        Check(ManualProfile(@"USB\VID_2357&PID_9999", "rtl8832cu") is { Chip: ChipKind.Rtl8852Usb },
              "manual rtl8832cu on another TP-Link PID");
        Check(ManualProfile(@"USB\VID_0BDA&PID_8812", "rtl8832cu") is null, "another vendor's USB adapter accepted");
        Check(ManualProfile(@"PCI\VEN_2357&DEV_0150", "rtl8832cu") is null, "a PCI ID accepted for the USB model");
        Check(ManualProfile(@"USB\VID_2357&PID_0150", "rtl8852ce") is null, "a PCI model accepted for a USB card");
        Check(MatchActive(@"PCI\VEN_2357&DEV_0150") is null && MatchActive(@"USB\VID_10EC&PID_C852") is null,
              "an ID matched on the wrong bus");

        // Built-in Realtek RTL8821CU (USB 0BDA:C820, MI_02 WLAN function): Jaguar2 C8821C on the
        // same devourer radio over WinUSB, on demand only, 40 MHz on 5 GHz (HT MCS7/40), 20 MHz on
        // 2.4 GHz, SingleStream.
        const string rtl8821Id = @"USB\VID_0BDA&PID_C820&MI_02\7&1D92DF5B&0&0002";
        var rtl8821 = MatchActive(rtl8821Id);
        if (rtl8821 is null) fail.Add("0BDA:C820 (USB) is not active");
        else
        {
            Check(MatchActive(@"USB\VID_0BDA&PID_C820\123456") == rtl8821, "0BDA:C820 composite device not matched");
            Check(MatchActive(@"USB\VID_0BDA&PID_C820&MI_00\7&1D92DF5B&0&0001") is null &&
                  Classify(@"USB\VID_0BDA&PID_C820&MI_00") is null,
                  "0BDA:C820 Bluetooth function must not be classified as the Wi-Fi card");
            Check(rtl8821.Bus == UsbBus && rtl8821.HardwareId == "USB\\VID_0BDA&PID_C820", $"0BDA:C820 hardware ID {rtl8821.HardwareId}");
            Check(rtl8821.VendorName == "Realtek" && rtl8821.FamilyName == "RTL8821CU (USB, experimental)" && rtl8821.Chip == ChipKind.Rtl8821Usb,
                  $"0BDA:C820 vendor {rtl8821.VendorName} family {rtl8821.FamilyName} backend {rtl8821.Chip}");
            Check(rtl8821.Capabilities == Rtl8821UsbCaps && !rtl8821.Capabilities.SupportsConcurrentWifi && !rtl8821.Capabilities.SupportsFastSend &&
                  !rtl8821.Capabilities.SupportsAggregate && rtl8821.Capabilities.MinBarBytes == 0,
                  $"0BDA:C820 capabilities {rtl8821.Capabilities}");
            Check(rtl8821.ProxyInfName == "nekodrop_winusb.inf" && rtl8821.ProxyInfStem == "nekodrop_winusb" &&
                  rtl8821.ProxyService == "WinUSB" && rtl8821.ProxyProvider == "winairdrop project",
                  $"0BDA:C820 INF {rtl8821.ProxyInfName}, service {rtl8821.ProxyService}");
            Check(EffectiveMode(NetMode.Concurrent, rtl8821.Capabilities) == NetMode.OnDemand, "0BDA:C820 Concurrent not forced to OnDemand");
            Check(EffectiveMode(NetMode.OnDemand, rtl8821.Capabilities) == NetMode.OnDemand, "0BDA:C820 OnDemand changed");
            Check(EffectiveMode(NetMode.Off, rtl8821.Capabilities) == NetMode.Off, "0BDA:C820 Off changed");
            Check(SupportedOptions(rtl8821) == RadioOptions.None, "0BDA:C820 supported options");
            Check(IsVendorProviderMatch(rtl8821, "Realtek Semiconductor Corp."), "0BDA:C820 Realtek provider not matched");
            Check(!IsVendorProviderMatch(rtl8821, "winairdrop project"), "proxy provider matched as the RTL8821CU's");
            Check(SameLaunch(BuildRadioLaunch(rtl8821, 149, "", null, false, false),
                             "nekodrop-radio-rtl.exe", "149", "--width", "40", "--usb", "0bda:c820",
                             "--data-rate", "MCS7/40"),
                  "RTL8821CU ch 149 launch args");
            Check(SameLaunch(BuildRadioLaunch(rtl8821, 44, "JP", null, false, false),
                             "nekodrop-radio-rtl.exe", "44", "--width", "40", "--usb", "0bda:c820",
                             "--data-rate", "MCS7/40"),
                  "RTL8821CU ch 44 launch args");
            Check(SameLaunch(BuildRadioLaunch(rtl8821, 6, "", null, false, false),
                             "nekodrop-radio-rtl.exe", "6", "--width", "20", "--usb", "0bda:c820"),
                  "RTL8821CU ch 6 launch args");
            Check(BuildRadioLaunch(rtl8821, 149, "JP", null, true, false, highThroughput: true).AwdlHe80Override is false,
                  "RTL8821CU must not advertise HE80");
        }
        var m8821 = ManualProfile(@"USB\VID_0BDA&PID_C820&MI_02", "rtl8821cu");
        Check(m8821 is { Bus: UsbBus, Chip: ChipKind.Rtl8821Usb, RadioFamily: null, VendorName: "Realtek" } &&
              m8821.HardwareId == "USB\\VID_0BDA&PID_C820" && m8821.ProxyInfName == "nekodrop_winusb.inf" &&
              m8821.ProxyService == "WinUSB" && m8821.Capabilities == Rtl8821UsbCaps &&
              SameLaunch(BuildRadioLaunch(m8821, 149, "", null, false, false),
                         "nekodrop-radio-rtl.exe", "149", "--width", "40", "--usb", "0bda:c820",
                         "--data-rate", "MCS7/40"),
              "manual rtl8821cu profile");
        Check(ManualProfile(@"USB\VID_0BDA&PID_C820", "rtl8821cu") is { Chip: ChipKind.Rtl8821Usb }, "manual rtl8821cu bare hardware ID");
        Check(ManualProfile(@"USB\VID_2357&PID_0150", "rtl8821cu") is null, "another vendor's USB adapter accepted for rtl8821cu");
        Check(ManualProfile(@"PCI\VEN_0BDA&DEV_C820", "rtl8821cu") is null, "a PCI ID accepted for the rtl8821cu USB model");

        // Built-in MediaTek MT7902: active, Mt76 backend, Concurrent kept; the station
        // config and the country go to the radio, no Intel option does.
        var mt = MatchActive("PCI\\VEN_14C3&DEV_7902&SUBSYS_60401A3B&REV_00\\6&1");
        if (mt is null) fail.Add("14C3:7902 is not active");
        else
        {
            Check(mt.VendorName == "MediaTek" && mt.Chip == ChipKind.Mt7902, $"14C3:7902 vendor {mt.VendorName} backend {mt.Chip}");
            Check(mt.Capabilities.SupportsConcurrentWifi && !mt.Capabilities.SupportsFastSend &&
                  !mt.Capabilities.SupportsAggregate &&
                  !mt.Capabilities.StationOn24GHz, "14C3:7902 capabilities");
            Check(AdapterCapabilities.IntelDefault.StationOn24GHz, "Intel station must keep 2.4 GHz");
            Check(EffectiveMode(NetMode.Concurrent, mt.Capabilities) == NetMode.Concurrent, "14C3:7902 Concurrent changed");
            Check(SameLaunch(BuildRadioLaunch(mt, 44, "JP", @"C:\run\sta.conf", true, true, true, true, highThroughput: true),
                             "nekodrop-radio-mt.exe", "44", "--width", "80", "--country", "JP", "--sta-config", @"C:\run\sta.conf"),
                  "Mt76 MT7902 launch args with a station must omit --he80");
            Check(SameLaunch(BuildRadioLaunch(mt, 6, "", null, false, false),
                             "nekodrop-radio-mt.exe", "6", "--width", "20"),
                  "Mt76 ch 6 default launch args");
        }
        Check(MatchActive(@"PCI\VEN_14C3&DEV_7925&SUBSYS_60001A3B") is { } mt7925 &&
              EffectiveMode(NetMode.Concurrent, mt7925.Capabilities) == NetMode.Concurrent &&
              !mt7925.Capabilities.StationOn24GHz &&
              BuildRadioLaunch(mt7925, 149, "TW", null, true, true, ax201SofChannel149Test20MHz: true).AwdlHe80Override is false &&
              BuildRadioLaunch(mt7925, 149, "TW", null, true, true, highThroughput: true,
                               ax201SofChannel149Test20MHz: true).AwdlHe80Override is true &&
              SameLaunch(BuildRadioLaunch(mt7925, 6, "TW", @"C:\run\sta.conf", true, true),
                         "nekodrop-radio-mt.exe", "149", "--width", "80", "--mt7925", "--country", "TW",
                         "--sta-config", @"C:\run\sta.conf") &&
              SameLaunch(BuildRadioLaunch(mt7925, 6, "TW", @"C:\run\sta.conf", true, true, highThroughput: true),
                         "nekodrop-radio-mt.exe", "149", "--width", "80", "--mt7925", "--country", "TW",
                         "--sta-config", @"C:\run\sta.conf", "--he80") &&
              SameLaunch(BuildRadioLaunch(mt7925, 6, "JP", null, true, true),
                         "nekodrop-radio-mt.exe", "44", "--width", "80", "--mt7925", "--country", "JP"),
              "MT7925 launch: 5 GHz Concurrent & OnDemand, 80 MHz (149 in TW, 44 in JP, --he80 in high-throughput)");
        // RZ717 (#195) runs exactly as the MT7925, by hand too.
        Check(MatchActive(@"PCI\VEN_14C3&DEV_0717&SUBSYS_071714C3&REV_00\4&1") is { } rz717 &&
              rz717.FamilyName == "MT7925 (RZ717)" && rz717.Capabilities == Mt7925Caps && rz717.Chip == ChipKind.Mt7925 &&
              IsVendorProviderMatch(rz717, "MediaTek, Inc.") &&
              SameLaunch(BuildRadioLaunch(rz717, 6, "JP", null, true, true),
                         "nekodrop-radio-mt.exe", "44", "--width", "80", "--mt7925", "--country", "JP") &&
              ManualProfile(@"PCI\VEN_14C3&DEV_0717", "mt7925") is not null && ManualProfile(@"PCI\VEN_14C3&DEV_7902", "mt7925") is null,
              "RZ717 (14C3:0717) not run as the MT7925");
        // MT7927 under its three IDs: on demand only, 5 GHz at 80 MHz like the MT7925, --mt7927, by hand too.
        foreach (var (dev, family) in new[] { ("7927", "MT7927 (experimental)"), ("6639", "MT7927 (experimental)"),
                                              ("0738", "MT7927 (RZ738, experimental)") })
        {
            var id = $"PCI\\VEN_14C3&DEV_{dev}&SUBSYS_E0FE105B&REV_00\\6&1";
            Check(MatchActive(id) is { } mt7927 && mt7927.FamilyName == family && mt7927.Chip == ChipKind.Mt7927 &&
                  mt7927.Capabilities == Mt7927Caps && mt7927.Capabilities.MinBarBytes == 0x200000 &&
                  EffectiveMode(NetMode.Concurrent, mt7927.Capabilities) == NetMode.OnDemand &&
                  IsVendorProviderMatch(mt7927, "MediaTek, Inc.") && !IsVendorProviderMatch(mt7927, "winairdrop project") &&
                  CardCatalog.SupportedOptions(mt7927) == RadioOptions.HighThroughput &&
                  SameLaunch(BuildRadioLaunch(mt7927, 6, "TW", null, true, true),
                             "nekodrop-radio-mt.exe", "149", "--width", "80", "--mt7927", "--country", "TW") &&
                  SameLaunch(BuildRadioLaunch(mt7927, 6, "JP", null, true, true, highThroughput: true),
                             "nekodrop-radio-mt.exe", "44", "--width", "80", "--mt7927", "--country", "JP", "--he80") &&
                  ManualProfile(id, "mt7927")?.Chip == ChipKind.Mt7927 &&
                  ManualProfile(id, "mt7902") is { Chip: ChipKind.Mt7927 } asSibling && asSibling.Capabilities == Mt7927Caps &&
                  ManualProfile(id, "mt7925") is null,
                  $"14C3:{dev} not run as the MT7927 on demand");
        }
        Check(ManualProfile(@"PCI\VEN_14C3&DEV_7925", "mt7927") is null, "manual mt7927 accepted for an MT7925");
        Check(TapMac.Mt7925FirmwareMac("MT7927 firmware ____010000-20260407, MAC C4:13:75:01:02:03") == "C41375010203",
              "MT7927 factory MAC line not read");
        Check(Supervisor.NormalizeRadioLine("10:00:05.100 radio: ready on channel 149, waiting for a client") ==
                  "ready on channel 149, waiting for a client" &&
              Supervisor.NormalizeRadioLine("[+001.643s] radio: ready on channel 149, waiting for a client") ==
                  "ready on channel 149, waiting for a client" &&
              Supervisor.NormalizeRadioLine("radio: [+001.852s] event: wifi connected") ==
                  "event: wifi connected",
              "Supervisor radio line normalization");

        // Built-in MediaTek MT7922 / MT7921 / MT7920: active, MtkRadio backend, 1 MiB BAR.
        // MT7922 keeps Concurrent (5 GHz only); MT7921 (7961/0608) is forced to OnDemand (#72).
        foreach (var (dev, family, concurrent) in new[] { ("0616", "MT7922 (RZ616)", true), ("7922", "MT7922", true),
                                                          ("7920", "MT7920", true), ("7961", "MT7921", false), ("0608", "MT7921 (RZ608)", false) })
        {
            var id = $"PCI\\VEN_14C3&DEV_{dev}&SUBSYS_E0CD1A3B&REV_00\\4&1";
            var mtk = MatchActive(id);
            if (mtk is null) { fail.Add($"14C3:{dev} is not active"); continue; }
            Check(Classify(id) == mtk, $"14C3:{dev} Classify and MatchActive disagree");
            Check(MatchActive($"pci\\ven_14c3&dev_{dev.ToLowerInvariant()}&subsys_e0cd1a3b\\4&1") == mtk,
                  $"lower-case 14C3:{dev} not taken");
            Check(mtk.HardwareId == $"PCI\\VEN_14C3&DEV_{dev}", $"14C3:{dev} hardware ID {mtk.HardwareId}");
            Check(mtk.VendorName == "MediaTek" && mtk.FamilyName == family && mtk.Chip == ChipKind.Mt792x,
                  $"14C3:{dev} vendor {mtk.VendorName} family {mtk.FamilyName} backend {mtk.Chip}");
            Check(mtk.Capabilities.SupportsConcurrentWifi == concurrent && !mtk.Capabilities.SupportsFastSend &&
                  !mtk.Capabilities.SupportsAggregate &&
                  !mtk.Capabilities.StationOn24GHz,
                  $"14C3:{dev} capabilities");
            Check(mtk.Capabilities.MinBarBytes == 0x100000, $"14C3:{dev} BAR {mtk.Capabilities.MinBarBytes:x}");
            Check(EffectiveMode(NetMode.Concurrent, mtk.Capabilities) == (concurrent ? NetMode.Concurrent : NetMode.OnDemand),
                  $"14C3:{dev} Concurrent mode mismatch");
            Check(EffectiveMode(NetMode.OnDemand, mtk.Capabilities) == NetMode.OnDemand, $"14C3:{dev} OnDemand changed");
            Check(EffectiveMode(NetMode.Off, mtk.Capabilities) == NetMode.Off, $"14C3:{dev} Off changed");
            Check(IsVendorProviderMatch(mtk, "MediaTek, Inc."), $"14C3:{dev} MediaTek provider not matched");
            Check(IsVendorProviderMatch(mtk, "AMD"), $"14C3:{dev} AMD provider not matched");
            Check(!IsVendorProviderMatch(mtk, "Intel"), $"14C3:{dev} Intel provider matched as MediaTek's");
            Check(!IsVendorProviderMatch(mtk, "winairdrop project"), $"14C3:{dev} proxy provider matched as MediaTek's");
            Check(SameLaunch(BuildRadioLaunch(mtk, 149, "JP", @"C:\run\sta.conf", true, true, true, true),
                             "nekodrop-radio-mtk.exe", "149", "--width", "80", "--country", "JP",
                             "--sta-config", @"C:\run\sta.conf"),
                  $"MtkRadio 14C3:{dev} ch 149 launch args with a station");
            Check(SameLaunch(BuildRadioLaunch(mtk, 6, "ZZ", null, false, false),
                             "nekodrop-radio-mtk.exe", "6", "--width", "20"),
                  $"MtkRadio 14C3:{dev} ch 6 launch args (ZZ omitted)");
            Check(SameLaunch(BuildRadioLaunch(mtk, 44, "00", null, false, false),
                             "nekodrop-radio-mtk.exe", "44", "--width", "80"),
                  $"MtkRadio 14C3:{dev} ch 44 launch args (00 omitted)");
            Check(SameLaunch(BuildRadioLaunch(mtk, 149, "JP", null, false, false, highThroughput: true),
                             "nekodrop-radio-mtk.exe", "149", "--width", "80", "--country", "JP", "--he80"),
                  $"MtkRadio 14C3:{dev} high-throughput launch args");
        }

        // Driver-store fallback when no vendor INF was recorded: the newest Net INF naming the card, never ours.
        {
            var p7922 = Classify(@"PCI\VEN_14C3&DEV_7922")!;
            var t0 = new DateTime(2026, 1, 1, 0, 0, 0, DateTimeKind.Utc);
            var mtk = "[Version]\r\nClass=Net\r\nProvider=%MTK%\r\n[MTK.NTamd64]\r\n%D%=I,PCI\\VEN_14C3&DEV_7922&SUBSYS_59111A3B\r\n";
            var other = "[Version]\nClass=Net\n[M]\n%D%=I,PCI\\VEN_14C3&DEV_7902\n";
            var five = "[Version]\nClass=Net\n[M]\n%D%=I,PCI\\VEN_14C3&DEV_79221\n";
            var bt = "[Version]\nClass=Bluetooth\n[M]\n%D%=I,PCI\\VEN_14C3&DEV_7922\n";
            var ours = "[Version]\nClass=Net\nProvider=\"winairdrop project\"\n; winawdl_regproxy\n%D%=I,PCI\\VEN_14C3&DEV_7922\n";
            Check(Card.PickVendorInf([(@"C:\Windows\INF\oem12.inf", mtk, t0), (@"C:\Windows\INF\oem13.inf", other, t0.AddDays(9)),
                                      (@"C:\Windows\INF\oem14.inf", five, t0.AddDays(9)), (@"C:\Windows\INF\oem15.inf", bt, t0.AddDays(9)),
                                      (@"C:\Windows\INF\oem88.inf", ours, t0.AddDays(9))], p7922) == @"C:\Windows\INF\oem12.inf",
                  "driver-store fallback did not pick the card's vendor INF");
            Check(Card.PickVendorInf([(@"C:\Windows\INF\oem88.inf", ours, t0), (@"C:\Windows\INF\oem13.inf", other, t0)], p7922) == "",
                  "driver-store fallback picked nekodrop's own or another chip's INF");
            Check(Card.PickVendorInf([(@"C:\Windows\INF\oem12.inf", mtk, t0), (@"C:\Windows\INF\oem16.inf", mtk, t0.AddDays(1))], p7922) ==
                  @"C:\Windows\INF\oem16.inf", "driver-store fallback did not prefer the newest INF");
        }

        // The same fallback for the USB adapter: the vendor's Net INF naming its USB ID, never nekodrop's WinUSB INF.
        {
            var pusb = Classify(@"USB\VID_2357&PID_0150")!;
            var t0 = new DateTime(2026, 1, 1, 0, 0, 0, DateTimeKind.Utc);
            var rtlUsb = "[Version]\r\nClass=Net\r\nProvider=%Realtek%\r\n[Realtek.NTamd64]\r\n%D%=I,USB\\VID_2357&PID_0150\r\n";
            var oursUsb = "[Version]\nClass=Net\nProvider=\"winairdrop project\"\n; nekodrop_winusb\n%D%=I,USB\\VID_2357&PID_0150\n";
            var pciOnly = "[Version]\nClass=Net\n[M]\n%D%=I,PCI\\VEN_10EC&DEV_C852\n";
            Check(Card.PickVendorInf([(@"C:\Windows\INF\oem20.inf", rtlUsb, t0), (@"C:\Windows\INF\oem21.inf", oursUsb, t0.AddDays(9)),
                                      (@"C:\Windows\INF\oem22.inf", pciOnly, t0.AddDays(9))], pusb) == @"C:\Windows\INF\oem20.inf",
                  "USB driver-store fallback did not pick the adapter's vendor INF");
        }

        // Every backend kind, profile and manual model has a registered radio backend.
        foreach (var k in Enum.GetValues<ChipKind>())
        {
            var module = RadioBackends.Chip(k);
            Check(module.Kind == k && module.Vendor == RadioBackends.VendorOf(k) &&
                  RadioBackends.Vendor(k).Chips.Count(c => c.Kind == k) == 1, $"chip {k}: not exactly one module in its vendor's backend");
        }
        foreach (var p in AllProfiles)
            // A USB adapter carries the brand's VID, which is not the chip maker's PCI vendor ID.
            Check(p.Bus == UsbBus ? RadioBackends.Vendor(p.Chip).UsbVendorIds.Contains(p.VendorId)
                                  : RadioBackends.Vendor(p.Chip).PciVendorIds.Contains(p.VendorId),
                  $"{p.VendorId}:{p.DeviceId} chip {p.Chip} is another vendor's");

        // Manual models: by vendor, Intel ones pass --family, Realtek none.
        var mq = ManualProfile("PCI\\VEN_8086&DEV_9999&SUBSYS_00748086\\3&1", "qu");
        if (mq is null) fail.Add("manual qu on 8086:9999 refused");
        else
        {
            Check(mq.HardwareId == "PCI\\VEN_8086&DEV_9999" && mq.Chip == ChipKind.Iwx && mq.RadioFamily == "qu",
                  $"manual qu profile {mq.HardwareId} {mq.Chip} {mq.RadioFamily}");
            Check(SameLaunch(BuildRadioLaunch(mq, 6, "", null, false, false),
                             "nekodrop-radio.exe", "6", "--width", "20", "--tx-window", "64", "--family", "qu"),
                  "manual qu launch args");
        }
        var mr = ManualProfile("PCI\\VEN_10EC&DEV_C852", "rtl8852ce");
        Check(mr is { Chip: ChipKind.Rtl8852, RadioFamily: null }, "manual rtl8852ce profile");
        var mrBe = ManualProfile("PCI\\VEN_10EC&DEV_B852", "rtl8852be");
        Check(mrBe is { Chip: ChipKind.Rtl8852, RadioFamily: null }, "manual rtl8852be profile");
        Check(MatchActive(@"PCI\VEN_10EC&DEV_B852&SUBSYS_54711A3B\4&1") is { Chip: ChipKind.Rtl8852, FamilyName: "RTL8852BE" },
              "10EC:B852 is not active");
        Check(MatchActive(@"PCI\VEN_10EC&DEV_B85B&SUBSYS_88E3103C\4&1") is { Chip: ChipKind.Rtl8852, FamilyName: "RTL8852BE" },
              "10EC:B85B is not active");
        var mm = ManualProfile("PCI\\VEN_14C3&DEV_7922", "mt7922");
        Check(mm is { Chip: ChipKind.Mt792x, RadioFamily: null }, "manual mt7922 profile");
        Check(ManualProfile("PCI\\VEN_10EC&DEV_C852", "qu") is null, "an Intel model accepted for a Realtek card");
        Check(ManualProfile("PCI\\VEN_10EC&DEV_C852", "be200") is null, "be200 model accepted for a Realtek card");
        Check(ManualProfile("PCI\\VEN_8086&DEV_2723", "nope") is null, "an unknown model accepted");
        Check(ManualProfile("USB\\VID_0BDA&PID_8812", "rtl8852ce") is null, "a USB device accepted");
        Check(ManualModels.Select(x => x.Key).Distinct().Count() == ManualModels.Count, "duplicate manual model keys");

        // The AX211 that shares the BE201's device ID (#383) runs like the one on 8086:7740.
        foreach (var sub in new[] { "0090", "0094", "0098", "009C", "009c" })
            Check(MatchActive($@"PCI\VEN_8086&DEV_A840&SUBSYS_{sub}8086&REV_10\3&11583659&1&A3") == Ax211Bz, $"8086:A840 subsystem {sub} is not AX211");
        foreach (var sub in new[] { "00E08086", "00E48086", "00E88086", "00EC8086", "00948087", "009480861" })
            Check(MatchActive($@"PCI\VEN_8086&DEV_A840&SUBSYS_{sub}&REV_10\3&1") is { FamilyName: "BE201 (experimental)" }, $"8086:A840 subsystem {sub} is not BE201");
        Check(MatchActive(@"PCI\VEN_8086&DEV_7740") is { } bz7740 && Ax211Bz.Capabilities == bz7740.Capabilities &&
              SupportedOptions(Ax211Bz) == SupportedOptions(bz7740), "8086:A840 AX211 differs from 8086:7740");

        // Integrated BE201 uses its PCI ID for detection, with no --family override.
        var be201 = MatchActive(@"PCI\VEN_8086&DEV_A840");
        Check(be201 is { FamilyName: "BE201 (experimental)", RadioFamily: null } &&
              SameLaunch(BuildRadioLaunch(be201, 6, "", null, true, false),
                         "nekodrop-radio.exe", "6", "--width", "20"),
              "8086:A840 launch args must use PCI detection");
        Check(be201 is not null && EffectiveMode(NetMode.Concurrent, be201.Capabilities) == NetMode.Concurrent,
              "8086:A840 Concurrent changed");
        Check(be201 is not null &&
              SameLaunch(BuildRadioLaunch(be201, 149, "JP", @"C:\run\sta.conf", true, false),
                         "nekodrop-radio.exe", "149", "--width", "80", "--country", "JP",
                         "--sta-config", @"C:\run\sta.conf"),
              "8086:A840 concurrent launch args");
        // Every experimental option on: the radio takes the station ones, and neither it nor awdld gets high throughput
        // (the Bz/MLD radio has no A-MPDU sending to carry HE80).
        var be201All = be201 is null ? null : BuildRadioLaunch(be201, 149, "JP", @"C:\run\sta.conf", true, true, true, true, true);
        Check(be201All is not null &&
              SameLaunch(be201All, "nekodrop-radio.exe", "149", "--width", "80", "--country", "JP", "--sta-config", @"C:\run\sta.conf",
                         "--fast-unlock", "--coex-plan", "--bt-coex", "1") &&
              be201All.AwdlHe80Override is false,
              "8086:A840 experimental options");
        Check(be201 is not null &&
              SupportedOptions(be201) ==
                  (RadioOptions.FastUnlock | RadioOptions.CoexPlan | RadioOptions.DataPlaneAccel | RadioOptions.StationWifi6) &&
              !be201.Capabilities.SupportsHotMacRotation,
              "8086:A840 supported options");
        // BE201 on Arrow Lake-H (8086:7740, subsystem 00E4, #347).
        foreach (var sub in new[] { "00E08086", "00E48086", "00E88086", "00EC8086", "00e48086" })
            Check(MatchActive($@"PCI\VEN_8086&DEV_7740&SUBSYS_{sub}&REV_00\3&1") == Be201Arl, $"8086:7740 subsystem {sub} is not BE201");
        var bz7740Default = MatchActive(@"PCI\VEN_8086&DEV_7740");
        foreach (var sub in new[] { "00E48087", "01108086" })
            Check(bz7740Default is not null && MatchActive($@"PCI\VEN_8086&DEV_7740&SUBSYS_{sub}&REV_00\3&1") == bz7740Default, $"8086:7740 subsystem {sub} must stay AX203");
        Check(MatchActive(@"PCI\VEN_8086&DEV_77400&SUBSYS_00E48086") is null, "5-digit DEV_77400 matched as 7740");
        var arlBe201 = MatchActive(@"PCI\VEN_8086&DEV_7740&SUBSYS_00E48086&REV_00\3&1");
        Check(arlBe201 is { FamilyName: "BE201 (experimental)", DeviceId: "7740", RadioFamily: null } &&
              arlBe201.Capabilities == Be201Caps &&
              EffectiveMode(NetMode.Concurrent, arlBe201.Capabilities) == NetMode.Concurrent &&
              be201 is not null && SupportedOptions(arlBe201) == SupportedOptions(be201),
              "8086:7740 BE201 capabilities/options must match 8086:A840 BE201");
        Check(arlBe201 is not null && be201 is not null &&
              SameLaunch(BuildRadioLaunch(arlBe201, 6, "", null, true, false),
                         "nekodrop-radio.exe", "6", "--width", "20") &&
              BuildRadioLaunch(arlBe201, 149, "JP", @"C:\run\sta.conf", true, true, true, true, true)
                  .Args.SequenceEqual(BuildRadioLaunch(be201, 149, "JP", @"C:\run\sta.conf", true, true, true, true, true).Args),
              "8086:7740 BE201 launch args must match 8086:A840 BE201");
        Check(bz7740Default is not null && arlBe201 is not null &&
              bz7740Default.Capabilities == AdapterCapabilities.IntelDefault &&
              SupportedOptions(bz7740Default) != SupportedOptions(arlBe201) &&
              !BuildRadioLaunch(bz7740Default, 149, "", null, true, false).Args
                  .SequenceEqual(BuildRadioLaunch(arlBe201, 149, "", null, true, false).Args),
              "8086:7740 AX203 default must stay unchanged");
        Check(MatchActive(@"PCI\VEN_8086&DEV_43F0") is { } ax201 &&
              SupportedOptions(ax201) ==
                  (RadioOptions.FastUnlock | RadioOptions.CoexPlan | RadioOptions.HighThroughput | RadioOptions.DataPlaneAccel | RadioOptions.StationWifi6) &&
              ax201.Capabilities.SupportsHotMacRotation,
              "8086:43F0 supported options");
        Check(Ax211Bz.Capabilities.SupportsHotMacRotation, "8086:A840 AX211 supports hot MAC rotation");
        Check(MatchActive(@"PCI\VEN_14C3&DEV_0616") is { } rz616 && rz616.Capabilities.SupportsHotMacRotation,
              "14C3:0616 supports hot MAC rotation");
        Check(MatchActive(@"PCI\VEN_10EC&DEV_8922") is { } rtw89 && rtw89.Capabilities.SupportsHotMacRotation,
              "10EC:8922 supports hot MAC rotation");
        foreach (var optOut in new[] { @"PCI\VEN_10EC&DEV_C852", @"USB\VID_2357&PID_0150",
                                       @"PCI\VEN_14C3&DEV_7902", @"PCI\VEN_14C3&DEV_7925", @"PCI\VEN_14C3&DEV_7927" })
            Check(MatchActive(optOut) is { } pOpt && !pOpt.Capabilities.SupportsHotMacRotation,
                  $"{optOut} must opt out of hot MAC rotation (-R)");
        Check(MatchActive(@"PCI\VEN_10EC&DEV_C852") is { } rtl852 &&
              SupportedOptions(rtl852) == RadioOptions.HighThroughput, "10EC:C852 supported options");
        // Every card with every experimental option on: the launch carries only what its backend says it acts on.
        foreach (var p in ActiveProfiles)
        {
            var supported = SupportedOptions(p);
            var launch = BuildRadioLaunch(p, 149, "JP", @"C:\run\sta.conf", true, true, true, true, true);
            string id = $"{p.VendorId}:{p.DeviceId}";
            Check(supported.HasFlag(RadioOptions.FastUnlock) || !launch.Args.Contains("--fast-unlock"), $"{id} --fast-unlock without support");
            Check(supported.HasFlag(RadioOptions.CoexPlan) || !launch.Args.Contains("--coex-plan"), $"{id} --coex-plan without support");
            Check(supported.HasFlag(RadioOptions.HighThroughput) || (!launch.Args.Contains("--he80") && launch.AwdlHe80Override is false),
                  $"{id} high throughput without support");
            Check(p.Chip != ChipKind.Iwx || supported.HasFlag(RadioOptions.HighThroughput) == launch.Args.Contains("--he80"),
                  $"{id} --he80 disagrees with its supported options");
        }
        // The MediaTek stations write their TAP frames on the threads sta.conf asks for; no card but the Intel ones is Wi-Fi 6 capable.
        Check(MatchActive(@"PCI\VEN_14C3&DEV_7902") is { } mt7902Profile &&
              SupportedOptions(mt7902Profile) == (RadioOptions.HighThroughput | RadioOptions.DataPlaneAccel) &&
              BuildRadioLaunch(mt7902Profile, 44, "JP", null, true, false, highThroughput: true).AwdlHe80Override is null,
              "14C3:7902 supported options");

        // Experimental Intel BE200 (8086:272B): active like the other cards, Concurrent & on demand, --family be200.
        const string be200 = "PCI\\VEN_8086&DEV_272B&SUBSYS_00F48086&REV_1A\\4&1";
        var be = MatchActive(be200);
        Check(be is { Active: true, Chip: ChipKind.Iwx, VendorName: "Intel", RadioFamily: "be200" }, "8086:272B active profile");
        if (be is not null)
        {
            Check(be.Capabilities.SupportsConcurrentWifi && be.Capabilities.StationOn24GHz &&
                  be.Capabilities.SupportsFastSend && be.Capabilities.SupportsAggregate &&
                  !be.Capabilities.SupportsHotMacRotation &&
                  be.Capabilities.MinBarBytes == 0x2000,
                  "8086:272B capabilities");
            Check(EffectiveMode(NetMode.Concurrent, be.Capabilities) == NetMode.Concurrent, "8086:272B runs Concurrent");
            Check(EffectiveMode(NetMode.OnDemand, be.Capabilities) == NetMode.OnDemand, "8086:272B OnDemand changed");
            Check(SameLaunch(BuildRadioLaunch(be, 6, "", null, true, false),
                             "nekodrop-radio.exe", "6", "--width", "20", "--tx-window", "64", "--aggregate", "--bz-block-ack",
                             "--family", "be200"),
                  "8086:272B on-demand launch args");
            Check(SameLaunch(BuildRadioLaunch(be, 149, "JP", @"C:\run\sta.conf", true, false),
                             "nekodrop-radio.exe", "149", "--width", "80", "--country", "JP",
                             "--sta-config", @"C:\run\sta.conf", "--tx-window", "64", "--aggregate", "--bz-block-ack",
                             "--family", "be200"),
                  "8086:272B concurrent launch args");
            Check(SameLaunch(BuildRadioLaunch(be, 149, "JP", @"C:\run\sta.conf", false, false),
                             "nekodrop-radio.exe", "149", "--width", "80", "--country", "JP",
                             "--sta-config", @"C:\run\sta.conf", "--tx-window", "64", "--bz-block-ack", "--family", "be200"),
                  "8086:272B launch args with aggregation off");
            Check(!new IwxChip().Supported(be).HasFlag(RadioOptions.HighThroughput), "8086:272B never takes --he80");
        }
        var mbe = ManualProfile(be200, "be200");
        if (mbe is null) fail.Add("manual be200 on 8086:272B refused");
        else
        {
            Check(mbe.Active && mbe.Chip == ChipKind.Iwx && mbe.RadioFamily == "be200",
                  $"manual be200 profile {mbe.HardwareId} {mbe.Chip} {mbe.RadioFamily}");
            Check(mbe.Capabilities.SupportsConcurrentWifi && mbe.Capabilities.StationOn24GHz &&
                  mbe.Capabilities.SupportsFastSend && mbe.Capabilities.SupportsAggregate &&
                  !mbe.Capabilities.SupportsHotMacRotation &&
                  mbe.Capabilities.MinBarBytes == 0x2000,
                  "manual be200 capabilities");
            Check(EffectiveMode(NetMode.Concurrent, mbe.Capabilities) == NetMode.Concurrent, "be200 runs Concurrent");
            Check(SameLaunch(BuildRadioLaunch(mbe, 149, "JP", @"C:\run\sta.conf", true, true, true, true),
                             "nekodrop-radio.exe", "149", "--width", "80", "--country", "JP",
                             "--sta-config", @"C:\run\sta.conf", "--tx-window", "64", "--aggregate",
                             "--fast-unlock", "--coex-plan", "--bt-coex", "1", "--bz-block-ack", "--family", "be200"),
                  "manual be200 launch args");
            var mbeOther = ManualProfile(@"PCI\VEN_8086&DEV_9999", "be200");
            Check(mbeOther is not null && !new IwxChip().Supported(mbeOther).HasFlag(RadioOptions.HighThroughput),
                  "manual be200 on another device never takes --he80");
        }

        // Ethernet chips from the same vendors and Wi-Fi cards nekodrop does not know.
        foreach (var other in new[] { "PCI\\VEN_8086&DEV_15F3&SUBSYS_00008086\\1", "PCI\\VEN_10EC&DEV_8168&SUBSYS_00000000\\1",
                                      "PCI\\VEN_14C3&DEV_7663&SUBSYS_00000000\\1", "PCI\\VEN_8086&DEV_2729&SUBSYS_00908086\\1" })
        {
            Check(MatchActive(other) is null, $"{other} would be taken");
            Check(Classify(other) is null, $"{other} is classified");
        }

        // The vendor's driver is told from the proxy's, OEM repackages included.
        var i = ActiveProfiles[0];
        Check(!IsVendorProviderMatch(i, "winairdrop project"), "proxy provider matched as Intel's");
        Check(!IsVendorProviderMatch(i, "WinAirDrop Project"), "proxy provider (other case) matched as Intel's");
        Check(!IsVendorProviderMatch(i, ""), "empty provider matched");
        Check(IsVendorProviderMatch(i, "Intel"), "\"Intel\" not matched");
        Check(IsVendorProviderMatch(i, "Intel Corporation"), "\"Intel Corporation\" not matched");
        Check(IsVendorProviderMatch(i, "Killer"), "\"Killer\" not matched");
        Check(!IsVendorProviderMatch(i, "Realtek Semiconductor Corp."), "Realtek provider matched as Intel's");

        // The list itself.
        var dup = AllProfiles.GroupBy(p => p.Bus + ":" + p.VendorId + ":" + p.DeviceId).Where(g => g.Count() > 1).Select(g => g.Key).ToArray();
        Check(dup.Length == 0, "duplicate IDs: " + string.Join(", ", dup));
        foreach (var p in AllProfiles)
        {
            var key = $"{p.VendorId}:{p.DeviceId}";
            Check(IsHex4(p.VendorId) && p.VendorId == p.VendorId.ToUpperInvariant() &&
                  IsHex4(p.DeviceId) && p.DeviceId == p.DeviceId.ToUpperInvariant(), $"{key}: IDs must be four upper-case hex digits");
            Check(p.Bus is PciBus or UsbBus, $"{key}: unknown bus {p.Bus}");
            Check(p.VendorName != "" && p.FamilyName != "" && p.ProxyInfName != "" && p.ProxyService != "" &&
                  p.ProxyProvider != "" && p.VendorProviderPatterns.Length > 0 && p.VendorProviderPatterns.All(s => s != ""),
                  $"{key}: empty field");
            // A PCI card needs a register BAR; WinUSB exposes none.
            Check(p.Bus == UsbBus ? p.Capabilities.MinBarBytes == 0 : p.Capabilities.MinBarBytes > 0, $"{key}: minimum BAR");
            Check(TryParseBusId(p.HardwareId, out var hb, out var hv, out var hd) && hb == p.Bus && hv == p.VendorId && hd == p.DeviceId,
                  $"{key}: hardware ID {p.HardwareId} does not parse back");
        }
        return fail;
    }
}
