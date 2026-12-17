// SPDX-License-Identifier: GPL-2.0-only
// Protocol parsing and brand recognition derived from ZenShare / CatShare (MIT):
// Copyright 2025 Midori Kochiya
// Copyright 2026 HumanMus1c

//! Windows `wlanapi.dll` Wi-Fi STA client to join a peer's `DIRECT-*` SoftAP temporarily
//! and restore the previous Wi-Fi profile on [`Drop`].

use std::ffi::CStr;
use std::fmt::Write as _;
use std::net::Ipv4Addr;
use std::ptr::null_mut;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use uuid::Uuid;
use windows_sys::Win32::Foundation::ERROR_BUFFER_OVERFLOW;
use windows_sys::Win32::NetworkManagement::IpHelper::{
    GetAdaptersAddresses, GAA_FLAG_INCLUDE_GATEWAYS, GAA_FLAG_INCLUDE_PREFIX,
    IP_ADAPTER_ADDRESSES_LH,
};
use windows_sys::Win32::NetworkManagement::Ndis::IfOperStatusUp;
use windows_sys::Win32::Networking::WinSock::{AF_INET, SOCKADDR, SOCKADDR_IN};

const DEFAULT_WFD_GO_IP: Ipv4Addr = Ipv4Addr::new(192, 168, 49, 1);
const ASSOC_TIMEOUT: Duration = Duration::from_secs(24);
const WLAN_INTF_OPCODE_CURRENT_CONNECTION: u32 = 7;

#[repr(C)]
struct WlanConnectParams {
    mode: u32,
    profile_name: *const u16,
    ssid: usize,
    bssid_list: usize,
    bss_type: u32,
    flags: u32,
}

type GuidBytes = [u8; 16];

#[link(name = "wlanapi")]
unsafe extern "system" {
    fn WlanOpenHandle(
        client_version: u32,
        reserved: usize,
        negotiated_version: *mut u32,
        handle: *mut usize,
    ) -> u32;
    fn WlanCloseHandle(handle: usize, reserved: usize) -> u32;
    fn WlanEnumInterfaces(handle: usize, reserved: usize, list: *mut *mut u8) -> u32;
    fn WlanQueryInterface(
        handle: usize,
        iface_guid: *const GuidBytes,
        opcode: u32,
        reserved: usize,
        size: *mut u32,
        data: *mut *mut u8,
        value_type: *mut u32,
    ) -> u32;
    fn WlanSetProfile(
        handle: usize,
        iface_guid: *const GuidBytes,
        flags: u32,
        profile_xml: *const u16,
        all_user_security: usize,
        overwrite: i32,
        reserved: usize,
        reason_code: *mut u32,
    ) -> u32;
    fn WlanDeleteProfile(
        handle: usize,
        iface_guid: *const GuidBytes,
        profile_name: *const u16,
        reserved: usize,
    ) -> u32;
    fn WlanConnect(
        handle: usize,
        iface_guid: *const GuidBytes,
        params: *const WlanConnectParams,
        reserved: usize,
    ) -> u32;
    fn WlanDisconnect(handle: usize, iface_guid: *const GuidBytes, reserved: usize) -> u32;
    fn WlanScan(
        handle: usize,
        iface_guid: *const GuidBytes,
        ssid: usize,
        ie_data: usize,
        reserved: usize,
    ) -> u32;
    fn WlanFreeMemory(mem: *mut u8);
}

struct WlanHandle(usize);
impl WlanHandle {
    fn open() -> Result<Self, String> {
        let mut ver = 0u32;
        let mut h = 0usize;
        // SAFETY: Output pointers point to initialized stack locals.
        let rc = unsafe { WlanOpenHandle(2, 0, &mut ver, &mut h) };
        if rc != 0 {
            return Err(format!("WlanOpenHandle failed ({rc})"));
        }
        Ok(Self(h))
    }
}
impl Drop for WlanHandle {
    fn drop(&mut self) {
        // SAFETY: `self.0` was obtained from `WlanOpenHandle`.
        unsafe {
            WlanCloseHandle(self.0, 0);
        }
    }
}

struct WlanMem(*mut u8);
impl Drop for WlanMem {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: `self.0` was allocated by `wlanapi.dll`.
            unsafe { WlanFreeMemory(self.0) };
        }
    }
}

/// Active temporary Wi-Fi STA connection to the sender's `DIRECT-*` SoftAP.
/// Disconnects, removes the temporary profile, and restores the prior profile on [`Drop`].
pub struct WifiStaSession {
    iface_guid: Uuid,
    temp_profile_name: String,
    previous_profile_name: Option<String>,
    pub gateway_ip: Ipv4Addr,
}

impl WifiStaSession {
    pub fn connect(ssid: &str, psk: &str, cancel: &AtomicBool) -> Result<Self, String> {
        if ssid.trim().is_empty() {
            return Err("sender P2pInfo has empty SSID".into());
        }
        let handle = WlanHandle::open()?;
        let ifaces = enum_interfaces(&handle)?;
        let (iface_guid, iface_state) = ifaces
            .into_iter()
            .max_by_key(|(_, st)| u8::from(*st == 1))
            .ok_or_else(|| "no Wi-Fi interface found".to_owned())?;

        let previous_profile_name = if iface_state == 1 {
            query_current_profile(&handle, iface_guid).filter(|p| p != ssid)
        } else {
            None
        };

        let xml = build_wpa2_profile_xml(ssid, psk);
        let wide_xml = to_wide(&xml);
        let mut reason = 0u32;
        let guid_le = iface_guid.to_bytes_le();
        // SAFETY: Valid WLAN handle, GUID, and NUL-terminated UTF-16 XML.
        let rc = unsafe {
            WlanSetProfile(
                handle.0,
                &guid_le,
                0,
                wide_xml.as_ptr(),
                0,
                1,
                0,
                &mut reason,
            )
        };
        if rc != 0 {
            return Err(format!("WlanSetProfile failed (rc={rc}, reason={reason})"));
        }

        // SAFETY: Valid handle and GUID for scan kick.
        let _ = unsafe { WlanScan(handle.0, &guid_le, 0, 0, 0) };

        let wide_name = to_wide(ssid);
        let params = WlanConnectParams {
            mode: 0, // wlan_connection_mode_profile
            profile_name: wide_name.as_ptr(),
            ssid: 0,
            bssid_list: 0,
            bss_type: 1, // dot11_BSS_type_infrastructure
            flags: 0,
        };
        // SAFETY: Valid handle, GUID, and connect parameters.
        let connect_rc = unsafe { WlanConnect(handle.0, &guid_le, &params, 0) };
        if connect_rc != 0 {
            cleanup_wlan(&handle, iface_guid, ssid, previous_profile_name.as_deref());
            return Err(format!("WlanConnect failed ({connect_rc})"));
        }

        let start = Instant::now();
        let mut last_reissue = start;
        loop {
            if cancel.load(Ordering::Relaxed) {
                cleanup_wlan(&handle, iface_guid, ssid, previous_profile_name.as_deref());
                return Err("cancelled".into());
            }
            if query_current_profile(&handle, iface_guid).as_deref() == Some(ssid) {
                if let Some((_local, gw)) = find_adapter_gateway(&iface_guid) {
                    return Ok(Self {
                        iface_guid,
                        temp_profile_name: ssid.to_owned(),
                        previous_profile_name,
                        gateway_ip: gw,
                    });
                }
            }
            if start.elapsed() >= ASSOC_TIMEOUT {
                cleanup_wlan(&handle, iface_guid, ssid, previous_profile_name.as_deref());
                return Err(format!("timed out joining SoftAP {ssid}"));
            }
            if last_reissue.elapsed() >= Duration::from_secs(7) {
                // SAFETY: Re-kick connect if Windows failed first passive attempt.
                let _ = unsafe { WlanConnect(handle.0, &guid_le, &params, 0) };
                last_reissue = Instant::now();
            }
            thread::sleep(Duration::from_millis(250));
        }
    }
}

impl Drop for WifiStaSession {
    fn drop(&mut self) {
        if let Ok(handle) = WlanHandle::open() {
            cleanup_wlan(
                &handle,
                self.iface_guid,
                &self.temp_profile_name,
                self.previous_profile_name.as_deref(),
            );
        }
    }
}

fn cleanup_wlan(
    handle: &WlanHandle,
    iface_guid: Uuid,
    temp_profile: &str,
    previous_profile: Option<&str>,
) {
    let guid_le = iface_guid.to_bytes_le();
    // SAFETY: Best-effort disconnect/delete/restore on valid handle + GUID.
    unsafe {
        if query_current_profile(handle, iface_guid).as_deref() == Some(temp_profile) {
            let _ = WlanDisconnect(handle.0, &guid_le, 0);
        }
        let w_temp = to_wide(temp_profile);
        let _ = WlanDeleteProfile(handle.0, &guid_le, w_temp.as_ptr(), 0);
        if let Some(prev) = previous_profile {
            let w_prev = to_wide(prev);
            let params = WlanConnectParams {
                mode: 0,
                profile_name: w_prev.as_ptr(),
                ssid: 0,
                bssid_list: 0,
                bss_type: 1,
                flags: 0,
            };
            let _ = WlanConnect(handle.0, &guid_le, &params, 0);
        }
    }
}

fn enum_interfaces(handle: &WlanHandle) -> Result<Vec<(Uuid, u32)>, String> {
    let mut mem = WlanMem(null_mut());
    // SAFETY: `handle.0` is valid and `mem.0` receives WLAN_INTERFACE_INFO_LIST.
    let rc = unsafe { WlanEnumInterfaces(handle.0, 0, &mut mem.0) };
    if rc != 0 {
        return Err(format!("WlanEnumInterfaces failed ({rc})"));
    }
    if mem.0.is_null() {
        return Ok(Vec::new());
    }
    // SAFETY: `WLAN_INTERFACE_INFO_LIST` header is `(dwNumberOfItems: u32, dwIndex: u32)` followed by 532-byte entries.
    let entries = unsafe {
        let count = mem.0.cast::<u32>().read() as usize;
        std::slice::from_raw_parts(mem.0.add(8), count * 532)
            .as_chunks::<532>()
            .0
            .iter()
            .map(|chunk| {
                let guid = Uuid::from_bytes_le(chunk[..16].try_into().unwrap());
                let state = u32::from_le_bytes(chunk[528..532].try_into().unwrap());
                (guid, state)
            })
            .collect()
    };
    Ok(entries)
}

fn query_current_profile(handle: &WlanHandle, iface_guid: Uuid) -> Option<String> {
    let mut size = 0u32;
    let mut mem = WlanMem(null_mut());
    let mut val_type = 0u32;
    let guid_le = iface_guid.to_bytes_le();
    // SAFETY: Queries `WLAN_CONNECTION_ATTRIBUTES` (`isState` + `wlanConnectionMode` + 256-WCHAR `strProfileName`).
    let rc = unsafe {
        WlanQueryInterface(
            handle.0,
            &guid_le,
            WLAN_INTF_OPCODE_CURRENT_CONNECTION,
            0,
            &mut size,
            &mut mem.0,
            &mut val_type,
        )
    };
    if rc != 0 || mem.0.is_null() || size < 520 {
        return None;
    }
    // SAFETY: Reading `strProfileName` UTF-16 slice starting at byte offset 8 inside `mem.0`.
    let name = unsafe {
        let raw = std::slice::from_raw_parts(mem.0.add(8).cast::<u16>(), 256);
        let len = raw.iter().position(|&c| c == 0).unwrap_or(raw.len());
        String::from_utf16_lossy(&raw[..len])
    };
    (!name.is_empty()).then_some(name)
}

fn find_adapter_gateway(iface_guid: &Uuid) -> Option<(Ipv4Addr, Ipv4Addr)> {
    let target = format!("{{{}}}", iface_guid.hyphenated());
    let flags = GAA_FLAG_INCLUDE_PREFIX | GAA_FLAG_INCLUDE_GATEWAYS;
    let mut size: u32 = 32 * 1024;
    let mut buf: Vec<u64> = vec![0u64; (size as usize).div_ceil(std::mem::size_of::<u64>())];

    // SAFETY: Aligned buffer holds `IP_ADAPTER_ADDRESSES_LH` list.
    let rc = unsafe {
        GetAdaptersAddresses(
            AF_INET as u32,
            flags,
            std::ptr::null(),
            buf.as_mut_ptr().cast::<IP_ADAPTER_ADDRESSES_LH>(),
            &raw mut size,
        )
    };
    let rc = if rc == ERROR_BUFFER_OVERFLOW {
        buf.resize((size as usize).div_ceil(std::mem::size_of::<u64>()), 0);
        // SAFETY: Resized aligned buffer.
        unsafe {
            GetAdaptersAddresses(
                AF_INET as u32,
                flags,
                std::ptr::null(),
                buf.as_mut_ptr().cast::<IP_ADAPTER_ADDRESSES_LH>(),
                &raw mut size,
            )
        }
    } else {
        rc
    };
    if rc != 0 {
        return None;
    }

    let mut cur = buf.as_ptr().cast::<IP_ADAPTER_ADDRESSES_LH>();
    while !cur.is_null() {
        // SAFETY: Linked list resides within `buf`.
        let node = unsafe { &*cur };
        if node.OperStatus == IfOperStatusUp && !node.AdapterName.is_null() {
            // SAFETY: `AdapterName` is a valid NUL-terminated ASCII adapter GUID.
            let name = unsafe { CStr::from_ptr(node.AdapterName.cast()) }.to_string_lossy();
            if name.eq_ignore_ascii_case(&target) {
                let mut local = None;
                let mut ua = node.FirstUnicastAddress;
                while !ua.is_null() {
                    // SAFETY: `ua` lives inside `buf`.
                    let u = unsafe { &*ua };
                    // SAFETY: `lpSockaddr` points into `buf`.
                    if let Some(ip) = unsafe { sockaddr_ipv4(u.Address.lpSockaddr) } {
                        if !ip.is_link_local() && !ip.is_loopback() && !ip.is_unspecified() {
                            local = Some(ip);
                            break;
                        }
                    }
                    ua = u.Next;
                }
                if let Some(ip) = local {
                    let mut gw_ip = None;
                    let mut gw = node.FirstGatewayAddress;
                    while !gw.is_null() {
                        // SAFETY: `gw` lives inside `buf`.
                        let g = unsafe { &*gw };
                        // SAFETY: `lpSockaddr` points into `buf`.
                        if let Some(cand) = unsafe { sockaddr_ipv4(g.Address.lpSockaddr) } {
                            if !cand.is_unspecified() {
                                gw_ip = Some(cand);
                                break;
                            }
                        }
                        gw = g.Next;
                    }
                    return Some((ip, gw_ip.unwrap_or(DEFAULT_WFD_GO_IP)));
                }
            }
        }
        cur = node.Next;
    }
    None
}

unsafe fn sockaddr_ipv4(ptr: *const SOCKADDR) -> Option<Ipv4Addr> {
    if ptr.is_null() {
        return None;
    }
    // SAFETY: Caller guarantees `ptr` is valid `SOCKADDR`.
    let family = unsafe { (*ptr).sa_family };
    if family != AF_INET {
        return None;
    }
    // SAFETY: `sa_family == AF_INET` implies `SOCKADDR_IN`.
    let sin = unsafe { ptr.cast::<SOCKADDR_IN>().read_unaligned() };
    // SAFETY: Reading initialized 4-byte IPv4 octets.
    let b = unsafe { sin.sin_addr.S_un.S_un_b };
    Some(Ipv4Addr::new(b.s_b1, b.s_b2, b.s_b3, b.s_b4))
}

fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

fn xml_escape(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            _ => out.push(ch),
        }
    }
    out
}

fn ssid_hex(ssid: &str) -> String {
    let mut hex = String::with_capacity(ssid.len() * 2);
    for b in ssid.as_bytes() {
        let _ = write!(hex, "{b:02X}");
    }
    hex
}

fn build_wpa2_profile_xml(ssid: &str, psk: &str) -> String {
    let escaped_name = xml_escape(ssid);
    let escaped_psk = xml_escape(psk);
    let hex = ssid_hex(ssid);
    format!(
        r#"<?xml version="1.0"?>
<WLANProfile xmlns="http://www.microsoft.com/networking/WLAN/profile/v1">
    <name>{escaped_name}</name>
    <SSIDConfig>
        <SSID>
            <hex>{hex}</hex>
            <name>{escaped_name}</name>
        </SSID>
        <nonBroadcast>true</nonBroadcast>
    </SSIDConfig>
    <connectionType>ESS</connectionType>
    <connectionMode>manual</connectionMode>
    <MSM>
        <security>
            <authEncryption>
                <authentication>WPA2PSK</authentication>
                <encryption>AES</encryption>
                <useOneX>false</useOneX>
            </authEncryption>
            <sharedKey>
                <keyType>passPhrase</keyType>
                <protected>false</protected>
                <keyMaterial>{escaped_psk}</keyMaterial>
            </sharedKey>
        </security>
    </MSM>
</WLANProfile>"#
    )
}
