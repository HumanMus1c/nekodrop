// SPDX-License-Identifier: GPL-2.0-only
// Protocol parsing and brand recognition derived from ZenShare / CatShare (MIT):
// Copyright 2025 Midori Kochiya
// Copyright 2026 HumanMus1c

//! Windows WinRT Wi-Fi Direct Autonomous GO (Legacy SoftAP) and adapter inspection.

use std::collections::{BTreeSet, HashMap};
use std::net::{IpAddr, Ipv4Addr};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use windows::core::HSTRING;
use windows::Devices::Enumeration::{
    DeviceInformation, DevicePairingKinds, DevicePairingProtectionLevel,
    DevicePairingRequestedEventArgs,
};
use windows::Devices::WiFiDirect::{
    WiFiDirectAdvertisement, WiFiDirectAdvertisementListenStateDiscoverability,
    WiFiDirectAdvertisementPublisher, WiFiDirectAdvertisementPublisherStatus,
    WiFiDirectAdvertisementPublisherStatusChangedEventArgs, WiFiDirectConfigurationMethod,
    WiFiDirectConnectionListener, WiFiDirectConnectionParameters,
    WiFiDirectConnectionRequestedEventArgs, WiFiDirectDevice, WiFiDirectError,
    WiFiDirectLegacySettings, WiFiDirectPairingProcedure,
};
use windows::Foundation::{EventRegistrationToken, TypedEventHandler};
use windows::Security::Credentials::PasswordCredential;
use windows::Win32::System::WinRT::{RoInitialize, RO_INIT_MULTITHREADED};
use windows_sys::Win32::Foundation::ERROR_BUFFER_OVERFLOW;
use windows_sys::Win32::NetworkManagement::IpHelper::{
    GetAdaptersAddresses, GAA_FLAG_INCLUDE_PREFIX, IP_ADAPTER_ADDRESSES_LH,
};
use windows_sys::Win32::NetworkManagement::Ndis::IfOperStatusUp;
use windows_sys::Win32::Networking::WinSock::{AF_INET, SOCKADDR_IN};

const SUPPORTED_CONFIG_METHODS: &[WiFiDirectConfigurationMethod] = &[
    WiFiDirectConfigurationMethod::PushButton,
    WiFiDirectConfigurationMethod::DisplayPin,
    WiFiDirectConfigurationMethod::ProvidePin,
];

static PAIRING_IN_PROGRESS: AtomicBool = AtomicBool::new(false);

const PAIRING_KINDS: DevicePairingKinds = DevicePairingKinds(
    DevicePairingKinds::ConfirmOnly.0
        | DevicePairingKinds::DisplayPin.0
        | DevicePairingKinds::ProvidePin.0
        | DevicePairingKinds::ConfirmPinMatch.0,
);

#[derive(Debug, Clone)]
pub struct WifiAdapterSnapshot {
    pub desc: String,
    pub if_index: u32,
    pub mac: Option<String>,
    pub ipv4s: Vec<IpAddr>,
    pub is_up: bool,
    pub is_wfd_virtual: bool,
}

#[derive(Debug, Clone, Default)]
pub struct HostWifiDirectInfo {
    pub if_index: Option<u32>,
    pub p2p_mac: Option<String>,
    pub p2p_device_mac: Option<String>,
    pub ipv4_addrs: Vec<IpAddr>,
    pub is_up: bool,
}

/// Active WinRT Wi-Fi Direct Autonomous GO + Legacy SoftAP session. Stops on [`Drop`].
pub struct WifiDirectAp {
    publisher: WiFiDirectAdvertisementPublisher,
    status_token: EventRegistrationToken,
    listener: Option<WiFiDirectConnectionListener>,
    conn_token: Option<EventRegistrationToken>,
    accepted_peers: Arc<Mutex<Vec<WiFiDirectDevice>>>,
    pub ssid: String,
    pub psk: String,
}

type StatusSignal = Arc<(Mutex<(bool, Option<WiFiDirectError>)>, Condvar)>;

impl WifiDirectAp {
    pub fn start_with_retry(
        ssid: &str,
        psk: &str,
        cancel: &AtomicBool,
        retry_window: Duration,
    ) -> Result<Self, String> {
        let deadline = Instant::now() + retry_window;
        loop {
            if cancel.load(Ordering::Relaxed) {
                return Err("cancelled".into());
            }
            match Self::start(ssid, psk) {
                Ok(ap) => return Ok(ap),
                Err(err) => {
                    if cancel.load(Ordering::Relaxed) {
                        return Err("cancelled".into());
                    }
                    if err.starts_with("Wi-Fi Direct aborted") && Instant::now() < deadline {
                        eprintln!("mtav1: wfd start retrying after transient abort: {err}");
                        for _ in 0..6 {
                            if cancel.load(Ordering::Relaxed) {
                                return Err("cancelled".into());
                            }
                            thread::sleep(Duration::from_millis(100));
                        }
                        continue;
                    }
                    return Err(err);
                }
            }
        }
    }

    pub fn start(ssid: &str, psk: &str) -> Result<Self, String> {
        let accepted_peers: Arc<Mutex<Vec<WiFiDirectDevice>>> = Arc::new(Mutex::new(Vec::new()));
        let (listener, conn_token) = create_connection_listener(&accepted_peers);

        let publisher = WiFiDirectAdvertisementPublisher::new()
            .map_err(|e| format!("WiFiDirectAdvertisementPublisher::new: {e}"))?;
        let adv = publisher
            .Advertisement()
            .map_err(|e| format!("Advertisement(): {e}"))?;
        let legacy = configure_advertisement(&adv, ssid, psk)?;

        let signal: StatusSignal = Arc::new((Mutex::new((false, None)), Condvar::new()));
        let signal_cb = Arc::clone(&signal);
        let status_token = publisher
            .StatusChanged(&TypedEventHandler::new(move |_sender, args| {
                if let Some(args) =
                    <Option<WiFiDirectAdvertisementPublisherStatusChangedEventArgs>>::as_ref(args)
                {
                        if let Ok(status) = args.Status() {
                            let err = args.Error().ok();
                            eprintln!("mtav1: wfd publisher status={status:?} err={err:?}");
                            let (lock, cv) = &*signal_cb;
                            if let Ok(mut g) = lock.lock() {
                                g.0 = true;
                                if err.is_some() {
                                    g.1 = err;
                                }
                                cv.notify_all();
                            }
                        }
                    }
                    Ok(())
                },
            ))
            .map_err(|e| format!("StatusChanged: {e}"))?;

        publisher.Start().map_err(|e| format!("Start(): {e}"))?;

        let mut ap = Self {
            publisher,
            status_token,
            listener,
            conn_token,
            accepted_peers,
            ssid: String::new(),
            psk: String::new(),
        };
        let _ = (ssid, psk, legacy);
        ap.wait_until_started(&signal)?;
        Ok(ap)
    }

    fn wait_until_started(&mut self, signal: &StatusSignal) -> Result<(), String> {
        let deadline = Instant::now() + Duration::from_secs(4);
        loop {
            let status = self
                .publisher
                .Status()
                .unwrap_or(WiFiDirectAdvertisementPublisherStatus::Created);
            match status {
                WiFiDirectAdvertisementPublisherStatus::Started => {
                    self.ssid.clear();
                    self.psk.clear();
                    return Ok(());
                }
                WiFiDirectAdvertisementPublisherStatus::Aborted => {
                    let last_err = signal.0.lock().ok().and_then(|g| g.1);
                    return Err(format_wfd_abort_error(last_err));
                }
                _ => {}
            }
            if Instant::now() >= deadline {
                eprintln!("mtav1: wfd publisher still {status:?} after 4s; continuing");
                return Ok(());
            }
            let (lock, cv) = &**signal;
            if let Ok(mut guard) = lock.lock() {
                if !guard.0 {
                    let wait = deadline
                        .saturating_duration_since(Instant::now())
                        .min(Duration::from_millis(300));
                    let (g, _) = cv
                        .wait_timeout(guard, wait)
                        .map_err(|_| "condvar wait poisoned".to_owned())?;
                    guard = g;
                }
                guard.0 = false;
            }
        }
    }
}

impl Drop for WifiDirectAp {
    fn drop(&mut self) {
        if let (Some(listener), Some(token)) = (&self.listener, self.conn_token) {
            let _ = listener.RemoveConnectionRequested(token);
        }
        if let Ok(mut guard) = self.accepted_peers.lock() {
            guard.clear();
        }
        let _ = self.publisher.RemoveStatusChanged(self.status_token);
        let _ = self.publisher.Stop();
    }
}

fn configure_advertisement(
    adv: &WiFiDirectAdvertisement,
    _ssid: &str,
    _psk: &str,
) -> Result<WiFiDirectLegacySettings, String> {
    adv.SetIsAutonomousGroupOwnerEnabled(true)
        .map_err(|e| format!("SetIsAutonomousGroupOwnerEnabled: {e}"))?;
    adv.SetListenStateDiscoverability(WiFiDirectAdvertisementListenStateDiscoverability::Intensive)
        .map_err(|e| format!("SetListenStateDiscoverability: {e}"))?;
    if let Ok(methods) = adv.SupportedConfigurationMethods() {
        for &m in SUPPORTED_CONFIG_METHODS {
            let _ = methods.Append(m);
        }
    }
    let legacy = adv
        .LegacySettings()
        .map_err(|e| format!("LegacySettings: {e}"))?;
    // P2pMacAutoGo mode: keep LegacySettings disabled so Windows emits real WFA P2P IEs
    // that Android Wi-Fi Direct peers discover and join by P2P Device MAC.
    legacy
        .SetIsEnabled(false)
        .map_err(|e| format!("SetIsEnabled(false): {e}"))?;
    let _ = PasswordCredential::new;
    Ok(legacy)
}

fn create_connection_listener(
    accepted_peers: &Arc<Mutex<Vec<WiFiDirectDevice>>>,
) -> (Option<WiFiDirectConnectionListener>, Option<EventRegistrationToken>) {
    let Ok(listener) = WiFiDirectConnectionListener::new() else {
        return (None, None);
    };
    let peers_ref = Arc::clone(accepted_peers);
    match listener.ConnectionRequested(&TypedEventHandler::new(move |_sender, args| {
        if let Some(args) = <Option<WiFiDirectConnectionRequestedEventArgs>>::as_ref(args) {
                if let Ok(req) = args.GetConnectionRequest() {
                    if let Ok(dev_info) = req.DeviceInformation() {
                        let peers_clone = Arc::clone(&peers_ref);
                        thread::spawn(move || {
                            let _ = unsafe { RoInitialize(RO_INIT_MULTITHREADED) };
                            accept_peer_connection(&dev_info, &peers_clone);
                        });
                    }
                }
            }
            Ok(())
        },
    )) {
        Ok(token) => (Some(listener), Some(token)),
        Err(_) => (None, None),
    }
}

fn pair_p2p_device_custom(dev_info: &DeviceInformation, dev_name: &str) {
    let Ok(pairing) = dev_info.Pairing() else {
        return;
    };
    let Ok(custom) = pairing.Custom() else {
        return;
    };
    let token = custom
        .PairingRequested(&TypedEventHandler::new(
            move |_sender, args: &Option<DevicePairingRequestedEventArgs>| {
                if let Some(args) = args.as_ref() {
                    let deferral = args.GetDeferral().ok();
                    let kind = args.PairingKind().ok();
                    match kind {
                        Some(k)
                            if k.contains(DevicePairingKinds::ConfirmOnly)
                                || k.contains(DevicePairingKinds::DisplayPin)
                                || k.contains(DevicePairingKinds::ConfirmPinMatch) =>
                        {
                            let _ = args.Accept();
                        }
                        Some(k) if k.contains(DevicePairingKinds::ProvidePin) => {
                            let pin = args
                                .Pin()
                                .ok()
                                .map(|s| s.to_string_lossy())
                                .unwrap_or_default();
                            let _ = args.AcceptWithPin(&HSTRING::from(pin.as_str()));
                        }
                        _ => {
                            let _ = args.Accept();
                        }
                    }
                    if let Some(d) = deferral {
                        let _ = d.Complete();
                    }
                }
                Ok(())
            },
        ))
        .ok();
    if let Ok(params) = WiFiDirectConnectionParameters::new() {
        let _ = params.SetGroupOwnerIntent(14);
        if let Ok(procs) = params.PreferenceOrderedConfigurationMethods() {
            for &m in SUPPORTED_CONFIG_METHODS {
                let _ = procs.Append(m);
            }
        }
        let _ = params.SetPreferredPairingProcedure(WiFiDirectPairingProcedure::Invitation);
        if let Ok(op) = custom.PairWithProtectionLevelAndSettingsAsync(
            PAIRING_KINDS,
            DevicePairingProtectionLevel::Default,
            &params,
        ) {
            let status = op.get().ok().and_then(|r| r.Status().ok());
            eprintln!("mtav1: wfd custom pairing {dev_name} status={status:?}");
        }
    }
    if let Some(t) = token {
        let _ = custom.RemovePairingRequested(t);
    }
}

fn open_wfd_device(
    dev_id: &HSTRING,
    dev_name: &str,
    accepted_peers: &Arc<Mutex<Vec<WiFiDirectDevice>>>,
) -> bool {
    match WiFiDirectDevice::FromIdAsync(dev_id).and_then(|op| op.get()) {
        Ok(dev) => {
            let status = dev.ConnectionStatus().ok();
            eprintln!("mtav1: wfd peer accepted name={dev_name} status={status:?}");
            if let Ok(mut guard) = accepted_peers.lock() {
                guard.push(dev);
            }
            true
        }
        Err(e) => {
            eprintln!("mtav1: wfd FromIdAsync failed name={dev_name}: {e}");
            false
        }
    }
}

fn accept_peer_connection(
    dev_info: &DeviceInformation,
    accepted_peers: &Arc<Mutex<Vec<WiFiDirectDevice>>>,
) {
    let Ok(dev_id) = dev_info.Id() else {
        return;
    };
    let dev_name = dev_info
        .Name()
        .map_or_else(|_| "<unknown>".to_owned(), |s| s.to_string_lossy());
    let pairing = dev_info.Pairing().ok();
    let already_paired = pairing
        .as_ref()
        .and_then(|p| p.IsPaired().ok())
        .unwrap_or(false);
    eprintln!("mtav1: wfd connection request name={dev_name} paired={already_paired}");

    if already_paired {
        if open_wfd_device(&dev_id, &dev_name, accepted_peers) {
            return;
        }
        if let Some(p) = pairing {
            if let Ok(op) = p.UnpairAsync() {
                let status = op.get().ok().and_then(|r| r.Status().ok());
                eprintln!("mtav1: wfd stale unpair name={dev_name} status={status:?}");
            }
        }
        thread::sleep(Duration::from_secs(1));
        let refreshed = DeviceInformation::CreateFromIdAsync(&dev_id)
            .and_then(|op| op.get())
            .unwrap_or_else(|_| dev_info.clone());
        pair_p2p_device_custom(&refreshed, &dev_name);
    } else if !PAIRING_IN_PROGRESS.swap(true, Ordering::SeqCst) {
        pair_p2p_device_custom(dev_info, &dev_name);
        PAIRING_IN_PROGRESS.store(false, Ordering::SeqCst);
    } else {
        eprintln!("mtav1: wfd pairing already in progress; skipping duplicate for {dev_name}");
    }

    let _ = open_wfd_device(&dev_id, &dev_name, accepted_peers);
}

fn format_wfd_abort_error(err: Option<WiFiDirectError>) -> String {
    match err {
        Some(WiFiDirectError::RadioNotAvailable) => {
            "Wi-Fi Direct aborted: RadioNotAvailable (turn on Wi-Fi radio or wait for adapter hand-back)".into()
        }
        Some(WiFiDirectError::ResourceInUse) => {
            "Wi-Fi Direct aborted: ResourceInUse (disable Mobile Hotspot)".into()
        }
        Some(other) => format!("Wi-Fi Direct aborted: {other:?}"),
        None => "Wi-Fi Direct aborted (disable Mobile Hotspot or check Wi-Fi radio)".into(),
    }
}

pub fn wait_for_wifi_adapter_present(cancel: &AtomicBool, timeout: Duration) -> bool {
    let deadline = Instant::now() + timeout;
    loop {
        if cancel.load(Ordering::Relaxed) {
            return false;
        }
        if list_wifi_adapters().iter().any(|a| !a.is_wfd_virtual) {
            return true;
        }
        if Instant::now() >= deadline {
            return false;
        }
        thread::sleep(Duration::from_millis(200));
    }
}

pub fn wait_for_wfd_adapters_down(timeout: Duration) {
    let deadline = Instant::now() + timeout;
    loop {
        let any_up = list_wifi_adapters()
            .into_iter()
            .any(|a| a.is_wfd_virtual && a.is_up);
        if !any_up || Instant::now() >= deadline {
            return;
        }
        thread::sleep(Duration::from_millis(150));
    }
}

pub fn wait_for_active_adapter_diff(
    before: &[WifiAdapterSnapshot],
    timeout: Duration,
) -> HostWifiDirectInfo {
    let before_up: BTreeSet<u32> = before
        .iter()
        .filter(|a| a.is_wfd_virtual && a.is_up)
        .map(|a| a.if_index)
        .collect();
    let start = Instant::now();
    let deadline = start + timeout;

    loop {
        let snapshots = list_wifi_adapters();
        let info = resolve_wfd_info(&snapshots, &before_up);
        let newly_up = info.is_up && info.if_index.is_some_and(|i| !before_up.contains(&i));
        let past_grace = start.elapsed() >= Duration::from_millis(500);
        // In P2pMacAutoGo mode Windows assigns a routable IPv4 only after a peer joins,
        // so return as soon as the GO adapter is up and p2p_device_mac is resolved.
        if (info.is_up && info.p2p_device_mac.is_some() && (newly_up || past_grace))
            || Instant::now() >= deadline
        {
            return info;
        }
        thread::sleep(Duration::from_millis(100));
    }
}

fn wfd_adapter_number(desc: &str) -> u32 {
    desc.rsplit_once('#')
        .and_then(|(_, n)| n.trim().parse::<u32>().ok())
        .unwrap_or(u32::MAX)
}

fn resolve_wfd_info(
    snapshots: &[WifiAdapterSnapshot],
    before_up: &BTreeSet<u32>,
) -> HostWifiDirectInfo {
    let ics_ip = IpAddr::V4(Ipv4Addr::new(192, 168, 137, 1));
    if let Some(best) = snapshots
        .iter()
        .filter(|c| c.is_wfd_virtual)
        .max_by_key(|c| {
            let routable = c
                .ipv4s
                .iter()
                .any(|ip| matches!(ip, IpAddr::V4(v4) if !v4.is_link_local() && !v4.is_unspecified()));
            let newly_up = c.is_up && !before_up.contains(&c.if_index);
            let has_ics = c.ipv4s.contains(&ics_ip);
            (
                u8::from(c.is_up),
                newly_up,
                routable,
                has_ics,
                c.desc.to_ascii_lowercase().contains("#2"),
                c.mac.is_some(),
            )
        })
    {
        let p2p_device_mac = snapshots
            .iter()
            .filter(|c| c.is_wfd_virtual && c.if_index != best.if_index && c.mac.is_some())
            .min_by_key(|c| wfd_adapter_number(&c.desc))
            .and_then(|c| c.mac.clone())
            .or_else(|| best.mac.clone());
        return HostWifiDirectInfo {
            if_index: Some(best.if_index),
            p2p_mac: best.mac.clone(),
            p2p_device_mac,
            ipv4_addrs: best.ipv4s.clone(),
            is_up: best.is_up,
        };
    }
    let fallback_mac = snapshots.iter().find_map(|s| s.mac.clone());
    HostWifiDirectInfo {
        p2p_mac: fallback_mac.clone(),
        p2p_device_mac: fallback_mac,
        ..HostWifiDirectInfo::default()
    }
}

#[must_use]
pub fn list_wifi_adapters() -> Vec<WifiAdapterSnapshot> {
    let mut size: u32 = 16 * 1024;
    let mut buf: Vec<u64> = vec![0u64; (size as usize).div_ceil(std::mem::size_of::<u64>())];

    // SAFETY: `buf` is 8-byte aligned and sized by `size`.
    let rc = unsafe {
        GetAdaptersAddresses(
            AF_INET as u32,
            GAA_FLAG_INCLUDE_PREFIX,
            std::ptr::null(),
            buf.as_mut_ptr().cast::<IP_ADAPTER_ADDRESSES_LH>(),
            &raw mut size,
        )
    };
    if rc == ERROR_BUFFER_OVERFLOW {
        buf.resize((size as usize).div_ceil(std::mem::size_of::<u64>()), 0);
        // SAFETY: resized 8-byte-aligned buffer matches `size` returned by Windows.
        let rc2 = unsafe {
            GetAdaptersAddresses(
                AF_INET as u32,
                GAA_FLAG_INCLUDE_PREFIX,
                std::ptr::null(),
                buf.as_mut_ptr().cast::<IP_ADAPTER_ADDRESSES_LH>(),
                &raw mut size,
            )
        };
        if rc2 != 0 {
            return Vec::new();
        }
    } else if rc != 0 {
        return Vec::new();
    }

    let mut out = Vec::new();
    let mut ptr = buf.as_ptr().cast::<IP_ADAPTER_ADDRESSES_LH>();
    while !ptr.is_null() {
        // SAFETY: linked list nodes live within `buf`.
        let node = unsafe { &*ptr };
        let desc = pwstr_to_string(node.Description);
        let lower = desc.to_ascii_lowercase();
        let is_wfd_virtual = lower.contains("wi-fi direct virtual adapter");
        let is_wifi = node.IfType == 71
            || is_wfd_virtual
            || lower.contains("wi-fi")
            || lower.contains("wireless")
            || lower.contains("wlan");

        if is_wifi {
            // SAFETY: `Anonymous1.Anonymous.IfIndex` holds the IPv4 interface index.
            let if_index = unsafe { node.Anonymous1.Anonymous.IfIndex };
            let mac = if node.PhysicalAddressLength == 6 {
                Some(format!(
                    "{:02x}:{:02x}:{:02x}:{:02x}:{:02x}:{:02x}",
                    node.PhysicalAddress[0],
                    node.PhysicalAddress[1],
                    node.PhysicalAddress[2],
                    node.PhysicalAddress[3],
                    node.PhysicalAddress[4],
                    node.PhysicalAddress[5]
                ))
            } else {
                None
            };

            let mut ipv4s = Vec::new();
            let mut uni = node.FirstUnicastAddress;
            while !uni.is_null() {
                // SAFETY: unicast nodes live inside `buf`.
                let ua = unsafe { &*uni };
                let sa = ua.Address.lpSockaddr;
                if !sa.is_null() {
                    // SAFETY: `sa_family` is the first field of `SOCKADDR`.
                    let family = unsafe { (*sa).sa_family };
                    if family == AF_INET {
                        // SAFETY: `sa_family == AF_INET` guarantees `SOCKADDR_IN`.
                        let sin = unsafe { sa.cast::<SOCKADDR_IN>().read_unaligned() };
                        // SAFETY: `sin_addr.S_un.S_un_b` holds the 4 IPv4 octets.
                        let octets = unsafe { sin.sin_addr.S_un.S_un_b };
                        ipv4s.push(IpAddr::V4(Ipv4Addr::new(
                            octets.s_b1,
                            octets.s_b2,
                            octets.s_b3,
                            octets.s_b4,
                        )));
                    }
                }
                uni = ua.Next;
            }

            out.push(WifiAdapterSnapshot {
                desc,
                if_index,
                mac,
                ipv4s,
                is_up: node.OperStatus == IfOperStatusUp,
                is_wfd_virtual,
            });
        }

        ptr = node.Next;
    }

    let _ = HashMap::<u32, ()>::new();
    out
}

fn pwstr_to_string(ptr: *const u16) -> String {
    if ptr.is_null() {
        return String::new();
    }
    let mut len = 0usize;
    // SAFETY: Windows PWSTR pointers are NUL-terminated.
    while unsafe { *ptr.add(len) } != 0 {
        len += 1;
    }
    // SAFETY: `ptr` spans `len` UTF-16 code units.
    String::from_utf16_lossy(unsafe { std::slice::from_raw_parts(ptr, len) })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_wfd_abort_errors_with_specific_reason() {
        assert_eq!(
            format_wfd_abort_error(Some(WiFiDirectError::RadioNotAvailable)),
            "Wi-Fi Direct aborted: RadioNotAvailable (turn on Wi-Fi radio or wait for adapter hand-back)"
        );
        assert_eq!(
            format_wfd_abort_error(Some(WiFiDirectError::ResourceInUse)),
            "Wi-Fi Direct aborted: ResourceInUse (disable Mobile Hotspot)"
        );
        assert_eq!(
            format_wfd_abort_error(None),
            "Wi-Fi Direct aborted (disable Mobile Hotspot or check Wi-Fi radio)"
        );
    }

    #[test]
    fn resolve_wfd_info_picks_lowest_numbered_p2p_device_mac() {
        let snapshots = vec![
            WifiAdapterSnapshot {
                desc: "Microsoft Wi-Fi Direct Virtual Adapter #27".to_owned(),
                if_index: 102,
                mac: Some("b2:a4:60:33:6d:dc".to_owned()),
                ipv4s: vec![IpAddr::V4(Ipv4Addr::new(192, 168, 137, 1))],
                is_up: true,
                is_wfd_virtual: true,
            },
            WifiAdapterSnapshot {
                desc: "Microsoft Wi-Fi Direct Virtual Adapter #26".to_owned(),
                if_index: 92,
                mac: Some("b0:a4:60:33:6d:dd".to_owned()),
                ipv4s: vec![IpAddr::V4(Ipv4Addr::new(169, 254, 102, 83))],
                is_up: false,
                is_wfd_virtual: true,
            },
            WifiAdapterSnapshot {
                desc: "Microsoft Wi-Fi Direct Virtual Adapter #30".to_owned(),
                if_index: 110,
                mac: Some("b2:a4:60:33:6d:dd".to_owned()),
                ipv4s: Vec::new(),
                is_up: false,
                is_wfd_virtual: true,
            },
        ];
        let info = resolve_wfd_info(&snapshots, &BTreeSet::new());
        assert_eq!(info.if_index, Some(102));
        assert_eq!(info.p2p_mac.as_deref(), Some("b2:a4:60:33:6d:dc"));
        assert_eq!(info.p2p_device_mac.as_deref(), Some("b0:a4:60:33:6d:dd"));
    }
}
