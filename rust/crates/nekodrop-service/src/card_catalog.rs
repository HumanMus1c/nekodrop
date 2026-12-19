// SPDX-License-Identifier: GPL-2.0-only
//! Complete 40-profile PCIe/USB Wi-Fi hardware catalog matching `app/service/CardCatalog.cs`
//! (v2.9.8), plus strict PnP hardware/instance ID parsing, subsystem classification,
//! manual model overrides, vendor driver matching, and dynamic NPP-Radio v1 plugin profiles.

use crate::config::NetMode;
use nekodrop_contracts::radio_manifest::{
    RadioBus, RadioDriverKind, RadioPluginManifest, RadioProtocolKind,
};
use serde::{Deserialize, Serialize};
use std::path::Path;

/// Alias for the adapter bus (`RadioBus::Pci` / `RadioBus::Usb`).
pub type RadioBusKind = RadioBus;

pub const PROXY_INF: &str = "winawdl_regproxy.inf";
pub const PROXY_SERVICE: &str = "WUDFRd";
pub const PROXY_PROVIDER: &str = "winairdrop project";
pub const USB_PROXY_INF: &str = "nekodrop_winusb.inf";
pub const USB_PROXY_SERVICE: &str = "WinUSB";

const INTEL_PROVIDERS: &[&str] = &["Intel", "Killer", "Rivet Networks"];
const REALTEK_PROVIDERS: &[&str] = &["Realtek"];
const TPLINK_USB_PROVIDERS: &[&str] = &["Realtek", "TP-Link"];
const MEDIATEK_PROVIDERS: &[&str] = &["MediaTek"];
const MTK_RADIO_PROVIDERS: &[&str] = &["MediaTek", "AMD"];

const AX201_SOF_HR_ID: &str = r"PCI\VEN_8086&DEV_7AF0&SUBSYS_00748086";
const AX201_SOF_HR_7A70_ID: &str = r"PCI\VEN_8086&DEV_7A70&SUBSYS_00748086";
const E440_GF_SUBSYS_ID: &str = r"PCI\VEN_8086&DEV_E440&SUBSYS_00948086";
/// 8086:A840 on these subsystems is an AX211 (GF radio), not a BE201 (Intel's netwtw6e.inf, #383).
const AX211_BZ_SUBSYS_IDS: [&str; 4] = [
    r"PCI\VEN_8086&DEV_A840&SUBSYS_00908086",
    r"PCI\VEN_8086&DEV_A840&SUBSYS_00948086",
    r"PCI\VEN_8086&DEV_A840&SUBSYS_00988086",
    r"PCI\VEN_8086&DEV_A840&SUBSYS_009C8086",
];
/// 8086:7740 on these subsystems is the Wi-Fi 7 BE201 (FM radio) on Arrow Lake
/// (Intel's netwtw6e.inf, #347), not the AX203 (HR) or AX211 (GF) of the same ID.
const BE201_ARL_SUBSYS_IDS: [&str; 4] = [
    r"PCI\VEN_8086&DEV_7740&SUBSYS_00E08086",
    r"PCI\VEN_8086&DEV_7740&SUBSYS_00E48086",
    r"PCI\VEN_8086&DEV_7740&SUBSYS_00E88086",
    r"PCI\VEN_8086&DEV_7740&SUBSYS_00EC8086",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ChipKind {
    Iwx,
    Rtl8852,
    /// RTL8821CE (10EC:C821, Jaguar2 C8821C, 1T1R) on the devourer 88xx PCIe plane.
    Rtl8821,
    Rtl8852Usb,
    Rtl8821Usb,
    Rtw89,
    Mt7902,
    Mt7925,
    Mt7927,
    Mt792x,
    Plugin,
}

impl ChipKind {
    /// All 10 built-in chip kinds (excluding external `Plugin`).
    pub const BUILTINS: &'static [ChipKind] = &[
        ChipKind::Iwx,
        ChipKind::Rtl8852,
        ChipKind::Rtl8821,
        ChipKind::Rtl8852Usb,
        ChipKind::Rtl8821Usb,
        ChipKind::Rtw89,
        ChipKind::Mt7902,
        ChipKind::Mt7925,
        ChipKind::Mt7927,
        ChipKind::Mt792x,
    ];
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AdapterCapabilities {
    pub supports_concurrent_wifi: bool,
    pub supports_fast_send: bool,
    pub supports_aggregate: bool,
    pub min_bar_bytes: u32,
    pub station_on_24ghz: bool,
}

impl AdapterCapabilities {
    pub const INTEL_DEFAULT: Self = Self {
        supports_concurrent_wifi: true,
        supports_fast_send: true,
        supports_aggregate: true,
        min_bar_bytes: 0x2000,
        station_on_24ghz: true,
    };
    /// Intel BE200 (Bz/Gl, Wi-Fi 7, FM radio): concurrent Wi-Fi via late_listener
    /// (matching BE201) + fast-send window (`--tx-window 64`). It takes
    /// `--aggregate` on the same MLD listener path as the BE211 (experimental);
    /// without it the AirDrop send ran at about 4 MB/s.
    pub const BE200: Self = Self {
        supports_concurrent_wifi: true,
        supports_fast_send: true,
        supports_aggregate: true,
        min_bar_bytes: 0x2000,
        station_on_24ghz: true,
    };
    /// Intel BE201 (FM radio, integrated CNVi): late_listener concurrent Wi-Fi, no fast-send/A-MPDU.
    pub const BE201: Self = Self {
        supports_concurrent_wifi: true,
        supports_fast_send: false,
        supports_aggregate: false,
        min_bar_bytes: 0x2000,
        station_on_24ghz: true,
    };
    /// Intel BE211 (Sc/WH radio, 8086:E440): the WH image needs the listener after
    /// association (late_listener, like BE200/BE201, which also gives it the
    /// buffered macro-TDMA yield), and the card takes the same fast-send window.
    /// It also takes `--aggregate`: chained MPDUs are what lift the AirDrop send
    /// from 3.0-3.9 MB/s to 18 MB/s sustained / 24.6 MB/s peak (measured against
    /// an iPhone 16 Pro, 2026-12-13).
    pub const BE211: Self = Self {
        supports_concurrent_wifi: true,
        supports_fast_send: true,
        supports_aggregate: true,
        min_bar_bytes: 0x2000,
        station_on_24ghz: true,
    };
    pub const RTL8852: Self = Self {
        supports_concurrent_wifi: false,
        supports_fast_send: false,
        supports_aggregate: false,
        min_bar_bytes: 0x10000,
        station_on_24ghz: true,
    };
    /// RTL8821CE (PCIe, Jaguar2 C8821C): 64 KiB BAR2, on demand only, no HE80 and 1T1R.
    pub const RTL8821: Self = Self {
        supports_concurrent_wifi: false,
        supports_fast_send: false,
        supports_aggregate: false,
        min_bar_bytes: 0x10000,
        station_on_24ghz: true,
    };
    /// RTL8832CU (USB): monitor and inject only, and WinUSB maps no register BAR.
    pub const RTL8852_USB: Self = Self {
        supports_concurrent_wifi: false,
        supports_fast_send: false,
        supports_aggregate: false,
        min_bar_bytes: 0,
        station_on_24ghz: true,
    };
    /// RTL8821CU (USB, Jaguar2 C8821C): the same devourer radio over WinUSB, monitor/inject only,
    /// 1T1R, no HE80, and WinUSB maps no register BAR.
    pub const RTL8821_USB: Self = Self {
        supports_concurrent_wifi: false,
        supports_fast_send: false,
        supports_aggregate: false,
        min_bar_bytes: 0,
        station_on_24ghz: true,
    };
    pub const RTW89: Self = Self {
        supports_concurrent_wifi: false,
        supports_fast_send: false,
        supports_aggregate: false,
        min_bar_bytes: 0x100000,
        station_on_24ghz: true,
    };
    pub const MT7902: Self = Self {
        supports_concurrent_wifi: true,
        supports_fast_send: false,
        supports_aggregate: false,
        min_bar_bytes: 0x10000,
        station_on_24ghz: false,
    };
    pub const MT7925: Self = Self {
        supports_concurrent_wifi: true,
        supports_fast_send: false,
        supports_aggregate: false,
        min_bar_bytes: 0x200000,
        station_on_24ghz: false,
    };
    pub const MT7927: Self = Self {
        supports_concurrent_wifi: false,
        supports_fast_send: false,
        supports_aggregate: false,
        min_bar_bytes: 0x200000,
        station_on_24ghz: false,
    };
    pub const MTK_CONCURRENT: Self = Self {
        supports_concurrent_wifi: true,
        supports_fast_send: false,
        supports_aggregate: false,
        min_bar_bytes: 0x100000,
        station_on_24ghz: false,
    };
    pub const MTK_ONDEMAND: Self = Self {
        supports_concurrent_wifi: false,
        supports_fast_send: false,
        supports_aggregate: false,
        min_bar_bytes: 0x100000,
        station_on_24ghz: false,
    };
}

/// Optional launch metadata carried by profiles loaded from external `NPP-Radio v1` plugins.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PluginLaunchMeta {
    pub exe: String,
    pub exe_path: Option<String>,
    pub args: Vec<String>,
    pub structured_events: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdapterProfile {
    pub vendor_id: String,
    pub device_id: String,
    pub vendor_name: String,
    pub family_name: String,
    pub chip: ChipKind,
    pub capabilities: AdapterCapabilities,
    pub bus: RadioBus,
    pub active: bool,
    pub radio_family: Option<String>,
    pub proxy_inf_name: String,
    pub proxy_service: String,
    pub proxy_provider: String,
    pub vendor_provider_patterns: Vec<String>,
    pub plugin_id: Option<String>,
    pub plugin_launch: Option<PluginLaunchMeta>,
}

impl AdapterProfile {
    /// The hardware ID Windows binds a driver to: `PCI\VEN_xxxx&DEV_yyyy` or `USB\VID_xxxx&PID_yyyy`.
    pub fn hardware_id(&self) -> String {
        hardware_id_of(self.bus, &self.vendor_id, &self.device_id)
    }

    /// The proxy INF's name without extension, as found inside a renamed `oemNN.inf`.
    pub fn proxy_inf_stem(&self) -> &str {
        Path::new(&self.proxy_inf_name)
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or(&self.proxy_inf_name)
    }
}

/// One model the user can pick when a card is not recognized by its ID.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManualModel {
    pub key: &'static str,
    pub name: &'static str,
    pub vendor_id: &'static str,
    pub chip: ChipKind,
    pub capabilities: AdapterCapabilities,
    pub vendor_provider_patterns: &'static [&'static str],
    pub bus: RadioBus,
    /// The maker's name for logs when it differs from the chip vendor ("TP-Link"); empty derives from VID.
    pub vendor_name: &'static str,
}

/// Formats `PCI\VEN_xxxx&DEV_yyyy` or `USB\VID_xxxx&PID_yyyy`.
pub fn hardware_id_of(bus: RadioBus, vendor_id: &str, device_id: &str) -> String {
    match bus {
        RadioBus::Usb => format!("USB\\VID_{vendor_id}&PID_{device_id}"),
        RadioBus::Pci => format!("PCI\\VEN_{vendor_id}&DEV_{device_id}"),
    }
}

/// Returns `true` if `s` is exactly four ASCII hex digits.
pub fn is_hex4(s: &str) -> bool {
    s.len() == 4 && s.bytes().all(|b| b.is_ascii_hexdigit())
}

fn try_parse_id(
    instance_id: &str,
    vendor_prefix: &str,
    device_prefix: &str,
) -> Option<(String, String)> {
    let bytes = instance_id.as_bytes();
    let vp = vendor_prefix.as_bytes();
    let dp = device_prefix.as_bytes();
    let min_len = vp.len() + 4 + dp.len() + 4;
    if bytes.len() < min_len || !bytes[..vp.len()].eq_ignore_ascii_case(vp) {
        return None;
    }
    let v_bytes = &bytes[vp.len()..vp.len() + 4];
    if !v_bytes.iter().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let dp_start = vp.len() + 4;
    let d_start = dp_start + dp.len();
    if !bytes[dp_start..d_start].eq_ignore_ascii_case(dp) {
        return None;
    }
    let d_bytes = &bytes[d_start..d_start + 4];
    if !d_bytes.iter().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    if let Some(&next) = bytes.get(d_start + 4) {
        if next != b'&' && next != b'\\' {
            return None;
        }
    }
    let v_slice = std::str::from_utf8(v_bytes).ok()?;
    let d_slice = std::str::from_utf8(d_bytes).ok()?;
    Some((
        v_slice.to_ascii_uppercase(),
        d_slice.to_ascii_uppercase(),
    ))
}

/// Parses a PCI PnP instance or hardware ID (`PCI\VEN_xxxx&DEV_yyyy...`), strictly requiring 4-hex boundaries.
pub fn try_parse_pci_id(instance_id: &str) -> Option<(String, String)> {
    try_parse_id(instance_id, r"PCI\VEN_", "&DEV_")
}

/// Parses a USB PnP instance or hardware ID (`USB\VID_xxxx&PID_yyyy...`), strictly requiring 4-hex boundaries.
pub fn try_parse_usb_id(instance_id: &str) -> Option<(String, String)> {
    try_parse_id(instance_id, r"USB\VID_", "&PID_")
}

/// Parses a Windows PnP PCI or USB instance/hardware ID into `(bus, vid, pid)` (uppercase 4-hex).
pub fn parse_pnp_id(instance_id: &str) -> Option<(RadioBus, String, String)> {
    if let Some((v, d)) = try_parse_pci_id(instance_id) {
        return Some((RadioBus::Pci, v, d));
    }
    if let Some((v, d)) = try_parse_usb_id(instance_id) {
        return Some((RadioBus::Usb, v, d));
    }
    None
}

/// 0BDA:C820 is composite: &MI_02 is its WLAN function; MI_00 is Bluetooth
/// and any other interface must not be classified as the Wi-Fi card.
fn is_rtl8821_non_wlan_function(instance_id: &str) -> bool {
    const PREFIX: &str = "USB\\VID_0BDA&PID_C820&MI_";
    let upper = instance_id.to_ascii_uppercase();
    let Some(rest) = upper.strip_prefix(PREFIX) else {
        return false;
    };
    let function_id = rest.split(|c| c == '&' || c == '\\').next().unwrap_or("");
    function_id.len() == 2 && function_id != "02"
}

fn matches_prefix_id(instance_id: &str, prefix: &str) -> bool {
    let bytes = instance_id.as_bytes();
    let pbytes = prefix.as_bytes();
    if bytes.len() < pbytes.len() || !bytes[..pbytes.len()].eq_ignore_ascii_case(pbytes) {
        return false;
    }
    bytes.len() == pbytes.len() || matches!(bytes[pbytes.len()], b'&' | b'\\')
}

fn to_string_vec(patterns: &[&str]) -> Vec<String> {
    patterns.iter().map(|s| (*s).to_string()).collect()
}

#[allow(clippy::too_many_arguments)]
fn pcie(
    vid: &str,
    did: &str,
    vendor: &str,
    family: &str,
    chip: ChipKind,
    caps: AdapterCapabilities,
    providers: &[&str],
    radio_family: Option<&str>,
) -> AdapterProfile {
    AdapterProfile {
        vendor_id: vid.to_string(),
        device_id: did.to_string(),
        vendor_name: vendor.to_string(),
        family_name: family.to_string(),
        chip,
        capabilities: caps,
        bus: RadioBus::Pci,
        active: true,
        radio_family: radio_family.map(str::to_string),
        proxy_inf_name: PROXY_INF.to_string(),
        proxy_service: PROXY_SERVICE.to_string(),
        proxy_provider: PROXY_PROVIDER.to_string(),
        vendor_provider_patterns: to_string_vec(providers),
        plugin_id: None,
        plugin_launch: None,
    }
}

fn intel(did: &str, family: &str) -> AdapterProfile {
    pcie(
        "8086",
        did,
        "Intel",
        family,
        ChipKind::Iwx,
        AdapterCapabilities::INTEL_DEFAULT,
        INTEL_PROVIDERS,
        None,
    )
}

/// AX201 SoF/HR2 subsystem variant on `8086:7AF0&SUBSYS_00748086`.
pub fn ax201_sof_hr_profile() -> AdapterProfile {
    intel("7AF0", "AX201 (SoF/HR2)")
}

/// AX201 SoF/HR2 subsystem variant on `8086:7A70&SUBSYS_00748086`.
pub fn ax201_sof_hr_7a70_profile() -> AdapterProfile {
    intel("7A70", "AX201 (SoF/HR2)")
}

/// AX211 (GF radio) sharing `8086:A840` with BE201 on subsystems `009[048C]8086` (#383).
pub fn ax211_bz_profile() -> AdapterProfile {
    intel("A840", "AX211 (Bz, experimental)")
}

/// BE201 (FM radio) on Arrow Lake-H CNVi `8086:7740`, subsystems `00E[048C]8086` (#347):
/// the same firmware, capabilities and launch as the `8086:A840` BE201, by PCI ID.
pub fn be201_arl_profile() -> AdapterProfile {
    pcie(
        "8086",
        "7740",
        "Intel",
        "BE201 (experimental)",
        ChipKind::Iwx,
        AdapterCapabilities::BE201,
        INTEL_PROVIDERS,
        None,
    )
}

/// AX211 (GF radio) on `8086:E440&SUBSYS_00948086`: the other radio of the Panther
/// Lake card, whose usual carrier is the BE211 (WH) in `builtin_profiles()`.
pub fn ax211_sc_profile() -> AdapterProfile {
    pcie(
        "8086",
        "E440",
        "Intel",
        "AX211 (Panther Lake GF, experimental)",
        ChipKind::Iwx,
        AdapterCapabilities::INTEL_DEFAULT,
        INTEL_PROVIDERS,
        None,
    )
}

/// Whether `profile` is the BE211 (WH radio), not the AX211 that shares `8086:E440`.
pub fn is_be211(profile: &AdapterProfile) -> bool {
    profile.vendor_id == "8086" && profile.device_id == "E440" && *profile != ax211_sc_profile()
}

/// Whether `profile` is the BE200: the discrete `8086:272B`, or the BE200 model
/// chosen by hand in settings for another Intel device ID.
pub fn is_be200(profile: &AdapterProfile) -> bool {
    profile.vendor_id == "8086"
        && (profile.device_id.eq_ignore_ascii_case("272B")
            || profile.radio_family.as_deref() == Some("be200"))
}

/// Whether `profile` is one of the AX201 SoF/HR2 variants (`7AF0` or `7A70` `SUBSYS_00748086`).
pub fn is_ax201_sof_hr(profile: &AdapterProfile) -> bool {
    *profile == ax201_sof_hr_profile() || *profile == ax201_sof_hr_7a70_profile()
}

/// Whether `profile` is specifically the `8086:7A70&SUBSYS_00748086` SoF/HR2 variant.
pub fn is_ax201_sof_hr_7a70(profile: &AdapterProfile) -> bool {
    *profile == ax201_sof_hr_7a70_profile()
}

/// All 40 built-in active hardware profiles matching `CardCatalog.AllProfiles` in C# (v2.9.8).
pub fn builtin_profiles() -> Vec<AdapterProfile> {
    vec![
        // Intel Qu/QuZ CNVi: AX201, 9560 class (7)
        intel("43F0", "AX201 / 9560 (Qu/QuZ)"),
        intel("A0F0", "AX201 / 9560 (Qu/QuZ)"),
        intel("02F0", "AX201 / 9560 (Qu/QuZ)"),
        intel("06F0", "AX201 / 9560 (Qu/QuZ)"),
        intel("34F0", "AX201 / 9560 (Qu/QuZ)"),
        intel("3DF0", "AX201 / 9560 (Qu/QuZ)"),
        intel("4DF0", "AX201 / 9560 (Qu/QuZ)"),
        // Intel AX200 (1)
        intel("2723", "AX200"),
        // Intel AX210/AX211/AX411 (7)
        intel("2725", "AX210 / AX211 / AX411"),
        intel("7A70", "AX210 / AX211 / AX411"),
        intel("7AF0", "AX210 / AX211 / AX411"),
        intel("51F0", "AX210 / AX211 / AX411"),
        intel("51F1", "AX210 / AX211 / AX411"),
        intel("54F0", "AX210 / AX211 / AX411"),
        intel("7F70", "AX210 / AX211 / AX411"),
        // Intel AX203 (Bz) / BE211 Panther Lake WH / BE201 / AX211 Ma / BE200 (5)
        intel("7740", "AX203 (Bz)"),
        pcie(
            "8086",
            "E440",
            "Intel",
            "BE211 (Panther Lake WH, experimental)",
            ChipKind::Iwx,
            AdapterCapabilities::BE211,
            INTEL_PROVIDERS,
            None,
        ),
        pcie(
            "8086",
            "A840",
            "Intel",
            "BE201 (experimental)",
            ChipKind::Iwx,
            AdapterCapabilities::BE201,
            INTEL_PROVIDERS,
            None,
        ),
        intel("7E40", "AX211 (Ma, experimental)"),
        pcie(
            "8086",
            "272B",
            "Intel",
            "BE200 (experimental)",
            ChipKind::Iwx,
            AdapterCapabilities::BE200,
            INTEL_PROVIDERS,
            Some("be200"),
        ),
        // Realtek RTL8852CE / RTL8822CE / RTL8821CE / RTL8852BE (5)
        pcie(
            "10EC",
            "C852",
            "Realtek",
            "RTL8852CE",
            ChipKind::Rtl8852,
            AdapterCapabilities::RTL8852,
            REALTEK_PROVIDERS,
            None,
        ),
        // RTL8822CE (#437): same backend as the 8852, on demand only. It ships on
        // the in-box Microsoft driver as well as Realtek's own.
        pcie(
            "10EC",
            "C822",
            "Realtek",
            "RTL8822CE (experimental)",
            ChipKind::Rtl8852,
            AdapterCapabilities::RTL8852,
            &["Realtek", "Microsoft"],
            None,
        ),
        // RTL8821CE (10EC:C821): Jaguar2/8821C 1T1R on the same 88xx Windows ring
        // plane; the in-box Microsoft driver ships this card too, so accept both.
        pcie(
            "10EC",
            "C821",
            "Realtek",
            "RTL8821CE (experimental)",
            ChipKind::Rtl8821,
            AdapterCapabilities::RTL8821,
            &["Realtek", "Microsoft"],
            None,
        ),
        pcie(
            "10EC",
            "B852",
            "Realtek",
            "RTL8852BE",
            ChipKind::Rtl8852,
            AdapterCapabilities::RTL8852,
            REALTEK_PROVIDERS,
            None,
        ),
        pcie(
            "10EC",
            "B85B",
            "Realtek",
            "RTL8852BE",
            ChipKind::Rtl8852,
            AdapterCapabilities::RTL8852,
            REALTEK_PROVIDERS,
            None,
        ),
        // Realtek RTL8922AE / RTL8922AE-VS (2)
        pcie(
            "10EC",
            "8922",
            "Realtek",
            "RTL8922AE",
            ChipKind::Rtw89,
            AdapterCapabilities::RTW89,
            REALTEK_PROVIDERS,
            None,
        ),
        pcie(
            "10EC",
            "892B",
            "Realtek",
            "RTL8922AE-VS",
            ChipKind::Rtw89,
            AdapterCapabilities::RTW89,
            REALTEK_PROVIDERS,
            None,
        ),
        // MediaTek MT7902 / MT7925 / MT7927 (6)
        pcie(
            "14C3",
            "7902",
            "MediaTek",
            "MT7902",
            ChipKind::Mt7902,
            AdapterCapabilities::MT7902,
            MEDIATEK_PROVIDERS,
            None,
        ),
        pcie(
            "14C3",
            "7925",
            "MediaTek",
            "MT7925",
            ChipKind::Mt7925,
            AdapterCapabilities::MT7925,
            MEDIATEK_PROVIDERS,
            None,
        ),
        pcie(
            "14C3",
            "0717",
            "MediaTek",
            "MT7925 (RZ717)",
            ChipKind::Mt7925,
            AdapterCapabilities::MT7925,
            MTK_RADIO_PROVIDERS,
            None,
        ),
        pcie(
            "14C3",
            "7927",
            "MediaTek",
            "MT7927 (experimental)",
            ChipKind::Mt7927,
            AdapterCapabilities::MT7927,
            MEDIATEK_PROVIDERS,
            None,
        ),
        pcie(
            "14C3",
            "6639",
            "MediaTek",
            "MT7927 (experimental)",
            ChipKind::Mt7927,
            AdapterCapabilities::MT7927,
            MEDIATEK_PROVIDERS,
            None,
        ),
        pcie(
            "14C3",
            "0738",
            "MediaTek",
            "MT7927 (RZ738, experimental)",
            ChipKind::Mt7927,
            AdapterCapabilities::MT7927,
            MTK_RADIO_PROVIDERS,
            None,
        ),
        // MediaTek MT7922 / MT7921 / MT7920 (5)
        pcie(
            "14C3",
            "0616",
            "MediaTek",
            "MT7922 (RZ616)",
            ChipKind::Mt792x,
            AdapterCapabilities::MTK_CONCURRENT,
            MTK_RADIO_PROVIDERS,
            None,
        ),
        pcie(
            "14C3",
            "7922",
            "MediaTek",
            "MT7922",
            ChipKind::Mt792x,
            AdapterCapabilities::MTK_CONCURRENT,
            MTK_RADIO_PROVIDERS,
            None,
        ),
        pcie(
            "0B48",
            "7922",
            "MediaTek",
            "MT7922",
            ChipKind::Mt792x,
            AdapterCapabilities::MTK_CONCURRENT,
            MTK_RADIO_PROVIDERS,
            None,
        ),
        pcie(
            "14C3",
            "7920",
            "MediaTek",
            "MT7920",
            ChipKind::Mt792x,
            AdapterCapabilities::MTK_CONCURRENT,
            MTK_RADIO_PROVIDERS,
            None,
        ),
        pcie(
            "14C3",
            "7961",
            "MediaTek",
            "MT7921",
            ChipKind::Mt792x,
            AdapterCapabilities::MTK_ONDEMAND,
            MTK_RADIO_PROVIDERS,
            None,
        ),
        pcie(
            "14C3",
            "0608",
            "MediaTek",
            "MT7921 (RZ608)",
            ChipKind::Mt792x,
            AdapterCapabilities::MTK_ONDEMAND,
            MTK_RADIO_PROVIDERS,
            None,
        ),
        // TP-Link RTL8832CU (USB, C8852C die): WinUSB, on-demand only, no register BAR (1)
        AdapterProfile {
            vendor_id: "2357".to_string(),
            device_id: "0150".to_string(),
            vendor_name: "TP-Link".to_string(),
            family_name: "RTL8832CU (USB)".to_string(),
            chip: ChipKind::Rtl8852Usb,
            capabilities: AdapterCapabilities::RTL8852_USB,
            bus: RadioBus::Usb,
            active: true,
            radio_family: None,
            proxy_inf_name: USB_PROXY_INF.to_string(),
            proxy_service: USB_PROXY_SERVICE.to_string(),
            proxy_provider: PROXY_PROVIDER.to_string(),
            vendor_provider_patterns: to_string_vec(TPLINK_USB_PROVIDERS),
            plugin_id: None,
            plugin_launch: None,
        },
        // Realtek RTL8821CU (USB 0BDA:C820, MI_02 WLAN function): Jaguar2 C8821C, 1T1R 11ac,
        // WinUSB, on-demand only, 40 MHz on 5 GHz (HT MCS7/40) / 20 MHz on 2.4 GHz, no register BAR (1)
        AdapterProfile {
            vendor_id: "0BDA".to_string(),
            device_id: "C820".to_string(),
            vendor_name: "Realtek".to_string(),
            family_name: "RTL8821CU (USB, experimental)".to_string(),
            chip: ChipKind::Rtl8821Usb,
            capabilities: AdapterCapabilities::RTL8821_USB,
            bus: RadioBus::Usb,
            active: true,
            radio_family: None,
            proxy_inf_name: USB_PROXY_INF.to_string(),
            proxy_service: USB_PROXY_SERVICE.to_string(),
            proxy_provider: PROXY_PROVIDER.to_string(),
            vendor_provider_patterns: to_string_vec(REALTEK_PROVIDERS),
            plugin_id: None,
            plugin_launch: None,
        },
    ]
}

/// Converts a verified external `RadioPluginManifest` into dynamic `AdapterProfile` entries.
pub fn profiles_from_radio_plugin(manifest: &RadioPluginManifest) -> Vec<AdapterProfile> {
    let vendor_name = manifest
        .publisher
        .as_deref()
        .filter(|s| !s.is_empty())
        .unwrap_or(&manifest.name)
        .to_string();
    let structured_events = manifest.capabilities.protocol == RadioProtocolKind::NppRadioV1;

    manifest
        .hardware
        .iter()
        .map(|hw| {
            let (proxy_inf_name, proxy_service, min_bar_bytes) = match hw.driver {
                RadioDriverKind::WinUsb => (USB_PROXY_INF, USB_PROXY_SERVICE, 0),
                RadioDriverKind::None => ("", "", 0),
                RadioDriverKind::RegProxy => {
                    if hw.bus == RadioBus::Usb {
                        (USB_PROXY_INF, USB_PROXY_SERVICE, 0)
                    } else {
                        (PROXY_INF, PROXY_SERVICE, 0x2000)
                    }
                }
            };
            AdapterProfile {
                vendor_id: hw.vid.to_ascii_uppercase(),
                device_id: hw.pid.to_ascii_uppercase(),
                vendor_name: vendor_name.clone(),
                family_name: if hw.chip_name.is_empty() {
                    manifest.name.clone()
                } else {
                    hw.chip_name.clone()
                },
                chip: ChipKind::Plugin,
                capabilities: AdapterCapabilities {
                    supports_concurrent_wifi: hw.concurrent || manifest.capabilities.concurrent,
                    supports_fast_send: false,
                    supports_aggregate: false,
                    min_bar_bytes,
                    station_on_24ghz: manifest.capabilities.band_24ghz,
                },
                bus: hw.bus,
                active: true,
                radio_family: None,
                proxy_inf_name: proxy_inf_name.to_string(),
                proxy_service: proxy_service.to_string(),
                proxy_provider: PROXY_PROVIDER.to_string(),
                vendor_provider_patterns: vec![vendor_name.clone()],
                plugin_id: Some(manifest.id.clone()),
                plugin_launch: Some(PluginLaunchMeta {
                    exe: manifest.entry.exe.clone(),
                    exe_path: None,
                    args: manifest.entry.args.clone(),
                    structured_events,
                }),
            }
        })
        .collect()
}

/// Classifies a PnP instance/hardware ID against built-in rules and subsystem gates.
pub fn classify_instance_id(instance_id: &str) -> Option<AdapterProfile> {
    classify_instance_id_with_plugins(instance_id, &[])
}

/// Classifies a PnP instance/hardware ID against built-in rules first, then external plugin profiles.
pub fn classify_instance_id_with_plugins(
    instance_id: &str,
    plugin_profiles: &[AdapterProfile],
) -> Option<AdapterProfile> {
    if let Some((bus, vendor, device)) = parse_pnp_id(instance_id) {
        if is_rtl8821_non_wlan_function(instance_id) {
            return None;
        }
        if matches_prefix_id(instance_id, AX201_SOF_HR_ID) {
            return Some(ax201_sof_hr_profile());
        }
        if matches_prefix_id(instance_id, AX201_SOF_HR_7A70_ID) {
            return Some(ax201_sof_hr_7a70_profile());
        }
        if AX211_BZ_SUBSYS_IDS
            .iter()
            .any(|prefix| matches_prefix_id(instance_id, prefix))
        {
            return Some(ax211_bz_profile());
        }
        if bus == RadioBus::Pci && vendor == "8086" && device == "7740"
            && BE201_ARL_SUBSYS_IDS
                .iter()
                .any(|prefix| matches_prefix_id(instance_id, prefix))
        {
            // Arrow Lake-H CNVi: the FM subsystem IDs are the Wi-Fi 7 BE201 (#347);
            // everything else on 7740 stays the built-in AX203 (HR).
            return Some(be201_arl_profile());
        }
        if bus == RadioBus::Pci && vendor == "8086" && device == "E440"
            && matches_prefix_id(instance_id, E440_GF_SUBSYS_ID)
        {
            // 8086:E440 carries the WH radio (BE211) on most Panther Lake boards
            // and the GF radio (AX211) on subsystem 0094 -- same split as
            // CardCatalog.Classify in C#. Both are taken now: the Sc/WH port is
            // in this build, so the card no longer has to be refused here.
            return Some(ax211_sc_profile());
        }
        if let Some(builtin) = builtin_profiles()
            .into_iter()
            .find(|p| p.bus == bus && p.vendor_id == vendor && p.device_id == device)
        {
            return Some(builtin);
        }
        if let Some(plugin) = plugin_profiles.iter().find(|p| {
            p.bus == bus
                && p.vendor_id.eq_ignore_ascii_case(&vendor)
                && p.device_id.eq_ignore_ascii_case(&device)
        }) {
            return Some(plugin.clone());
        }
    }
    None
}

/// Returns the active built-in profile for `instance_id`, or `None`.
pub fn match_active(instance_id: &str) -> Option<AdapterProfile> {
    classify_instance_id(instance_id).filter(|p| p.active)
}

/// Matches a slice of profiles by `(bus, vid, pid)`. Every `8086:E440` subsystem
/// takes its built-in BE211 profile: the WH radio is ported, and the 0094 boards
/// (AX211, GF radio) share the same transport.
pub fn match_profile<'a>(
    profiles: &'a [AdapterProfile],
    instance_id: &str,
) -> Option<&'a AdapterProfile> {
    let (bus, vid, pid) = parse_pnp_id(instance_id)?;
    profiles.iter().find(|p| {
        p.active
            && p.bus == bus
            && p.vendor_id.eq_ignore_ascii_case(&vid)
            && p.device_id.eq_ignore_ascii_case(&pid)
    })
}

/// The mode the card can run: cards without a Wi-Fi station downgrade Concurrent to OnDemand.
pub fn effective_mode(requested: NetMode, caps: &AdapterCapabilities) -> NetMode {
    if requested == NetMode::Concurrent && !caps.supports_concurrent_wifi {
        NetMode::OnDemand
    } else {
        requested
    }
}

/// All 13 models selectable by hand in Settings ("Wi-Fi card").
pub fn manual_models() -> Vec<ManualModel> {
    vec![
        ManualModel {
            key: "qu",
            name: "Intel AX201 / 9560 (Qu, CNVi)",
            vendor_id: "8086",
            chip: ChipKind::Iwx,
            capabilities: AdapterCapabilities::INTEL_DEFAULT,
            vendor_provider_patterns: INTEL_PROVIDERS,
            bus: RadioBus::Pci,
            vendor_name: "",
        },
        ManualModel {
            key: "ax200",
            name: "Intel AX200",
            vendor_id: "8086",
            chip: ChipKind::Iwx,
            capabilities: AdapterCapabilities::INTEL_DEFAULT,
            vendor_provider_patterns: INTEL_PROVIDERS,
            bus: RadioBus::Pci,
            vendor_name: "",
        },
        ManualModel {
            key: "ax210",
            name: "Intel AX210 (discrete)",
            vendor_id: "8086",
            chip: ChipKind::Iwx,
            capabilities: AdapterCapabilities::INTEL_DEFAULT,
            vendor_provider_patterns: INTEL_PROVIDERS,
            bus: RadioBus::Pci,
            vendor_name: "",
        },
        ManualModel {
            key: "so",
            name: "Intel AX211 / AX411 (So, CNVi)",
            vendor_id: "8086",
            chip: ChipKind::Iwx,
            capabilities: AdapterCapabilities::INTEL_DEFAULT,
            vendor_provider_patterns: INTEL_PROVIDERS,
            bus: RadioBus::Pci,
            vendor_name: "",
        },
        ManualModel {
            key: "be200",
            name: "Intel BE200 (experimental)",
            vendor_id: "8086",
            chip: ChipKind::Iwx,
            capabilities: AdapterCapabilities::BE200,
            vendor_provider_patterns: INTEL_PROVIDERS,
            bus: RadioBus::Pci,
            vendor_name: "",
        },
        ManualModel {
            key: "rtl8852ce",
            name: "Realtek RTL8852CE",
            vendor_id: "10EC",
            chip: ChipKind::Rtl8852,
            capabilities: AdapterCapabilities::RTL8852,
            vendor_provider_patterns: REALTEK_PROVIDERS,
            bus: RadioBus::Pci,
            vendor_name: "",
        },
        ManualModel {
            key: "rtl8852be",
            name: "Realtek RTL8852BE",
            vendor_id: "10EC",
            chip: ChipKind::Rtl8852,
            capabilities: AdapterCapabilities::RTL8852,
            vendor_provider_patterns: REALTEK_PROVIDERS,
            bus: RadioBus::Pci,
            vendor_name: "",
        },
        ManualModel {
            key: "rtl8922ae",
            name: "Realtek RTL8922AE",
            vendor_id: "10EC",
            chip: ChipKind::Rtw89,
            capabilities: AdapterCapabilities::RTW89,
            vendor_provider_patterns: REALTEK_PROVIDERS,
            bus: RadioBus::Pci,
            vendor_name: "",
        },
        ManualModel {
            key: "mt7902",
            name: "MediaTek MT7902",
            vendor_id: "14C3",
            chip: ChipKind::Mt7902,
            capabilities: AdapterCapabilities::MT7902,
            vendor_provider_patterns: MEDIATEK_PROVIDERS,
            bus: RadioBus::Pci,
            vendor_name: "",
        },
        ManualModel {
            key: "mt7925",
            name: "MediaTek MT7925",
            vendor_id: "14C3",
            chip: ChipKind::Mt7925,
            capabilities: AdapterCapabilities::MT7925,
            vendor_provider_patterns: MEDIATEK_PROVIDERS,
            bus: RadioBus::Pci,
            vendor_name: "",
        },
        ManualModel {
            key: "mt7927",
            name: "MediaTek MT7927 (experimental)",
            vendor_id: "14C3",
            chip: ChipKind::Mt7927,
            capabilities: AdapterCapabilities::MT7927,
            vendor_provider_patterns: MTK_RADIO_PROVIDERS,
            bus: RadioBus::Pci,
            vendor_name: "",
        },
        ManualModel {
            key: "mt7922",
            name: "MediaTek MT7922 / MT7921 / MT7920 (RZ616 / RZ608)",
            vendor_id: "14C3",
            chip: ChipKind::Mt792x,
            capabilities: AdapterCapabilities::MTK_CONCURRENT,
            vendor_provider_patterns: MTK_RADIO_PROVIDERS,
            bus: RadioBus::Pci,
            vendor_name: "",
        },
        ManualModel {
            key: "rtl8832cu",
            name: "TP-Link RTL8832CU (USB)",
            vendor_id: "2357",
            chip: ChipKind::Rtl8852Usb,
            capabilities: AdapterCapabilities::RTL8852_USB,
            vendor_provider_patterns: TPLINK_USB_PROVIDERS,
            bus: RadioBus::Usb,
            vendor_name: "TP-Link",
        },
        ManualModel {
            key: "rtl8821cu",
            name: "Realtek RTL8821CU (USB, experimental)",
            vendor_id: "0BDA",
            chip: ChipKind::Rtl8821Usb,
            capabilities: AdapterCapabilities::RTL8821_USB,
            vendor_provider_patterns: REALTEK_PROVIDERS,
            bus: RadioBus::Usb,
            vendor_name: "Realtek",
        },
    ]
}

/// Builds a profile for a card matched to a model by hand, or `None` when the model is
/// unknown or the card's bus, vendor, or device ID is incompatible with the model.
pub fn manual_profile(instance_or_hw_id: &str, model_key: &str) -> Option<AdapterProfile> {
    let (bus, v, d) = parse_pnp_id(instance_or_hw_id)?;
    let m = manual_models().into_iter().find(|x| x.key == model_key)?;
    if m.bus != bus || m.vendor_id != v {
        return None;
    }
    if m.key == "mt7925" && !matches!(d.as_str(), "7925" | "0717") {
        return None;
    }
    if m.key == "mt7927" && !matches!(d.as_str(), "7927" | "6639" | "0738") {
        return None;
    }
    if m.chip == ChipKind::Rtw89 && !matches!(d.as_str(), "8922" | "892B") {
        return None;
    }
    // An MT7925 or MT7927 picked as its MT7902 sibling still runs its own path (--mt7925 / --mt7927).
    let chip = if m.chip == ChipKind::Mt7902 && matches!(d.as_str(), "7925" | "0717") {
        ChipKind::Mt7925
    } else if m.chip == ChipKind::Mt7902 && matches!(d.as_str(), "7927" | "6639" | "0738") {
        ChipKind::Mt7927
    } else {
        m.chip
    };
    let caps = if chip == ChipKind::Mt7927 {
        AdapterCapabilities::MT7927
    } else if chip == ChipKind::Mt792x && matches!(d.as_str(), "7961" | "0608") {
        AdapterCapabilities::MTK_ONDEMAND
    } else {
        m.capabilities
    };
    let vendor_name = if !m.vendor_name.is_empty() {
        m.vendor_name.to_string()
    } else {
        match v.as_str() {
            "8086" => "Intel".to_string(),
            "14C3" => "MediaTek".to_string(),
            _ => "Realtek".to_string(),
        }
    };
    let (inf, service) = if bus == RadioBus::Usb {
        (USB_PROXY_INF, USB_PROXY_SERVICE)
    } else {
        (PROXY_INF, PROXY_SERVICE)
    };
    Some(AdapterProfile {
        vendor_id: v,
        device_id: d,
        vendor_name,
        family_name: format!("{} (chosen in settings)", m.name),
        chip,
        capabilities: caps,
        bus,
        active: true,
        radio_family: (m.chip == ChipKind::Iwx).then(|| m.key.to_string()),
        proxy_inf_name: inf.to_string(),
        proxy_service: service.to_string(),
        proxy_provider: PROXY_PROVIDER.to_string(),
        vendor_provider_patterns: to_string_vec(m.vendor_provider_patterns),
        plugin_id: None,
        plugin_launch: None,
    })
}

/// Whether a bound driver's provider is the card vendor's own driver: never the proxy
/// provider, otherwise any of the profile's vendor provider patterns (case-insensitive).
pub fn is_vendor_provider_match(profile: &AdapterProfile, provider: &str) -> bool {
    let trimmed = provider.trim();
    if trimmed.is_empty() {
        return false;
    }
    if trimmed.eq_ignore_ascii_case(&profile.proxy_provider) {
        return false;
    }
    let lower = provider.to_ascii_lowercase();
    profile
        .vendor_provider_patterns
        .iter()
        .any(|p| !p.is_empty() && lower.contains(&p.to_ascii_lowercase()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn rtl8821ce_is_an_active_on_demand_profile() {
        let id = r"PCI\VEN_10EC&DEV_C821&SUBSYS_C02417AA&REV_00\00E04CFFFEC8210100";
        let p = match_active(id).expect("10EC:C821 must be active");
        assert_eq!(p.hardware_id(), "PCI\\VEN_10EC&DEV_C821");
        assert_eq!(p.vendor_name, "Realtek");
        assert_eq!(p.family_name, "RTL8821CE (experimental)");
        assert_eq!(p.bus, RadioBus::Pci);
        assert_eq!(p.chip, ChipKind::Rtl8821);
        assert_eq!(p.capabilities, AdapterCapabilities::RTL8821);
        assert!(!p.capabilities.supports_concurrent_wifi);
        assert_eq!(p.capabilities.min_bar_bytes, 0x10000);
        assert!(is_vendor_provider_match(&p, "Realtek Semiconductor Corp."));
        assert!(is_vendor_provider_match(&p, "Microsoft"));
        assert!(!is_vendor_provider_match(&p, "winairdrop project"));
        assert!(match_active(r"pci\ven_10ec&dev_c821").is_some());
        assert!(match_active(r"PCI\VEN_10EC&DEV_C8210").is_none());
    }

    #[test]
    fn catalog_has_41_active_unique_valid_profiles() {
        let profiles = builtin_profiles();
        assert_eq!(profiles.len(), 41);
        assert!(profiles.iter().all(|p| p.active));

        let mut seen = HashSet::new();
        for p in &profiles {
            let bus_tag = match p.bus {
                RadioBus::Pci => "PCI",
                RadioBus::Usb => "USB",
            };
            assert!(
                seen.insert((bus_tag, p.vendor_id.clone(), p.device_id.clone())),
                "duplicate profile {:?}:{}:{}",
                p.bus,
                p.vendor_id,
                p.device_id
            );
            assert!(is_hex4(&p.vendor_id) && p.vendor_id == p.vendor_id.to_ascii_uppercase());
            assert!(is_hex4(&p.device_id) && p.device_id == p.device_id.to_ascii_uppercase());
            assert!(!p.vendor_name.is_empty() && !p.family_name.is_empty());
            assert!(
                !p.proxy_inf_name.is_empty()
                    && !p.proxy_service.is_empty()
                    && !p.proxy_provider.is_empty()
            );
            assert!(
                !p.vendor_provider_patterns.is_empty()
                    && p.vendor_provider_patterns.iter().all(|s| !s.is_empty())
            );
            if p.bus == RadioBus::Usb {
                assert_eq!(p.capabilities.min_bar_bytes, 0);
            } else {
                assert!(p.capabilities.min_bar_bytes > 0);
            }
            let hw_id = p.hardware_id();
            assert_eq!(
                parse_pnp_id(&hw_id),
                Some((p.bus, p.vendor_id.clone(), p.device_id.clone())),
                "hardware ID {hw_id} failed round-trip"
            );
        }
    }

    #[test]
    fn parses_pcie_and_usb_ids_strictly() {
        assert_eq!(
            parse_pnp_id(r"pci\ven_8086&dev_43f0&subsys_00748086\3&1"),
            Some((RadioBus::Pci, "8086".into(), "43F0".into()))
        );
        assert_eq!(
            parse_pnp_id(r"PCI\VEN_8086&DEV_43F0"),
            Some((RadioBus::Pci, "8086".into(), "43F0".into()))
        );
        assert_eq!(
            parse_pnp_id(r"PCI\VEN_8086&DEV_43F0\3&1"),
            Some((RadioBus::Pci, "8086".into(), "43F0".into()))
        );
        assert_eq!(parse_pnp_id(r"PCI\VEN_8086&DEV_43F01&SUBSYS_0"), None);
        assert_eq!(parse_pnp_id(r"PCI\VEN_8086&DEV_43F"), None);
        assert_eq!(parse_pnp_id(r"PCI\VEN_80G6&DEV_43F0"), None);
        assert_eq!(parse_pnp_id(r"PCI\VEN_8086&SUBSYS_00748086"), None);
        assert_eq!(try_parse_pci_id(r"USB\VID_0BDA&PID_8812\1"), None);
        assert_eq!(parse_pnp_id(""), None);
        assert_eq!(parse_pnp_id(r"ACPI\PNP0A08\0"), None);

        assert_eq!(
            parse_pnp_id(r"usb\vid_2357&pid_0150\00e04c000001"),
            Some((RadioBus::Usb, "2357".into(), "0150".into()))
        );
        assert_eq!(
            parse_pnp_id(r"USB\VID_2357&PID_0150"),
            Some((RadioBus::Usb, "2357".into(), "0150".into()))
        );
        assert_eq!(
            parse_pnp_id(r"USB\VID_2357&PID_0150&MI_00"),
            Some((RadioBus::Usb, "2357".into(), "0150".into()))
        );
        assert_eq!(parse_pnp_id(r"USB\VID_2357&PID_01501"), None);
        assert_eq!(parse_pnp_id(r"USB\VID_2357&PID_015"), None);
        assert_eq!(parse_pnp_id(r"USB\VID_23G7&PID_0150"), None);
        assert_eq!(parse_pnp_id(r"USB\VID_2357&REV_0150"), None);
        assert_eq!(try_parse_usb_id(r"PCI\VEN_8086&DEV_43F0"), None);
    }

    #[test]
    fn takes_e440_on_both_radios() {
        // SUBSYS 0094 carries the GF radio (AX211).
        let gf = match_active(r"PCI\VEN_8086&DEV_E440&SUBSYS_00948086&REV_00\3&11583659&0&A3")
            .expect("8086:E440 SUBSYS_00948086 must match");
        assert_eq!(gf.family_name, "AX211 (Panther Lake GF, experimental)");
        assert_eq!(gf.chip, ChipKind::Iwx);
        assert_eq!(gf.capabilities, AdapterCapabilities::INTEL_DEFAULT);

        // Every other subsystem is the WH radio (BE211): late listener, so it keeps
        // Wi-Fi beside AirDrop, and A-MPDU sending on for the 24 MB/s AirDrop path.
        let wh = match_active(r"PCI\VEN_8086&DEV_E440&SUBSYS_41108086&REV_00\3&11583659&0&A3")
            .expect("the WH radio is ported, so 8086:E440 must match on any subsystem");
        assert_eq!(wh.family_name, "BE211 (Panther Lake WH, experimental)");
        assert_eq!(wh.capabilities, AdapterCapabilities::BE211);
        assert!(wh.capabilities.supports_concurrent_wifi);
        assert!(wh.capabilities.supports_fast_send);
        assert!(wh.capabilities.supports_aggregate);

        // A bare (no-subsystem) id is the WH side as well.
        assert_eq!(
            classify_instance_id(r"PCI\VEN_8086&DEV_E440").map(|p| p.family_name),
            Some("BE211 (Panther Lake WH, experimental)".to_string())
        );
        // A different device id (or a truncated one) is still not this card.
        assert!(classify_instance_id(r"PCI\VEN_8086&DEV_E44").is_none());

        let profiles = builtin_profiles();
        assert!(match_profile(&profiles, r"PCI\VEN_8086&DEV_E440&SUBSYS_01148086").is_some());
        assert!(match_profile(&profiles, r"PCI\VEN_8086&DEV_E440&SUBSYS_00948086").is_some());
    }

    #[test]
    fn identifies_ax201_sof_hr_7af0_and_7a70() {
        for (dev, expected) in [
            ("7AF0", ax201_sof_hr_profile()),
            ("7A70", ax201_sof_hr_7a70_profile()),
        ] {
            let base = format!(r"PCI\VEN_8086&DEV_{dev}&SUBSYS_00748086");
            let rev = match_active(&format!(r"{base}&REV_11\3&1")).unwrap();
            assert_eq!(rev, expected);
            assert!(is_ax201_sof_hr(&rev));
            assert_eq!(rev.device_id, dev);
            assert_eq!(rev.family_name, "AX201 (SoF/HR2)");
            assert_eq!(match_active(&base.to_ascii_lowercase()), Some(expected.clone()));
            assert_eq!(match_active(&format!(r"{base}\3&1")), Some(expected.clone()));

            for other in [
                format!(r"PCI\VEN_8086&DEV_{dev}"),
                format!(r"{base}0"),
                base.replace("00748086", "00908086"),
                base.replace("00748086", "00741028"),
                format!(r"PCI\VEN_8086&DEV_{dev}\SUBSYS_00748086"),
            ] {
                let matched = match_active(&other).unwrap();
                assert!(!is_ax201_sof_hr(&matched), "misclassified {other} as SoF/HR2");
                assert_eq!(matched.capabilities, AdapterCapabilities::INTEL_DEFAULT);
            }
        }
    }

    #[test]
    fn separates_a840_ax211_from_be201() {
        for sub in ["0090", "0094", "0098", "009C", "009c"] {
            let id = format!(r"PCI\VEN_8086&DEV_A840&SUBSYS_{sub}8086&REV_10\3&11583659&1&A3");
            let matched = match_active(&id).unwrap();
            assert_eq!(matched, ax211_bz_profile(), "8086:A840 subsys {sub} must be AX211");
            assert_eq!(matched.capabilities, AdapterCapabilities::INTEL_DEFAULT);
        }
        for sub in [
            "00E08086",
            "00E48086",
            "00E88086",
            "00EC8086",
            "00948087",
            "009480861",
        ] {
            let id = format!(r"PCI\VEN_8086&DEV_A840&SUBSYS_{sub}&REV_10\3&1");
            let matched = match_active(&id).unwrap();
            assert_eq!(matched.family_name, "BE201 (experimental)");
            assert_eq!(matched.capabilities, AdapterCapabilities::BE201);
        }
        let bare = match_active(r"PCI\VEN_8086&DEV_A840").unwrap();
        assert_eq!(bare.family_name, "BE201 (experimental)");
        assert_eq!(bare.capabilities, AdapterCapabilities::BE201);
    }

    #[test]
    fn separates_7740_be201_from_ax203_and_ax211() {
        for sub in ["00E0", "00E4", "00E8", "00EC", "00e4"] {
            let id = format!(r"PCI\VEN_8086&DEV_7740&SUBSYS_{sub}8086&REV_00\3&11583659&0&A3");
            let matched = match_active(&id).unwrap();
            assert_eq!(matched, be201_arl_profile(), "8086:7740 subsys {sub} must be BE201");
            assert_eq!(matched.family_name, "BE201 (experimental)");
            assert_eq!(matched.capabilities, AdapterCapabilities::BE201);
            assert_eq!(matched.device_id, "7740");
            assert!(matched.radio_family.is_none());
            assert_eq!(effective_mode(NetMode::Concurrent, &matched.capabilities), NetMode::Concurrent);
        }
        // Other 7740 modules (HR, GF, bare, another vendor's subsystem, 5-digit)
        // keep the built-in AX203 profile and its default capabilities.
        for id in [
            r"PCI\VEN_8086&DEV_7740&SUBSYS_00948086&REV_00\3&1",
            r"PCI\VEN_8086&DEV_7740&SUBSYS_00748086&REV_00\3&1",
            r"PCI\VEN_8086&DEV_7740",
            r"PCI\VEN_8086&DEV_7740&SUBSYS_00E48087",
            r"PCI\VEN_8086&DEV_77400&SUBSYS_00E48086",
        ] {
            match match_active(id) {
                Some(p) => {
                    assert_ne!(p, be201_arl_profile(), "{id} must not be BE201");
                    assert_eq!(p.capabilities, AdapterCapabilities::INTEL_DEFAULT, "{id}");
                }
                // 5-digit device IDs are not parsed at all.
                None => assert!(id.contains("DEV_77400"), "{id} must match"),
            }
        }
        let other = match_active(r"PCI\VEN_8086&DEV_7740&SUBSYS_01108086").unwrap();
        assert_ne!(other, be201_arl_profile());
        assert_eq!(other.capabilities, AdapterCapabilities::INTEL_DEFAULT);
    }

    #[test]
    fn be200_supports_concurrent_fast_send_and_aggregate() {
        let be = match_active(r"PCI\VEN_8086&DEV_272B&SUBSYS_00F48086&REV_1A\4&1").unwrap();
        assert_eq!(be.chip, ChipKind::Iwx);
        assert_eq!(be.radio_family.as_deref(), Some("be200"));
        assert!(is_be200(&be));
        assert!(be.capabilities.supports_concurrent_wifi);
        assert!(be.capabilities.supports_fast_send);
        assert!(be.capabilities.supports_aggregate);
        assert_eq!(be.capabilities.min_bar_bytes, 0x2000);
        assert!(be.capabilities.station_on_24ghz);
        assert_eq!(effective_mode(NetMode::Concurrent, &be.capabilities), NetMode::Concurrent);
    }

    #[test]
    fn rtl8832cu_usb_profile_and_bus_boundary() {
        let usb = match_active(r"USB\VID_2357&PID_0150\00e04c000001").unwrap();
        assert_eq!(usb.bus, RadioBus::Usb);
        assert_eq!(usb.hardware_id(), r"USB\VID_2357&PID_0150");
        assert_eq!(usb.vendor_name, "TP-Link");
        assert_eq!(usb.family_name, "RTL8832CU (USB)");
        assert_eq!(usb.chip, ChipKind::Rtl8852Usb);
        assert_eq!(usb.capabilities, AdapterCapabilities::RTL8852_USB);
        assert_eq!(usb.capabilities.min_bar_bytes, 0);
        assert_eq!(usb.proxy_inf_name, "nekodrop_winusb.inf");
        assert_eq!(usb.proxy_inf_stem(), "nekodrop_winusb");
        assert_eq!(usb.proxy_service, "WinUSB");
        assert_eq!(usb.proxy_provider, "winairdrop project");
        assert_eq!(effective_mode(NetMode::Concurrent, &usb.capabilities), NetMode::OnDemand);
        assert!(is_vendor_provider_match(&usb, "Realtek Semiconductor Corp."));
        assert!(is_vendor_provider_match(&usb, "TP-Link Technologies Co., Ltd."));
        assert!(!is_vendor_provider_match(&usb, "Intel"));
        assert!(!is_vendor_provider_match(&usb, "winairdrop project"));

        // Bus boundary checks
        assert!(match_active(r"PCI\VEN_2357&DEV_0150").is_none());
        assert!(match_active(r"USB\VID_10EC&PID_C852").is_none());
    }

    #[test]
    fn rtl8821cu_usb_profile_and_bus_boundary() {
        let id = r"USB\VID_0BDA&PID_C820&MI_02\7&1D92DF5B&0&0002";
        let usb = match_active(id).unwrap();
        // The composite device ID (no MI_##) matches the same profile.
        assert!(match_active(r"USB\VID_0BDA&PID_C820\123456").as_ref().map(|p| p.device_id.as_str()) == Some("C820"));
        assert!(match_active(r"USB\VID_0BDA&PID_C820&MI_00\7&1D92DF5B&0&0001").is_none());
        assert!(classify_instance_id(r"USB\VID_0BDA&PID_C820&MI_00").is_none());
        assert_eq!(usb.bus, RadioBus::Usb);
        assert_eq!(usb.hardware_id(), r"USB\VID_0BDA&PID_C820");
        assert_eq!(usb.vendor_name, "Realtek");
        assert_eq!(usb.family_name, "RTL8821CU (USB, experimental)");
        assert_eq!(usb.chip, ChipKind::Rtl8821Usb);
        assert_eq!(usb.capabilities, AdapterCapabilities::RTL8821_USB);
        assert_eq!(usb.capabilities.min_bar_bytes, 0);
        assert_eq!(usb.proxy_inf_name, "nekodrop_winusb.inf");
        assert_eq!(usb.proxy_service, "WinUSB");
        assert_eq!(usb.proxy_provider, "winairdrop project");
        assert_eq!(effective_mode(NetMode::Concurrent, &usb.capabilities), NetMode::OnDemand);
        assert!(is_vendor_provider_match(&usb, "Realtek Semiconductor Corp."));
        assert!(!is_vendor_provider_match(&usb, "winairdrop project"));
        assert!(match_active(r"PCI\VEN_0BDA&DEV_C820").is_none());
        assert!(match_active(r"USB\VID_0BDA&PID_C821").is_none());
    }

    #[test]
    fn manual_models_and_rules_match_csharp() {
        let models = manual_models();
        assert_eq!(models.len(), 14);
        let keys: HashSet<_> = models.iter().map(|m| m.key).collect();
        assert_eq!(keys.len(), models.len(), "duplicate manual model keys");

        let mq = manual_profile(r"PCI\VEN_8086&DEV_9999&SUBSYS_00748086\3&1", "qu").unwrap();
        assert_eq!(mq.hardware_id(), r"PCI\VEN_8086&DEV_9999");
        assert_eq!(mq.chip, ChipKind::Iwx);
        assert_eq!(mq.radio_family.as_deref(), Some("qu"));

        // MT7925/MT7927 sibling promotion when chosen as mt7902
        for id in [r"PCI\VEN_14C3&DEV_7925", r"PCI\VEN_14C3&DEV_0717"] {
            assert_eq!(manual_profile(id, "mt7902").unwrap().chip, ChipKind::Mt7925);
            assert_eq!(manual_profile(id, "mt7925").unwrap().chip, ChipKind::Mt7925);
        }
        assert!(manual_profile(r"PCI\VEN_14C3&DEV_7902", "mt7925").is_none());
        assert_eq!(
            manual_profile(r"PCI\VEN_14C3&DEV_9999", "mt7902").unwrap().chip,
            ChipKind::Mt7902
        );

        for dev in ["7927", "6639", "0738"] {
            let id = format!(r"PCI\VEN_14C3&DEV_{dev}");
            assert_eq!(manual_profile(&id, "mt7927").unwrap().chip, ChipKind::Mt7927);
            let sib = manual_profile(&id, "mt7902").unwrap();
            assert_eq!(sib.chip, ChipKind::Mt7927);
            assert_eq!(sib.capabilities, AdapterCapabilities::MT7927);
            assert!(manual_profile(&id, "mt7925").is_none());
        }
        assert!(manual_profile(r"PCI\VEN_14C3&DEV_7925", "mt7927").is_none());

        let m7920 = manual_profile(r"PCI\VEN_14C3&DEV_7920", "mt7922").unwrap();
        assert_eq!(m7920.capabilities, AdapterCapabilities::MTK_CONCURRENT);

        // MT7921 on-demand downgrade when chosen via mt7922 model
        let m7961 = manual_profile(r"PCI\VEN_14C3&DEV_7961", "mt7922").unwrap();
        assert_eq!(m7961.chip, ChipKind::Mt792x);
        assert_eq!(m7961.capabilities, AdapterCapabilities::MTK_ONDEMAND);
        let m7922 = manual_profile(r"PCI\VEN_14C3&DEV_7922", "mt7922").unwrap();
        assert_eq!(m7922.capabilities, AdapterCapabilities::MTK_CONCURRENT);

        // RTW89 device ID restriction
        assert!(manual_profile(r"PCI\VEN_10EC&DEV_8922", "rtl8922ae").is_some());
        assert!(manual_profile(r"PCI\VEN_10EC&DEV_C852", "rtl8922ae").is_none());

        // USB manual model & bus/vendor boundaries
        let musb = manual_profile(r"USB\VID_2357&PID_0150", "rtl8832cu").unwrap();
        assert_eq!(musb.bus, RadioBus::Usb);
        assert_eq!(musb.chip, ChipKind::Rtl8852Usb);
        assert_eq!(musb.vendor_name, "TP-Link");
        assert_eq!(musb.proxy_inf_name, "nekodrop_winusb.inf");
        assert_eq!(musb.proxy_service, "WinUSB");
        assert_eq!(musb.capabilities, AdapterCapabilities::RTL8852_USB);
        assert_eq!(musb.radio_family, None);
        assert!(manual_profile(r"USB\VID_2357&PID_9999", "rtl8832cu").is_some());
        assert!(manual_profile(r"USB\VID_0BDA&PID_8812", "rtl8832cu").is_none());
        // RTL8821CU USB manual model
        let m8821 = manual_profile(r"USB\VID_0BDA&PID_C820&MI_02", "rtl8821cu").unwrap();
        assert_eq!(m8821.bus, RadioBus::Usb);
        assert_eq!(m8821.chip, ChipKind::Rtl8821Usb);
        assert_eq!(m8821.vendor_name, "Realtek");
        assert_eq!(m8821.proxy_inf_name, "nekodrop_winusb.inf");
        assert_eq!(m8821.proxy_service, "WinUSB");
        assert_eq!(m8821.capabilities, AdapterCapabilities::RTL8821_USB);
        assert_eq!(m8821.radio_family, None);
        assert!(manual_profile(r"USB\VID_2357&PID_0150", "rtl8821cu").is_none());
        assert!(manual_profile(r"PCI\VEN_0BDA&DEV_C820", "rtl8821cu").is_none());
        assert!(manual_profile(r"PCI\VEN_2357&DEV_0150", "rtl8832cu").is_none());
        assert!(manual_profile(r"USB\VID_2357&PID_0150", "rtl8852ce").is_none());
        assert!(manual_profile(r"PCI\VEN_10EC&DEV_C852", "qu").is_none());
        assert!(manual_profile(r"PCI\VEN_8086&DEV_2723", "nope").is_none());
    }

    #[test]
    fn vendor_provider_matching_excludes_proxy_and_other_vendors() {
        let intel = builtin_profiles().into_iter().next().unwrap();
        assert!(!is_vendor_provider_match(&intel, "winairdrop project"));
        assert!(!is_vendor_provider_match(&intel, "WinAirDrop Project"));
        assert!(!is_vendor_provider_match(&intel, ""));
        assert!(!is_vendor_provider_match(&intel, "   "));
        assert!(is_vendor_provider_match(&intel, "Intel"));
        assert!(is_vendor_provider_match(&intel, "Intel Corporation"));
        assert!(is_vendor_provider_match(&intel, "Killer"));
        assert!(!is_vendor_provider_match(&intel, "Realtek Semiconductor Corp."));
    }
}
