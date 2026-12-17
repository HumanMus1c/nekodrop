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
    UUID_CHAR_9954_U128, UUID_SVC_9955_U128, UUID_SVC_9999_U128,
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
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};
use uuid::Uuid;
use windows::core::GUID;
use windows::Devices::Bluetooth::Advertisement::{
    BluetoothLEAdvertisementReceivedEventArgs, BluetoothLEAdvertisementWatcher,
    BluetoothLEScanningMode,
};
use windows::Devices::Bluetooth::GenericAttributeProfile::{
    GattCommunicationStatus, GattWriteOption,
};
use windows::Devices::Bluetooth::{BluetoothCacheMode, BluetoothLEDevice};
use windows::Foundation::TypedEventHandler;
use windows::Storage::Streams::{DataReader, DataWriter, IBuffer};
use windows::Win32::System::WinRT::{RoInitialize, RO_INIT_MULTITHREADED};

const MIN_RSSI: i16 = -90;
const PEER_TTL: Duration = Duration::from_secs(15);
const V2_CACHE_TTL: Duration = Duration::from_secs(120);
const V1_CACHE_TTL: Duration = Duration::from_secs(60);
const PROBE_TIMEOUT: Duration = Duration::from_secs(4);
const MAX_CONCURRENT_PROBES: usize = 2;

enum Input {
    Command(Value),
    Adv {
        ble_address: u64,
        rssi: i16,
        local_name: Option<String>,
        service_uuids: Vec<Uuid>,
        service_data_16_raw: Vec<Vec<u8>>,
    },
    Probed {
        ble_address: u64,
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

/// Checks whether `ble_address` exposes GATT service `0x9999` (MTA v2).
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
            if res.Status()? == GattCommunicationStatus::Success {
                return Ok(res.Services()?.Size()? > 0);
            }
            Ok(false)
        })()
        .unwrap_or(false);
        let _ = done_tx.send(found);
    });
    done_rx.recv_timeout(PROBE_TIMEOUT).unwrap_or(false)
}

struct PeerRecord {
    seen_at: Instant,
    ble_address: u64,
    name: String,
    model: String,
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

fn run_receive_job(ctx: ReceiveContext, ask_rx: mpsc::Receiver<bool>) {
    struct BusyGuard {
        rx_id: String,
        rx_busy: Arc<AtomicBool>,
    }
    impl Drop for BusyGuard {
        fn drop(&mut self) {
            println!(
                "{}",
                json!({"event": "radio_need", "id": self.rx_id, "on": false})
            );
            self.rx_busy.store(false, Ordering::Release);
        }
    }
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
            println!(
                "{}",
                json!({"event": "stored", "id": ctx.rx_id, "names": names, "folder": folder_str})
            );
        }
        Ok(ReceiveOutcome::Declined) => {
            println!(
                "{}",
                json!({"event": "answered", "id": ctx.rx_id, "how": "declined"})
            );
        }
        Err(reason) => {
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

fn gatt_exchange_p2p(
    ble_address: u64,
    sender_id: &str,
    ssid: &str,
    psk: &str,
    local_mac: &str,
    port: u16,
) -> std::result::Result<(), String> {
    let dev = BluetoothLEDevice::FromBluetoothAddressAsync(ble_address)
        .map_err(|e| format!("FromBluetoothAddressAsync: {e}"))?
        .get()
        .map_err(|e| format!("connect BLE device: {e}"))?;

    let svc_res = dev
        .GetGattServicesForUuidWithCacheModeAsync(
            GUID::from_u128(UUID_SVC_9955_U128),
            BluetoothCacheMode::Uncached,
        )
        .map_err(|e| format!("GetGattServicesForUuidWithCacheModeAsync: {e}"))?
        .get()
        .map_err(|e| format!("discover GATT 0x9955: {e}"))?;
    if svc_res.Status().ok() != Some(GattCommunicationStatus::Success) {
        return Err("GATT 0x9955 service not available".into());
    }
    let services = svc_res.Services().map_err(|e| format!("Services(): {e}"))?;
    if services.Size().unwrap_or(0) == 0 {
        return Err("GATT 0x9955 service missing".into());
    }
    let service = services.GetAt(0).map_err(|e| format!("GetAt(0): {e}"))?;

    let status_res = service
        .GetCharacteristicsForUuidWithCacheModeAsync(
            GUID::from_u128(UUID_CHAR_9954_U128),
            BluetoothCacheMode::Uncached,
        )
        .map_err(|e| format!("CHAR_STATUS lookup: {e}"))?
        .get()
        .map_err(|e| format!("CHAR_STATUS get: {e}"))?;
    let status_char = status_res
        .Characteristics()
        .map_err(|e| format!("CHAR_STATUS list: {e}"))?
        .GetAt(0)
        .map_err(|e| format!("CHAR_STATUS GetAt(0): {e}"))?;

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
    let peer_info: DeviceInfo =
        serde_json::from_slice(&raw).map_err(|e| format!("parse DeviceInfo: {e}"))?;

    let p2p_res = service
        .GetCharacteristicsForUuidWithCacheModeAsync(
            GUID::from_u128(CHAR_P2P_UUID.as_u128()),
            BluetoothCacheMode::Uncached,
        )
        .map_err(|e| format!("CHAR_P2P lookup: {e}"))?
        .get()
        .map_err(|e| format!("CHAR_P2P get: {e}"))?;
    let p2p_char = p2p_res
        .Characteristics()
        .map_err(|e| format!("CHAR_P2P list: {e}"))?
        .GetAt(0)
        .map_err(|e| format!("CHAR_P2P GetAt(0): {e}"))?;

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

    let writer = DataWriter::new().map_err(|e| format!("DataWriter: {e}"))?;
    writer
        .WriteBytes(&p2p_bytes)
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

    let _ = service.Close();
    let _ = dev.Close();
    Ok(())
}

fn run_send_job(
    id: String,
    ble_address: u64,
    device_name: String,
    paths: Vec<PathBuf>,
    cancel: Arc<AtomicBool>,
    radio_gate: Arc<ServiceRadioGate>,
) -> SendOutcome {
    let Ok(()) = unsafe { RoInitialize(RO_INIT_MULTITHREADED) }.or_else(|e| {
        if e.code().0 == 0x0000_0001u32 as i32 {
            Ok(())
        } else {
            Err(e)
        }
    }) else {
        return SendOutcome::Failed("WinRT initialization failed".into());
    };

    if cancel.load(Ordering::Relaxed) {
        return SendOutcome::Cancelled;
    }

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
        .p2p_mac
        .clone()
        .unwrap_or_else(|| "02:00:00:00:00:00".to_owned());

    let sender_id = generate_sender_id();
    let progress_id = id.clone();
    let server = match SenderServer::start(
        device_name,
        sender_id.clone(),
        prepared,
        &adapter.ipv4_addrs,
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

    if cancel.load(Ordering::Relaxed) {
        return SendOutcome::Cancelled;
    }
    if let Err(e) = gatt_exchange_p2p(
        ble_address,
        &sender_id,
        &ap.ssid,
        &ap.psk,
        &local_mac,
        server.port,
    ) {
        return SendOutcome::Failed(e);
    }

    send_event(&id, "asking", json!({"total": total_size}));
    server.wait_outcome(&cancel, Duration::from_secs(120))
}

fn emit_peer(
    peers: &mut HashMap<String, PeerRecord>,
    sighting: &MtaV1Sighting,
    concurrent: bool,
) {
    let should_emit = match peers.get_mut(&sighting.peer_id) {
        None => {
            peers.insert(
                sighting.peer_id.clone(),
                PeerRecord {
                    seen_at: sighting.seen_at,
                    ble_address: sighting.ble_address,
                    name: sighting.name.clone(),
                    model: sighting.model.clone(),
                    unsupported: concurrent,
                },
            );
            true
        }
        Some(existing) => {
            existing.seen_at = sighting.seen_at;
            existing.ble_address = sighting.ble_address;
            let changed = existing.unsupported != concurrent
                || existing.name != sighting.name
                || existing.model != sighting.model;
            existing.unsupported = concurrent;
            existing.name = sighting.name.clone();
            existing.model = sighting.model.clone();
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
                    emit_peer(&mut peers, &sighting, radio_gate.is_concurrent());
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
                        is_v2,
                        sighting,
                    });
                });
            }
            Ok(Input::Probed {
                ble_address,
                is_v2,
                mut sighting,
            }) => {
                probing.remove(&ble_address);
                let at = Instant::now();
                sighting.seen_at = at;
                if is_v2 {
                    eprintln!(
                        "mtav1: {} exposes GATT 0x9999 (MTA v2), skipping duplicate v1 peer",
                        sighting.peer_id
                    );
                    v2_addrs.insert(ble_address, at);
                    v1_verified.remove(&ble_address);
                } else {
                    v1_verified.insert(ble_address, at);
                    if watcher.is_some() {
                        emit_peer(&mut peers, &sighting, radio_gate.is_concurrent());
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
                let rx_id = Uuid::new_v4().to_string();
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
                        let name_copy = device_name.clone();
                        let gate_ref = Arc::clone(&radio_gate);
                        send_event(&id, "connecting", json!({}));
                        thread::spawn(move || {
                            let out = run_send_job(
                                id.clone(),
                                ble_address,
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
