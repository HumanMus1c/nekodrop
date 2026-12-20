// SPDX-License-Identifier: GPL-2.0-only
// Protocol parsing and brand recognition derived from ZenShare / CatShare (MIT):
// Copyright 2025 Midori Kochiya
// Copyright 2026 HumanMus1c

//! Windows WinRT BLE Active Scan worker for MTA v1 discovery and v2 deduplication.

use crate::ble_peripheral::BlePeripheral;
use crate::crypto::{
    generate_random_psk, generate_random_ssid, generate_sender_id, BleSecurity, DeviceInfo,
    P2pInfo, CATSHARE_COMPAT_VERSION, CHAR_P2P_UUID,
};
use crate::protocol::{
    is_v2_adv_service_data, parse_service_data_16, MtaV1Accumulator, MtaV1Sighting, RawBleFrame,
    UUID_CHAR_9896_U128, UUID_CHAR_9897_U128, UUID_CHAR_9954_U128, UUID_SVC_9955_U128,
    UUID_SVC_9999_U128,
};
use crate::transfer::{
    prepare_zip, receive_from_peer, ReceiveOutcome, SendOutcome, SenderServer, ServiceRadioGate,
};
use crate::wfd::{
    list_wifi_adapters, wait_for_active_adapter_diff, wait_for_wfd_adapters_down,
    wait_for_wifi_adapter_present, WifiDirectAp,
};
use crate::wifi_sta::WifiStaSession;
use crate::Result;
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::io::{self, BufRead};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, SyncSender};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread;
use std::time::{Duration, Instant};
use uuid::Uuid;
use windows::core::GUID;
use windows::Devices::Bluetooth::Advertisement::{
    BluetoothLEAdvertisementReceivedEventArgs, BluetoothLEAdvertisementWatcher,
    BluetoothLEScanningMode,
};
use windows::Devices::Bluetooth::GenericAttributeProfile::{
    GattCharacteristic, GattCommunicationStatus, GattDeviceService, GattSession, GattWriteOption,
};
use windows::Devices::Bluetooth::{
    BluetoothAddressType, BluetoothCacheMode, BluetoothLEDevice,
};
use windows::Foundation::TypedEventHandler;
use windows::Storage::Streams::{DataReader, DataWriter, IBuffer};
use windows::Win32::System::WinRT::{RoInitialize, RO_INIT_MULTITHREADED};

const MIN_RSSI: i16 = -90;
const PEER_TTL: Duration = Duration::from_secs(15);
const V2_CACHE_TTL: Duration = Duration::from_secs(120);
const V1_CACHE_TTL: Duration = Duration::from_secs(60);
const PROBE_TIMEOUT: Duration = Duration::from_secs(4);
const MAX_CONCURRENT_PROBES: usize = 2;
const XIAOMI_P2P_WARM_TTL: Duration = Duration::from_secs(60);
const XIAOMI_WARMUP_WAIT: Duration = Duration::from_millis(9900);
const XIAOMI_WARMUP_POLL_TIMEOUT: Duration = Duration::from_millis(4500);
const XIAOMI_WARMUP_POLL_INTERVAL: Duration = Duration::from_millis(150);
const STAGE2_GATT_GRACE: Duration = Duration::from_millis(150);

static XIAOMI_P2P_WARM_CACHE: OnceLock<Mutex<HashMap<String, Instant>>> = OnceLock::new();

fn xiaomi_warm_cache() -> &'static Mutex<HashMap<String, Instant>> {
    XIAOMI_P2P_WARM_CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

fn xiaomi_warmup_cache_key(peer_name: &str, ble_address: u64) -> String {
    let trimmed = peer_name.trim();
    if trimmed.is_empty() {
        format!("addr:{ble_address:012x}")
    } else {
        trimmed.to_ascii_lowercase()
    }
}

fn is_warm_in_cache(cache: &HashMap<String, Instant>, key: &str, now: Instant) -> bool {
    cache
        .get(key)
        .is_some_and(|seen| now.saturating_duration_since(*seen) < XIAOMI_P2P_WARM_TTL)
}

fn record_warm_in_cache(cache: &mut HashMap<String, Instant>, key: &str, now: Instant) {
    cache.retain(|_, seen| now.saturating_duration_since(*seen) < XIAOMI_P2P_WARM_TTL);
    cache.insert(key.to_owned(), now);
}

fn invalidate_warm_in_cache(cache: &mut HashMap<String, Instant>, key: &str) -> bool {
    cache.remove(key).is_some()
}

fn generate_warmup_ssid() -> String {
    let suffix = generate_random_ssid();
    format!("DIRECT-WU-{}", &suffix[suffix.len().saturating_sub(6)..])
}

fn sleep_cancellable(dur: Duration, cancel: &AtomicBool) -> std::result::Result<(), String> {
    let deadline = Instant::now() + dur;
    loop {
        if cancel.load(Ordering::Relaxed) {
            return Err("cancelled".into());
        }
        let now = Instant::now();
        if now >= deadline {
            return Ok(());
        }
        thread::sleep(deadline.saturating_duration_since(now).min(Duration::from_millis(100)));
    }
}

fn merge_polled_device_info(cached: &DeviceInfo, mut polled: DeviceInfo) -> DeviceInfo {
    if polled.mac.is_empty() && !cached.mac.is_empty() {
        polled.mac.clone_from(&cached.mac);
    }
    if polled.key.is_none() && cached.key.is_some() {
        polled.key.clone_from(&cached.key);
    }
    polled
}

enum Input {
    Command(Value),
    Adv {
        ble_address: u64,
        addr_type: Option<BluetoothAddressType>,
        rssi: i16,
        local_name: Option<String>,
        service_uuids: Vec<Uuid>,
        service_data_16_raw: Vec<Vec<u8>>,
    },
    Probed {
        ble_address: u64,
        addr_type: Option<BluetoothAddressType>,
        is_v2: bool,
        sighting: MtaV1Sighting,
    },
    IncomingP2p(P2pInfo),
    Quit,
}

fn read_buffer_bytes(buf: &IBuffer) -> windows::core::Result<Vec<u8>> {
    let len = buf.Length()? as usize;
    if len == 0 {
        return Ok(Vec::new());
    }
    let mut out = vec![0u8; len];
    DataReader::FromBuffer(buf)?.ReadBytes(&mut out)?;
    Ok(out)
}

fn start_watcher(tx: SyncSender<Input>) -> windows::core::Result<BluetoothLEAdvertisementWatcher> {
    let watcher = BluetoothLEAdvertisementWatcher::new()?;
    watcher.SetScanningMode(BluetoothLEScanningMode::Active)?;
    let _ = watcher.SetAllowExtendedAdvertisements(true);
    watcher.Received(&TypedEventHandler::<
        BluetoothLEAdvertisementWatcher,
        BluetoothLEAdvertisementReceivedEventArgs,
    >::new(move |_, args| {
        let Some(e) = args else {
            return Ok(());
        };
        let rssi = e.RawSignalStrengthInDBm().unwrap_or(-127);
        if rssi < MIN_RSSI {
            return Ok(());
        }
        let ble_address = e.BluetoothAddress()?;
        let addr_type = e
            .BluetoothAddressType()
            .ok()
            .filter(|at| *at != BluetoothAddressType::Unspecified);
        let adv = e.Advertisement()?;
        let local_name = adv
            .LocalName()
            .ok()
            .map(|s| s.to_string_lossy())
            .filter(|s| !s.trim().is_empty());

        let mut service_uuids = Vec::new();
        if let Ok(uuids) = adv.ServiceUuids() {
            for g in uuids {
                service_uuids.push(Uuid::from_u128(g.to_u128()));
            }
        }

        let mut service_data_16_raw = Vec::new();
        if let Ok(sections) = adv.GetSectionsByType(0x16) {
            for sec in sections {
                if let Ok(buf) = sec.Data() {
                    if let Ok(bytes) = read_buffer_bytes(&buf) {
                        if bytes.len() >= 2 {
                            service_data_16_raw.push(bytes);
                        }
                    }
                }
            }
        }

        if !service_uuids.is_empty() || !service_data_16_raw.is_empty() {
            let _ = tx.try_send(Input::Adv {
                ble_address,
                addr_type,
                rssi,
                local_name,
                service_uuids,
                service_data_16_raw,
            });
        }
        Ok(())
    }))?;
    watcher.Start()?;
    Ok(watcher)
}

/// Checks whether `ble_address` exposes a complete MTA v2 GATT service (`0x9999` with both
/// `0x9896` write and `0x9897` read characteristics). Older ColorOS devices such as OPPO R15
/// expose `0x9999` without those characteristics and must fall back to MTA v1.
/// Times out cleanly so unresponsive devices (e.g. #316) still surface as MTA v1.
fn probe_has_v2_gatt(ble_address: u64) -> bool {
    let (done_tx, done_rx) = mpsc::sync_channel(1);
    thread::spawn(move || {
        if unsafe { RoInitialize(RO_INIT_MULTITHREADED) }.is_err() {
            let _ = done_tx.send(false);
            return;
        }
        let found = (|| -> windows::core::Result<bool> {
            let dev = BluetoothLEDevice::FromBluetoothAddressAsync(ble_address)?.get()?;
            let res = dev
                .GetGattServicesForUuidWithCacheModeAsync(
                    GUID::from_u128(UUID_SVC_9999_U128),
                    BluetoothCacheMode::Uncached,
                )?
                .get()?;
            let mut is_v2 = false;
            if res.Status()? == GattCommunicationStatus::Success {
                if let Some(service) = res.Services()?.into_iter().next() {
                    let chars_res = service
                        .GetCharacteristicsWithCacheModeAsync(BluetoothCacheMode::Uncached)?
                        .get()?;
                    if chars_res.Status()? == GattCommunicationStatus::Success {
                        let write_uuid = GUID::from_u128(UUID_CHAR_9896_U128);
                        let read_uuid = GUID::from_u128(UUID_CHAR_9897_U128);
                        let mut has_write = false;
                        let mut has_read = false;
                        for ch in chars_res.Characteristics()? {
                            if let Ok(u) = ch.Uuid() {
                                if u == write_uuid {
                                    has_write = true;
                                } else if u == read_uuid {
                                    has_read = true;
                                }
                            }
                        }
                        is_v2 = has_write && has_read;
                        if !is_v2 {
                            eprintln!(
                                "mtav1: {ble_address:012x} has GATT 0x9999 without v2 chars 0x9896/0x9897, keeping as v1"
                            );
                        }
                    }
                    let _ = service.Close();
                }
            }
            let _ = dev.Close();
            Ok(is_v2)
        })()
        .unwrap_or(false);
        let _ = done_tx.send(found);
    });
    done_rx.recv_timeout(PROBE_TIMEOUT).unwrap_or(false)
}

struct PeerRecord {
    seen_at: Instant,
    ble_address: u64,
    addr_type: Option<BluetoothAddressType>,
    name: String,
    model: String,
    brand: &'static str,
    unsupported: bool,
}

fn parse_arg(args: &[String], flag: &str) -> Option<String> {
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        if arg == flag {
            if let Some(val) = iter.next().filter(|s| !s.trim().is_empty()) {
                return Some(val.trim().to_owned());
            }
        }
    }
    None
}

fn parse_device_name(args: &[String]) -> String {
    parse_arg(args, "--name").unwrap_or_else(|| {
        std::env::var("COMPUTERNAME")
            .ok()
            .map(|s| s.trim().to_owned())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "Windows".to_owned())
    })
}

fn parse_save_folder(args: &[String]) -> PathBuf {
    if let Some(dir) = parse_arg(args, "--folder") {
        return PathBuf::from(dir);
    }
    std::env::var_os("USERPROFILE")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
        .join("Downloads")
}

struct ActiveJob {
    cancel: Arc<AtomicBool>,
    answer_tx: Option<SyncSender<bool>>,
}

struct ReceiveContext {
    rx_id: String,
    p2p: P2pInfo,
    save_folder: PathBuf,
    take_all: bool,
    cancel: Arc<AtomicBool>,
    rx_busy: Arc<AtomicBool>,
    radio_gate: Arc<ServiceRadioGate>,
    jobs: Arc<Mutex<HashMap<String, ActiveJob>>>,
}

fn asked_files_payload(file_name: &str, file_count: usize) -> Vec<String> {
    let count = file_count.clamp(1, 1024);
    vec![file_name.to_owned(); count]
}

fn run_receive_job(ctx: ReceiveContext, ask_rx: mpsc::Receiver<bool>) {
    let _ = init_winrt_mta();
    eprintln!(
        "mtav1: rx incoming P2pInfo id={} ssid={} port={}",
        ctx.rx_id, ctx.p2p.ssid, ctx.p2p.port
    );
    struct BusyGuard {
        rx_id: String,
        rx_busy: Arc<AtomicBool>,
    }
    impl Drop for BusyGuard {
        fn drop(&mut self) {
            println!(
                "{}",
                json!({"event": "busy", "id": self.rx_id, "on": false})
            );
            println!(
                "{}",
                json!({"event": "radio_need", "id": self.rx_id, "on": false})
            );
            self.rx_busy.store(false, Ordering::Release);
        }
    }
    println!(
        "{}",
        json!({"event": "busy", "id": ctx.rx_id, "on": true})
    );
    println!(
        "{}",
        json!({"event": "radio_need", "id": ctx.rx_id, "on": true})
    );
    let _busy = BusyGuard {
        rx_id: ctx.rx_id.clone(),
        rx_busy: Arc::clone(&ctx.rx_busy),
    };

    match ctx
        .radio_gate
        .wait_until_windows_owns_wifi(&ctx.cancel, Duration::from_secs(15))
    {
        Ok(true) => {
            let _ = wait_for_wifi_adapter_present(&ctx.cancel, Duration::from_secs(8));
            if ctx.cancel.load(Ordering::Relaxed) {
                ctx.jobs.lock().unwrap().remove(&ctx.rx_id);
                return;
            }
            thread::sleep(Duration::from_millis(500));
        }
        Ok(false) => {}
        Err(e) => {
            println!(
                "{}",
                json!({"event": "lost", "id": ctx.rx_id, "reason": e})
            );
            ctx.jobs.lock().unwrap().remove(&ctx.rx_id);
            return;
        }
    }

    let sta = match WifiStaSession::connect(&ctx.p2p.ssid, &ctx.p2p.psk, &ctx.cancel) {
        Ok(s) => s,
        Err(e) => {
            println!(
                "{}",
                json!({"event": "lost", "id": ctx.rx_id, "reason": e})
            );
            ctx.jobs.lock().unwrap().remove(&ctx.rx_id);
            return;
        }
    };

    let host = sta.gateway_ip.to_string();
    eprintln!("mtav1: rx sta ready id={} gw={host} port={}", ctx.rx_id, ctx.p2p.port);
    let ask_id = ctx.rx_id.clone();
    let folder_str = ctx.save_folder.to_string_lossy().into_owned();
    let take_all = ctx.take_all;
    let jobs_for_ask = Arc::clone(&ctx.jobs);
    let cancel_for_ask = Arc::clone(&ctx.cancel);
    let prog_id = ctx.rx_id.clone();

    let res = receive_from_peer(
        &host,
        ctx.p2p.port,
        &ctx.save_folder,
        &ctx.cancel,
        |offer| {
            let waits = !take_all;
            println!(
                "{}",
                json!({
                    "event": "asked",
                    "id": ask_id,
                    "sender": offer.sender_name,
                    "model": "MTA v1",
                    "name": offer.file_name,
                    "count": offer.file_count,
                    "files": asked_files_payload(&offer.file_name, offer.file_count),
                    "total": offer.total_bytes,
                    "waits": waits
                })
            );
            if take_all {
                return true;
            }
            loop {
                if cancel_for_ask.load(Ordering::Relaxed) {
                    return false;
                }
                match ask_rx.recv_timeout(Duration::from_millis(200)) {
                    Ok(decision) => return decision,
                    Err(mpsc::RecvTimeoutError::Timeout) => continue,
                    Err(mpsc::RecvTimeoutError::Disconnected) => return false,
                }
            }
        },
        |done, total| {
            println!(
                "{}",
                json!({"event": "incoming", "id": prog_id, "done": done, "total": total})
            );
        },
    );

    drop(sta);
    let _ = jobs_for_ask.lock().unwrap().remove(&ctx.rx_id);

    match res {
        Ok(ReceiveOutcome::Stored(names)) => {
            eprintln!("mtav1: rx outcome id={} stored={names:?}", ctx.rx_id);
            println!(
                "{}",
                json!({"event": "stored", "id": ctx.rx_id, "names": names, "folder": folder_str})
            );
        }
        Ok(ReceiveOutcome::Declined) => {
            eprintln!("mtav1: rx outcome id={} declined", ctx.rx_id);
            println!(
                "{}",
                json!({"event": "answered", "id": ctx.rx_id, "how": "declined"})
            );
        }
        Err(reason) => {
            eprintln!("mtav1: rx outcome id={} lost={reason}", ctx.rx_id);
            println!(
                "{}",
                json!({"event": "lost", "id": ctx.rx_id, "reason": reason})
            );
        }
    }
}

fn send_event(id: &str, state: &str, extra: Value) {
    let mut obj = serde_json::Map::new();
    obj.insert("event".into(), json!("send"));
    obj.insert("id".into(), json!(id));
    obj.insert("state".into(), json!(state));
    if let Value::Object(map) = extra {
        for (k, v) in map {
            obj.insert(k, v);
        }
    }
    println!("{}", Value::Object(obj));
}

fn init_winrt_mta() -> std::result::Result<(), String> {
    unsafe { RoInitialize(RO_INIT_MULTITHREADED) }.or_else(|e| {
        if e.code().0 == 0x0000_0001u32 as i32 {
            Ok(())
        } else {
            Err(format!("WinRT initialization failed: {e}"))
        }
    })
}

fn open_ble_device(
    ble_address: u64,
    addr_type: Option<BluetoothAddressType>,
) -> std::result::Result<BluetoothLEDevice, String> {
    if let Some(at) = addr_type.filter(|at| *at != BluetoothAddressType::Unspecified) {
        if let Ok(dev) =
            BluetoothLEDevice::FromBluetoothAddressWithBluetoothAddressTypeAsync(ble_address, at)
                .and_then(|op| op.get())
        {
            return Ok(dev);
        }
    }
    BluetoothLEDevice::FromBluetoothAddressAsync(ble_address)
        .map_err(|e| format!("FromBluetoothAddressAsync: {e}"))?
        .get()
        .map_err(|e| format!("connect BLE device: {e}"))
}

fn discover_0x9955_service(
    dev: &BluetoothLEDevice,
) -> std::result::Result<GattDeviceService, String> {
    let target = GUID::from_u128(UUID_SVC_9955_U128);
    let mut last_status = None;
    for attempt in 1..=3u8 {
        let svc_res = dev
            .GetGattServicesForUuidWithCacheModeAsync(target, BluetoothCacheMode::Uncached)
            .map_err(|e| format!("GetGattServicesForUuidWithCacheModeAsync: {e}"))?
            .get()
            .map_err(|e| format!("discover GATT 0x9955: {e}"))?;
        let status = svc_res.Status().ok();
        let count = svc_res.Services().ok().and_then(|s| s.Size().ok()).unwrap_or(0);
        last_status = status;
        eprintln!("mtav1: gatt 0x9955 lookup attempt={attempt} status={status:?} count={count}");
        if status == Some(GattCommunicationStatus::Success) && count > 0 {
            return svc_res
                .Services()
                .map_err(|e| format!("Services(): {e}"))?
                .GetAt(0)
                .map_err(|e| format!("GetAt(0): {e}"));
        }
        if attempt < 3 {
            thread::sleep(Duration::from_millis(300));
        }
    }

    let full_res = dev
        .GetGattServicesWithCacheModeAsync(BluetoothCacheMode::Uncached)
        .map_err(|e| format!("GetGattServicesWithCacheModeAsync: {e}"))?
        .get()
        .map_err(|e| format!("full GATT discovery: {e}"))?;
    let full_status = full_res.Status().ok();
    let mut matched = None;
    let mut total = 0u32;
    if full_status == Some(GattCommunicationStatus::Success) {
        if let Ok(svcs) = full_res.Services() {
            total = svcs.Size().unwrap_or(0);
            for i in 0..total {
                if let Ok(svc) = svcs.GetAt(i) {
                    if matched.is_none() && svc.Uuid().ok() == Some(target) {
                        matched = Some(svc);
                    } else {
                        let _ = svc.Close();
                    }
                }
            }
        }
    }
    eprintln!("mtav1: gatt full discovery status={full_status:?} count={total} found_9955={}", matched.is_some());
    matched.ok_or_else(|| {
        format!("GATT 0x9955 service not available (uuid_status={last_status:?}, full_status={full_status:?})")
    })
}

fn resolve_characteristic(
    service: &GattDeviceService,
    uuid_u128: u128,
    label: &str,
) -> std::result::Result<GattCharacteristic, String> {
    let res = service
        .GetCharacteristicsForUuidWithCacheModeAsync(
            GUID::from_u128(uuid_u128),
            BluetoothCacheMode::Uncached,
        )
        .map_err(|e| format!("{label} lookup: {e}"))?
        .get()
        .map_err(|e| format!("{label} get: {e}"))?;
    let status = res.Status().ok();
    if status != Some(GattCommunicationStatus::Success) {
        return Err(format!("{label} lookup failed: {status:?}"));
    }
    let chars = res
        .Characteristics()
        .map_err(|e| format!("{label} list: {e}"))?;
    if chars.Size().unwrap_or(0) == 0 {
        return Err(format!("{label} characteristic missing"));
    }
    chars
        .GetAt(0)
        .map_err(|e| format!("{label} GetAt(0): {e}"))
}

fn read_device_info_from_char(
    status_char: &GattCharacteristic,
) -> std::result::Result<DeviceInfo, String> {
    let read_res = status_char
        .ReadValueWithCacheModeAsync(BluetoothCacheMode::Uncached)
        .map_err(|e| format!("CHAR_STATUS read: {e}"))?
        .get()
        .map_err(|e| format!("CHAR_STATUS read get: {e}"))?;
    if read_res.Status().ok() != Some(GattCommunicationStatus::Success) {
        return Err(format!("CHAR_STATUS read failed: {:?}", read_res.Status()));
    }
    let buf = read_res.Value().map_err(|e| format!("Value(): {e}"))?;
    let raw = read_buffer_bytes(&buf).map_err(|e| format!("read buffer: {e}"))?;
    serde_json::from_slice(&raw).map_err(|e| format!("parse DeviceInfo: {e}"))
}

fn build_p2p_payload(
    peer_info: &DeviceInfo,
    sender_id: &str,
    ssid: &str,
    psk: &str,
    local_mac: &str,
    port: u16,
) -> std::result::Result<(Vec<u8>, bool), String> {
    let negotiated = match peer_info.key.as_deref() {
        Some(pk) if !pk.trim().is_empty() => Some(BleSecurity::new_compatible_with_peer(pk)?),
        _ => None,
    };
    let compat = peer_info.cat_share.map(|_| CATSHARE_COMPAT_VERSION);
    let p2p_info = match &negotiated {
        Some((sec, cipher)) => P2pInfo {
            id: Some(sender_id.to_owned()),
            ssid: cipher.encrypt(ssid),
            psk: cipher.encrypt(psk),
            mac: cipher.encrypt(local_mac),
            port,
            frequency: None,
            freq: None,
            key: Some(sec.encoded_public_key()),
            cat_share: compat,
        },
        None => P2pInfo {
            id: Some(sender_id.to_owned()),
            ssid: ssid.to_owned(),
            psk: psk.to_owned(),
            mac: local_mac.to_owned(),
            port,
            frequency: None,
            freq: None,
            key: None,
            cat_share: compat,
        },
    };
    let p2p_bytes =
        serde_json::to_vec(&p2p_info).map_err(|e| format!("serialize P2pInfo: {e}"))?;
    Ok((p2p_bytes, negotiated.is_some()))
}

fn write_p2p_to_char(
    p2p_char: &GattCharacteristic,
    p2p_bytes: &[u8],
) -> std::result::Result<(), String> {
    let writer = DataWriter::new().map_err(|e| format!("DataWriter: {e}"))?;
    writer
        .WriteBytes(p2p_bytes)
        .map_err(|e| format!("WriteBytes: {e}"))?;
    let write_buf = writer
        .DetachBuffer()
        .map_err(|e| format!("DetachBuffer: {e}"))?;
    let write_res = p2p_char
        .WriteValueWithResultAndOptionAsync(&write_buf, GattWriteOption::WriteWithResponse)
        .map_err(|e| format!("CHAR_P2P write: {e}"))?
        .get()
        .map_err(|e| format!("CHAR_P2P write get: {e}"))?;
    let write_status = write_res
        .Status()
        .map_err(|e| format!("GattWriteResult::Status: {e}"))?;
    if write_status != GattCommunicationStatus::Success {
        return Err(format!("CHAR_P2P write rejected: {write_status:?}"));
    }
    Ok(())
}

struct OpenGattHandles {
    ble_address: u64,
    addr_type: Option<BluetoothAddressType>,
    device: BluetoothLEDevice,
    session: Option<GattSession>,
    service: GattDeviceService,
    status_char: GattCharacteristic,
    p2p_char: GattCharacteristic,
    peer_info: DeviceInfo,
}

impl OpenGattHandles {
    fn connect(
        ble_address: u64,
        addr_type: Option<BluetoothAddressType>,
    ) -> std::result::Result<Self, String> {
        let device = open_ble_device(ble_address, addr_type)?;
        let session = device
            .BluetoothDeviceId()
            .and_then(|id| GattSession::FromDeviceIdAsync(&id))
            .and_then(|op| op.get())
            .ok();
        if let Some(ref s) = session {
            let _ = s.SetMaintainConnection(true);
        }

        let service = match discover_0x9955_service(&device) {
            Ok(s) => s,
            Err(e) => {
                if let Some(s) = session {
                    let _ = s.Close();
                }
                let _ = device.Close();
                return Err(e);
            }
        };

        let init_res = (|| -> std::result::Result<_, String> {
            let status_char = resolve_characteristic(&service, UUID_CHAR_9954_U128, "CHAR_STATUS")?;
            let p2p_char = resolve_characteristic(&service, CHAR_P2P_UUID.as_u128(), "CHAR_P2P")?;
            let peer_info = read_device_info_from_char(&status_char)?;
            if let Some(ref s) = session {
                if s.MaxPduSize().unwrap_or(23) <= 23 {
                    let mtu_deadline = Instant::now() + Duration::from_millis(400);
                    while s.MaxPduSize().unwrap_or(23) <= 23 && Instant::now() < mtu_deadline {
                        thread::sleep(Duration::from_millis(50));
                    }
                }
            }
            Ok((status_char, p2p_char, peer_info))
        })();

        let (status_char, p2p_char, peer_info) = match init_res {
            Ok(v) => v,
            Err(e) => {
                if let Some(s) = session {
                    let _ = s.Close();
                }
                let _ = service.Close();
                let _ = device.Close();
                return Err(e);
            }
        };

        let pdu = session.as_ref().and_then(|s| s.MaxPduSize().ok());
        eprintln!(
            "mtav1: gatt DeviceInfo state={} has_key={} cat_share={:?} mac={} pdu={pdu:?}",
            peer_info.state,
            peer_info.key.is_some(),
            peer_info.cat_share,
            peer_info.mac
        );
        eprintln!("mtav1: gatt persistent session opened ble={ble_address:012x} pdu={pdu:?}");

        Ok(Self {
            ble_address,
            addr_type,
            device,
            session,
            service,
            status_char,
            p2p_char,
            peer_info,
        })
    }

    fn reconnect(&mut self) -> std::result::Result<(), String> {
        if let Some(s) = self.session.take() {
            let _ = s.Close();
        }
        let _ = self.service.Close();
        let _ = self.device.Close();
        *self = Self::connect(self.ble_address, self.addr_type)?;
        Ok(())
    }

    fn write_p2p(
        &self,
        sender_id: &str,
        ssid: &str,
        psk: &str,
        local_mac: &str,
        port: u16,
    ) -> std::result::Result<(), String> {
        let pdu = self.session.as_ref().and_then(|s| s.MaxPduSize().ok());
        let (p2p_bytes, encrypted) =
            build_p2p_payload(&self.peer_info, sender_id, ssid, psk, local_mac, port)?;
        eprintln!(
            "mtav1: gatt writing CHAR_P2P ssid_len={} psk_len={} mac={} port={} bytes={} encrypted={} pdu={pdu:?}",
            ssid.len(),
            psk.len(),
            local_mac,
            port,
            p2p_bytes.len(),
            encrypted
        );
        write_p2p_to_char(&self.p2p_char, &p2p_bytes)
    }
}

impl Drop for OpenGattHandles {
    fn drop(&mut self) {
        if let Some(s) = self.session.take() {
            let _ = s.Close();
        }
        let _ = self.service.Close();
        let _ = self.device.Close();
    }
}

enum GattSessionCmd {
    ReadDeviceInfo {
        reply: mpsc::SyncSender<std::result::Result<DeviceInfo, String>>,
    },
    WriteP2p {
        sender_id: String,
        ssid: String,
        psk: String,
        local_mac: String,
        port: u16,
        grace: Duration,
        reply: mpsc::SyncSender<std::result::Result<(), String>>,
    },
}

struct PendingGattSession {
    open_rx: mpsc::Receiver<std::result::Result<(), String>>,
    cmd_tx: mpsc::Sender<GattSessionCmd>,
}

impl PendingGattSession {
    fn wait(self, cancel: &AtomicBool) -> std::result::Result<MtaGattSession, String> {
        loop {
            if cancel.load(Ordering::Relaxed) {
                drop(self.cmd_tx);
                return Err("cancelled".into());
            }
            match self.open_rx.recv_timeout(Duration::from_millis(100)) {
                Ok(Ok(())) => {
                    return Ok(MtaGattSession {
                        cmd_tx: Some(self.cmd_tx),
                    });
                }
                Ok(Err(e)) => return Err(e),
                Err(mpsc::RecvTimeoutError::Timeout) => continue,
                Err(mpsc::RecvTimeoutError::Disconnected) => {
                    return Err("GATT session thread exited unexpectedly".into());
                }
            }
        }
    }
}

struct MtaGattSession {
    cmd_tx: Option<mpsc::Sender<GattSessionCmd>>,
}

impl Drop for MtaGattSession {
    fn drop(&mut self) {
        drop(self.cmd_tx.take());
    }
}

impl MtaGattSession {
    fn spawn_open(ble_address: u64, addr_type: Option<BluetoothAddressType>) -> PendingGattSession {
        let (open_tx, open_rx) = mpsc::sync_channel(1);
        let (cmd_tx, cmd_rx) = mpsc::channel::<GattSessionCmd>();
        thread::Builder::new()
            .name("mtav1-gatt".to_owned())
            .spawn(move || {
                if let Err(e) = init_winrt_mta() {
                    let _ = open_tx.send(Err(e));
                    return;
                }
                let mut handles = match OpenGattHandles::connect(ble_address, addr_type) {
                    Ok(h) => {
                        let _ = open_tx.send(Ok(()));
                        h
                    }
                    Err(e) => {
                        let _ = open_tx.send(Err(e));
                        return;
                    }
                };
                while let Ok(cmd) = cmd_rx.recv() {
                    match cmd {
                        GattSessionCmd::ReadDeviceInfo { reply } => {
                            let res = match read_device_info_from_char(&handles.status_char) {
                                Ok(info) => {
                                    let merged = merge_polled_device_info(&handles.peer_info, info);
                                    handles.peer_info = merged.clone();
                                    Ok(merged)
                                }
                                Err(err) => {
                                    eprintln!(
                                        "mtav1: gatt in-place CHAR_STATUS read failed ({err}); reconnecting once"
                                    );
                                    handles.reconnect().map(|()| handles.peer_info.clone())
                                }
                            };
                            let _ = reply.send(res);
                        }
                        GattSessionCmd::WriteP2p {
                            sender_id,
                            ssid,
                            psk,
                            local_mac,
                            port,
                            grace,
                            reply,
                        } => {
                            let res = match handles.write_p2p(
                                &sender_id,
                                &ssid,
                                &psk,
                                &local_mac,
                                port,
                            ) {
                                Ok(()) => Ok(()),
                                Err(err) => {
                                    eprintln!(
                                        "mtav1: gatt in-place CHAR_P2P write failed ({err}); reconnecting once"
                                    );
                                    handles.reconnect().and_then(|()| {
                                        handles.write_p2p(
                                            &sender_id,
                                            &ssid,
                                            &psk,
                                            &local_mac,
                                            port,
                                        )
                                    })
                                }
                            };
                            if res.is_ok() && !grace.is_zero() {
                                thread::sleep(grace);
                            }
                            let _ = reply.send(res);
                        }
                    }
                }
            })
            .expect("spawn mtav1-gatt thread");
        PendingGattSession { open_rx, cmd_tx }
    }

    fn read_device_info(&self) -> std::result::Result<DeviceInfo, String> {
        let tx = self
            .cmd_tx
            .as_ref()
            .ok_or_else(|| "GATT session closed".to_owned())?;
        let (reply_tx, reply_rx) = mpsc::sync_channel(1);
        tx.send(GattSessionCmd::ReadDeviceInfo { reply: reply_tx })
            .map_err(|_| "GATT session thread disconnected".to_owned())?;
        reply_rx
            .recv()
            .map_err(|_| "GATT CHAR_STATUS read response lost".to_owned())?
    }

    fn write_p2p_credentials(
        &self,
        sender_id: &str,
        ssid: &str,
        psk: &str,
        local_mac: &str,
        port: u16,
        grace: Duration,
    ) -> std::result::Result<(), String> {
        let tx = self
            .cmd_tx
            .as_ref()
            .ok_or_else(|| "GATT session closed".to_owned())?;
        let (reply_tx, reply_rx) = mpsc::sync_channel(1);
        tx.send(GattSessionCmd::WriteP2p {
            sender_id: sender_id.to_owned(),
            ssid: ssid.to_owned(),
            psk: psk.to_owned(),
            local_mac: local_mac.to_owned(),
            port,
            grace,
            reply: reply_tx,
        })
        .map_err(|_| "GATT session thread disconnected".to_owned())?;
        reply_rx
            .recv()
            .map_err(|_| "GATT CHAR_P2P write response lost".to_owned())?
    }
}

fn run_xiaomi_p2p_warmup(
    gatt_session: &MtaGattSession,
    cache_key: &str,
    local_mac: &str,
    server_port: u16,
    cancel: &AtomicBool,
) -> std::result::Result<(), String> {
    let warmup_ssid = generate_warmup_ssid();
    let warmup_psk = generate_random_psk();
    let warmup_sender_id = generate_sender_id();
    eprintln!(
        "mtav1: xiaomi stage1 warmup ssid={warmup_ssid} mac={local_mac} port={server_port}"
    );
    gatt_session.write_p2p_credentials(
        &warmup_sender_id,
        &warmup_ssid,
        &warmup_psk,
        local_mac,
        server_port,
        Duration::ZERO,
    )?;

    sleep_cancellable(XIAOMI_WARMUP_WAIT, cancel)?;

    let poll_deadline = Instant::now() + XIAOMI_WARMUP_POLL_TIMEOUT;
    let mut idle_confirmed = false;
    while Instant::now() < poll_deadline {
        if cancel.load(Ordering::Relaxed) {
            return Err("cancelled".into());
        }
        match gatt_session.read_device_info() {
            Ok(info) if info.state == 0 => {
                eprintln!(
                    "mtav1: xiaomi stage1 warmup settled (DeviceInfo.state=0 IDLE)"
                );
                idle_confirmed = true;
                break;
            }
            Ok(info) => {
                eprintln!(
                    "mtav1: xiaomi stage1 warmup peer still busy state={}",
                    info.state
                );
            }
            Err(err) => {
                eprintln!("mtav1: xiaomi stage1 DeviceInfo poll failed ({err}); retrying");
            }
        }
        let remaining = poll_deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            break;
        }
        sleep_cancellable(remaining.min(XIAOMI_WARMUP_POLL_INTERVAL), cancel)?;
    }
    if !idle_confirmed {
        sleep_cancellable(Duration::from_millis(500), cancel)?;
    }

    if let Ok(mut cache) = xiaomi_warm_cache().lock() {
        record_warm_in_cache(&mut cache, cache_key, Instant::now());
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn run_send_job(
    id: String,
    ble_address: u64,
    addr_type: Option<BluetoothAddressType>,
    peer_name: String,
    is_xiaomi: bool,
    device_name: String,
    paths: Vec<PathBuf>,
    cancel: Arc<AtomicBool>,
    radio_gate: Arc<ServiceRadioGate>,
) -> SendOutcome {
    struct SendBusyGuard {
        id: String,
    }
    impl Drop for SendBusyGuard {
        fn drop(&mut self) {
            println!("{}", json!({"event": "busy", "id": self.id, "on": false}));
        }
    }
    println!("{}", json!({"event": "busy", "id": id, "on": true}));
    let _busy = SendBusyGuard { id: id.clone() };

    if let Err(e) = init_winrt_mta() {
        return SendOutcome::Failed(e);
    }

    if cancel.load(Ordering::Relaxed) {
        return SendOutcome::Cancelled;
    }

    // Open persistent BLE GATT 0x9955 immediately (before hand-back / ZIP / P2pMacAutoGo)
    // so Intel AX200 connects cleanly without 2.4 GHz WFD Intensive listen contention.
    let pending_gatt = MtaGattSession::spawn_open(ble_address, addr_type);

    let handback_waited = match radio_gate.wait_until_windows_owns_wifi(&cancel, Duration::from_secs(15)) {
        Ok(w) => w,
        Err(e) if e == "cancelled" => return SendOutcome::Cancelled,
        Err(e) => return SendOutcome::Failed(e),
    };

    let prepared = match prepare_zip(&paths, &cancel) {
        Ok(p) => p,
        Err(e) if e == "cancelled" => return SendOutcome::Cancelled,
        Err(e) => return SendOutcome::Failed(e),
    };
    let total_size = prepared.zip_len.max(1);

    if cancel.load(Ordering::Relaxed) {
        return SendOutcome::Cancelled;
    }
    if handback_waited {
        let _ = wait_for_wifi_adapter_present(&cancel, Duration::from_secs(8));
        if cancel.load(Ordering::Relaxed) {
            return SendOutcome::Cancelled;
        }
        thread::sleep(Duration::from_millis(500));
    }
    wait_for_wfd_adapters_down(Duration::from_secs(2));

    let gatt_session = match pending_gatt.wait(&cancel) {
        Ok(s) => s,
        Err(e) if e == "cancelled" => return SendOutcome::Cancelled,
        Err(e) => return SendOutcome::Failed(e),
    };

    let before = list_wifi_adapters();
    let req_ssid = generate_random_ssid();
    let req_psk = generate_random_psk();
    let retry_window = if handback_waited {
        Duration::from_secs(10)
    } else {
        Duration::from_secs(3)
    };
    let ap = match WifiDirectAp::start_with_retry(&req_ssid, &req_psk, &cancel, retry_window) {
        Ok(ap) => ap,
        Err(e) if e == "cancelled" => return SendOutcome::Cancelled,
        Err(e) => return SendOutcome::Failed(e),
    };
    let adapter = wait_for_active_adapter_diff(&before, Duration::from_secs(5));
    let local_mac = adapter
        .p2p_device_mac
        .clone()
        .or_else(|| adapter.p2p_mac.clone())
        .unwrap_or_else(|| "02:00:00:00:00:00".to_owned());

    let sender_id = generate_sender_id();
    let progress_id = id.clone();
    let Some(go_index) = adapter.if_index else {
        return SendOutcome::Failed("Wi-Fi Direct interface unavailable".into());
    };
    let server = match SenderServer::start(
        device_name,
        sender_id.clone(),
        prepared,
        &adapter.ipv4_addrs,
        Arc::new(move |local| super::wfd::is_go_address(&list_wifi_adapters(), go_index, local)),
        Arc::clone(&cancel),
        Arc::new(move |done, total| {
            send_event(
                &progress_id,
                "sending",
                json!({"done": done, "total": total}),
            );
        }),
    ) {
        Ok(s) => s,
        Err(e) => return SendOutcome::Failed(e),
    };
    eprintln!(
        "mtav1: wfd ready p2p_device_mac={:?} p2p_mac={:?} chosen_mac={} ips={:?} port={}",
        adapter.p2p_device_mac, adapter.p2p_mac, local_mac, adapter.ipv4_addrs, server.port
    );

    if cancel.load(Ordering::Relaxed) {
        return SendOutcome::Cancelled;
    }

    let cache_key = xiaomi_warmup_cache_key(&peer_name, ble_address);
    if is_xiaomi && ap.ssid.is_empty() {
        let is_warm = xiaomi_warm_cache()
            .lock()
            .is_ok_and(|cache| is_warm_in_cache(&cache, &cache_key, Instant::now()));
        if !is_warm {
            if let Err(e) =
                run_xiaomi_p2p_warmup(&gatt_session, &cache_key, &local_mac, server.port, &cancel)
            {
                return if e == "cancelled" {
                    SendOutcome::Cancelled
                } else {
                    SendOutcome::Failed(e)
                };
            }
        }
    }

    if let Err(e) = gatt_session.write_p2p_credentials(
        &sender_id,
        &ap.ssid,
        &ap.psk,
        &local_mac,
        server.port,
        STAGE2_GATT_GRACE,
    ) {
        return SendOutcome::Failed(e);
    }
    drop(gatt_session);

    send_event(&id, "asking", json!({"total": total_size}));
    let outcome = server.wait_outcome(&cancel, Duration::from_secs(120));
    if is_xiaomi {
        match outcome {
            SendOutcome::Done => {
                if let Ok(mut cache) = xiaomi_warm_cache().lock() {
                    record_warm_in_cache(&mut cache, &cache_key, Instant::now());
                }
            }
            SendOutcome::Failed(ref msg) if msg.contains("timed out") => {
                if let Ok(mut cache) = xiaomi_warm_cache().lock() {
                    invalidate_warm_in_cache(&mut cache, &cache_key);
                }
            }
            _ => {}
        }
    }
    outcome
}

fn emit_peer(
    peers: &mut HashMap<String, PeerRecord>,
    sighting: &MtaV1Sighting,
    addr_type: Option<BluetoothAddressType>,
    concurrent: bool,
) {
    let should_emit = match peers.get_mut(&sighting.peer_id) {
        None => {
            peers.insert(
                sighting.peer_id.clone(),
                PeerRecord {
                    seen_at: sighting.seen_at,
                    ble_address: sighting.ble_address,
                    addr_type,
                    name: sighting.name.clone(),
                    model: sighting.model.clone(),
                    brand: sighting.brand,
                    unsupported: concurrent,
                },
            );
            true
        }
        Some(existing) => {
            existing.seen_at = sighting.seen_at;
            existing.ble_address = sighting.ble_address;
            if addr_type.is_some() {
                existing.addr_type = addr_type;
            }
            let changed = existing.unsupported != concurrent
                || existing.name != sighting.name
                || existing.model != sighting.model;
            existing.unsupported = concurrent;
            existing.name = sighting.name.clone();
            existing.model = sighting.model.clone();
            existing.brand = sighting.brand;
            changed
        }
    };
    if should_emit {
        println!(
            "{}",
            json!({
                "event": "peer",
                "id": sighting.peer_id,
                "name": sighting.name,
                "model": sighting.model,
                "unsupported": concurrent
            })
        );
    }
}

fn reemit_peers_for_mode(peers: &mut HashMap<String, PeerRecord>, concurrent: bool) {
    for (id, rec) in peers.iter_mut() {
        if rec.unsupported != concurrent {
            rec.unsupported = concurrent;
            println!(
                "{}",
                json!({
                    "event": "peer",
                    "id": id,
                    "name": rec.name,
                    "model": rec.model,
                    "unsupported": concurrent
                })
            );
        }
    }
}

pub fn run_with_args(args: &[String]) -> Result<()> {
    unsafe { RoInitialize(RO_INIT_MULTITHREADED)? };
    let _opts = nekodrop_plugin_sdk::PluginLaunchOptions::parse(args);

    let (tx, rx) = mpsc::sync_channel(512);
    let input = tx.clone();
    thread::spawn(move || {
        for line in io::stdin()
            .lock()
            .lines()
            .map_while(std::result::Result::ok)
        {
            if let Ok(v) = serde_json::from_str::<Value>(&line) {
                if input.send(Input::Command(v)).is_err() {
                    return;
                }
            }
        }
        let _ = input.send(Input::Quit);
    });

    let mut device_name = parse_device_name(args);
    let save_folder = parse_save_folder(args);
    let radio_gate = Arc::new(ServiceRadioGate::new());
    let mut discoverable = false;
    let mut take_all = false;
    let mut watcher: Option<BluetoothLEAdvertisementWatcher> = None;
    let mut peripheral: Option<BlePeripheral> = None;
    let mut acc = MtaV1Accumulator::new();
    let mut peers = HashMap::<String, PeerRecord>::new();
    let mut v2_addrs = HashMap::<u64, Instant>::new();
    let mut v1_verified = HashMap::<u64, Instant>::new();
    let mut probing = HashSet::<u64>::new();
    let active_jobs: Arc<Mutex<HashMap<String, ActiveJob>>> =
        Arc::new(Mutex::new(HashMap::new()));
    let rx_busy = Arc::new(AtomicBool::new(false));
    let (p2p_tx, p2p_rx) = mpsc::sync_channel::<P2pInfo>(16);
    let tx_p2p_bridge = tx.clone();
    thread::spawn(move || {
        while let Ok(info) = p2p_rx.recv() {
            if tx_p2p_bridge.send(Input::IncomingP2p(info)).is_err() {
                break;
            }
        }
    });
    let (mut looking, mut paused) = (false, false);
    let mut retry = Instant::now();
    let mut periph_retry = Instant::now();

    loop {
        let now = Instant::now();
        if (!looking || paused) && watcher.is_some() {
            let _ = watcher.take().unwrap().Stop();
            acc.clear();
            for (id, _) in peers.drain() {
                println!("{}", json!({"event":"peer_gone","id":id}));
            }
        }

        if looking && !paused && watcher.is_none() && now >= retry {
            match start_watcher(tx.clone()) {
                Ok(w) => watcher = Some(w),
                Err(e) => {
                    eprintln!("MTA v1 scan: {e}");
                    retry = now + Duration::from_secs(4);
                }
            }
        }

        let want_peripheral = discoverable && !paused && !radio_gate.is_concurrent();
        if want_peripheral
            && peripheral.as_ref().is_some_and(BlePeripheral::needs_restart)
            && now >= periph_retry
        {
            eprintln!("mtav1: BLE peripheral provider aborted; restarting");
            peripheral = None;
            periph_retry = now + Duration::from_secs(2);
        }
        if !want_peripheral && peripheral.is_some() {
            peripheral = None;
        } else if want_peripheral && peripheral.is_none() && now >= periph_retry {
            let local_mac = list_wifi_adapters()
                .into_iter()
                .find_map(|a| a.mac)
                .unwrap_or_else(|| "02:00:00:00:00:00".to_owned());
            match BlePeripheral::start(&device_name, &local_mac, Arc::clone(&rx_busy), p2p_tx.clone())
            {
                Ok(p) => peripheral = Some(p),
                Err(e) => {
                    eprintln!("MTA v1 peripheral: {e}");
                    periph_retry = now + Duration::from_secs(5);
                }
            }
        }

        v2_addrs.retain(|_, at| now.saturating_duration_since(*at) <= V2_CACHE_TTL);
        v1_verified.retain(|_, at| now.saturating_duration_since(*at) <= V1_CACHE_TTL);
        peers.retain(|id, rec| {
            let keep = now.saturating_duration_since(rec.seen_at) <= PEER_TTL;
            if !keep {
                println!("{}", json!({"event":"peer_gone","id":id}));
            }
            keep
        });

        match rx.recv_timeout(Duration::from_secs(1)) {
            Err(mpsc::RecvTimeoutError::Timeout) => continue,
            Err(_) | Ok(Input::Quit) => break,
            Ok(Input::Adv {
                ble_address,
                addr_type,
                rssi,
                local_name,
                service_uuids,
                service_data_16_raw,
            }) if watcher.is_some() => {
                let parsed_sd: Vec<(u16, &[u8])> = service_data_16_raw
                    .iter()
                    .filter_map(|s| parse_service_data_16(s))
                    .collect();

                if is_v2_adv_service_data(&parsed_sd) {
                    v2_addrs.insert(ble_address, now);
                    v1_verified.remove(&ble_address);
                    continue;
                }

                let frame = RawBleFrame {
                    ble_address,
                    rssi,
                    local_name: local_name.as_deref(),
                    service_uuids: &service_uuids,
                    service_data_16: &parsed_sd,
                };
                let Some(sighting) = acc.ingest(&frame, now) else {
                    continue;
                };

                if v2_addrs.contains_key(&ble_address) {
                    continue;
                }

                if v1_verified.contains_key(&ble_address) {
                    emit_peer(&mut peers, &sighting, addr_type, radio_gate.is_concurrent());
                    continue;
                }

                if probing.contains(&ble_address) || probing.len() >= MAX_CONCURRENT_PROBES {
                    continue;
                }
                probing.insert(ble_address);
                let tx_probe = tx.clone();
                thread::spawn(move || {
                    let is_v2 = probe_has_v2_gatt(ble_address);
                    let _ = tx_probe.send(Input::Probed {
                        ble_address,
                        addr_type,
                        is_v2,
                        sighting,
                    });
                });
            }
            Ok(Input::Probed {
                ble_address,
                addr_type,
                is_v2,
                mut sighting,
            }) => {
                probing.remove(&ble_address);
                let at = Instant::now();
                sighting.seen_at = at;
                if is_v2 {
                    eprintln!(
                        "mtav1: {} exposes GATT 0x9999 with v2 chars (MTA v2), skipping duplicate v1 peer",
                        sighting.peer_id
                    );
                    v2_addrs.insert(ble_address, at);
                    v1_verified.remove(&ble_address);
                } else {
                    v1_verified.insert(ble_address, at);
                    if watcher.is_some() {
                        emit_peer(&mut peers, &sighting, addr_type, radio_gate.is_concurrent());
                    }
                }
            }
            Ok(Input::IncomingP2p(p2p)) => {
                if radio_gate.is_concurrent() {
                    eprintln!("mtav1: ignoring incoming P2pInfo in Concurrent mode");
                    continue;
                }
                if rx_busy.swap(true, Ordering::AcqRel) {
                    eprintln!("mtav1: receiver busy, ignoring overlapping P2pInfo");
                    continue;
                }
                let rx_id = format!("mv1r:{}", Uuid::new_v4().simple());
                let cancel = Arc::new(AtomicBool::new(false));
                let (ask_tx, ask_rx) = mpsc::sync_channel(1);
                active_jobs.lock().unwrap().insert(
                    rx_id.clone(),
                    ActiveJob {
                        cancel: Arc::clone(&cancel),
                        answer_tx: Some(ask_tx),
                    },
                );
                let ctx = ReceiveContext {
                    rx_id,
                    p2p,
                    save_folder: save_folder.clone(),
                    take_all,
                    cancel,
                    rx_busy: Arc::clone(&rx_busy),
                    radio_gate: Arc::clone(&radio_gate),
                    jobs: Arc::clone(&active_jobs),
                };
                thread::spawn(move || run_receive_job(ctx, ask_rx));
            }
            Ok(Input::Command(v)) => {
                let id = v["id"].as_str().unwrap_or_default().to_owned();
                match v["do"].as_str().unwrap_or_default() {
                    "look" => looking = v["on"] == true,
                    "radio_yield" => paused = v["on"] == true,
                    "send" => {
                        let peer_id = v["peer"].as_str().unwrap_or_default().to_owned();
                        if radio_gate.is_concurrent() {
                            send_event(&id, "failed", json!({"reason": "mtav1_concurrent"}));
                            continue;
                        }
                        let Some(peer) = peers.get(&peer_id) else {
                            send_event(&id, "failed", json!({"reason": "gone"}));
                            continue;
                        };
                        let paths: Vec<PathBuf> = v["files"]
                            .as_array()
                            .into_iter()
                            .flatten()
                            .filter_map(|x| x.as_str().map(PathBuf::from))
                            .collect();
                        if paths.is_empty() {
                            send_event(&id, "failed", json!({"reason": "not_a_file"}));
                            continue;
                        }

                        let cancel = Arc::new(AtomicBool::new(false));
                        active_jobs.lock().unwrap().insert(
                            id.clone(),
                            ActiveJob {
                                cancel: Arc::clone(&cancel),
                                answer_tx: None,
                            },
                        );
                        let jobs_ref = Arc::clone(&active_jobs);
                        let ble_address = peer.ble_address;
                        let addr_type = peer.addr_type;
                        let peer_name = peer.name.clone();
                        let is_xiaomi = peer.brand == "Xiaomi";
                        let name_copy = device_name.clone();
                        let gate_ref = Arc::clone(&radio_gate);
                        send_event(&id, "connecting", json!({}));
                        thread::spawn(move || {
                            let out = run_send_job(
                                id.clone(),
                                ble_address,
                                addr_type,
                                peer_name,
                                is_xiaomi,
                                name_copy,
                                paths,
                                cancel,
                                gate_ref,
                            );
                            jobs_ref.lock().unwrap().remove(&id);
                            match out {
                                SendOutcome::Done => send_event(&id, "done", json!({})),
                                SendOutcome::Declined => send_event(&id, "declined", json!({})),
                                SendOutcome::Cancelled => send_event(&id, "cancelled", json!({})),
                                SendOutcome::Failed(reason) => {
                                    send_event(&id, "failed", json!({"reason": reason}))
                                }
                            }
                        });
                    }
                    "answer" => {
                        let accept = v["accept"] == true;
                        if let Some(job) = active_jobs.lock().unwrap().get(&id) {
                            if let Some(tx) = &job.answer_tx {
                                let _ = tx.send(accept);
                            }
                            if !accept {
                                job.cancel.store(true, Ordering::Relaxed);
                            }
                        }
                    }
                    "cancel" => {
                        if let Some(job) = active_jobs.lock().unwrap().get(&id) {
                            job.cancel.store(true, Ordering::Relaxed);
                            if let Some(tx) = &job.answer_tx {
                                let _ = tx.send(false);
                            }
                        }
                    }
                    "config" => {
                        if let Some(b) = v["values"]["discoverable"].as_bool() {
                            discoverable = b;
                        }
                        if let Some(b) = v["values"]["takeAll"].as_bool() {
                            take_all = b;
                        }
                        if let Some(name) = v["values"]["deviceName"]
                            .as_str()
                            .filter(|s| !s.trim().is_empty())
                        {
                            let next = name.trim().to_owned();
                            if next != device_name {
                                device_name = next;
                                peripheral = None;
                            }
                        }
                    }
                    "service_state" => {
                        if radio_gate.update(&v) {
                            reemit_peers_for_mode(&mut peers, radio_gate.is_concurrent());
                        }
                    }
                    "quit" => {
                        for job in active_jobs.lock().unwrap().values() {
                            job.cancel.store(true, Ordering::Relaxed);
                            if let Some(tx) = &job.answer_tx {
                                let _ = tx.send(false);
                            }
                        }
                        break;
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }

    drop(peripheral);
    if let Some(w) = watcher {
        let _ = w.Stop();
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merge_polled_device_info_preserves_cached_mac_and_key() {
        let cached = DeviceInfo {
            state: 0,
            key: Some("cached-key".to_owned()),
            mac: "3e:b8:0b:53:ea:57".to_owned(),
            cat_share: None,
        };
        let busy_poll = DeviceInfo {
            state: 1,
            key: None,
            mac: String::new(),
            cat_share: None,
        };

        let merged = merge_polled_device_info(&cached, busy_poll);
        assert_eq!(merged.state, 1);
        assert_eq!(merged.mac, "3e:b8:0b:53:ea:57");
        assert_eq!(merged.key.as_deref(), Some("cached-key"));
    }

    #[test]
    fn generated_warmup_ssid_uses_direct_wu_prefix() {
        let ssid = generate_warmup_ssid();
        assert!(ssid.starts_with("DIRECT-WU-"), "unexpected ssid: {ssid}");
        assert_eq!(ssid.len(), "DIRECT-WU-001122".len());
    }

    #[test]
    fn asked_files_payload_preserves_name_and_count() {
        assert_eq!(asked_files_payload("photo.jpg", 0), vec!["photo.jpg"]);
        assert_eq!(asked_files_payload("photo.jpg", 1), vec!["photo.jpg"]);
        assert_eq!(
            asked_files_payload("clip.mp4", 3),
            vec!["clip.mp4", "clip.mp4", "clip.mp4"]
        );
    }

    #[test]
    fn xiaomi_warm_cache_expires_and_invalidates() {
        let mut cache = HashMap::new();
        let t0 = Instant::now();
        record_warm_in_cache(&mut cache, "mi 10s", t0);
        assert!(is_warm_in_cache(&cache, "mi 10s", t0 + Duration::from_secs(30)));
        assert!(!is_warm_in_cache(&cache, "mi 10s", t0 + Duration::from_secs(60)));
        assert!(invalidate_warm_in_cache(&mut cache, "mi 10s"));
        assert!(!is_warm_in_cache(&cache, "mi 10s", t0));
    }
}
