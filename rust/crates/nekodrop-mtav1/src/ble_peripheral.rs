// SPDX-License-Identifier: GPL-2.0-only
// Protocol parsing and brand recognition derived from ZenShare / CatShare (MIT):
// Copyright 2025 Midori Kochiya
// Copyright 2026 HumanMus1c

//! Windows WinRT BLE GATT Server (`0x9955` / `0x9954` / `0x9953`) and MTA v1 discovery advertisements.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc::SyncSender, Arc};
use std::time::{Duration, Instant};

use uuid::Uuid;
use windows::core::GUID;
use windows::Devices::Bluetooth::GenericAttributeProfile::{
    GattCharacteristicProperties, GattLocalCharacteristicParameters, GattProtectionLevel,
    GattReadRequestedEventArgs, GattServiceProvider, GattServiceProviderAdvertisementStatus,
    GattServiceProviderAdvertisingParameters, GattWriteOption, GattWriteRequestedEventArgs,
};
use windows::Devices::Bluetooth::{BluetoothAdapter, BluetoothError};
use windows::Foundation::{EventRegistrationToken, TypedEventHandler};
use windows::Storage::Streams::{DataReader, DataWriter, IBuffer};

use crate::crypto::{
    BleSecurity, DeviceInfo, P2pInfo, CATSHARE_COMPAT_VERSION, CHAR_P2P_UUID,
};
use crate::protocol::{
    ADV_SERVICE_UUID, SCAN_RESPONSE_LEN, SCAN_RESPONSE_UUID16, UUID_CHAR_9954_U128,
    UUID_SVC_9955_U128,
};

struct AdvertisedProvider {
    provider: GattServiceProvider,
    status_token: Option<EventRegistrationToken>,
}

impl Drop for AdvertisedProvider {
    fn drop(&mut self) {
        if let Some(tok) = self.status_token {
            let _ = self.provider.RemoveAdvertisementStatusChanged(tok);
        }
        let _ = self.provider.StopAdvertising();
    }
}

/// Active WinRT BLE GATT server and MTA v1 discovery advertisements. Stops on [`Drop`].
pub struct BlePeripheral {
    _providers: Vec<AdvertisedProvider>,
    started_at: Instant,
}

impl BlePeripheral {
    pub fn start(
        device_name: &str,
        local_mac: &str,
        busy: Arc<AtomicBool>,
        p2p_tx: SyncSender<P2pInfo>,
    ) -> Result<Self, String> {
        ensure_peripheral_role_supported()?;

        let security = Arc::new(BleSecurity::new());
        let (sender_id, prefix) = random_sender_and_prefix();
        let gatt_guard = setup_gatt_server(&security, local_mac, &busy, p2p_tx)?;

        let adv3331 = wrap_provider("0x3331", create_provider("0x3331", ADV_SERVICE_UUID)?);
        let adv3331_params = GattServiceProviderAdvertisingParameters::new()
            .map_err(|e| format!("AdvParams(3331): {e}"))?;
        let _ = adv3331_params.SetIsConnectable(true);
        let _ = adv3331_params.SetIsDiscoverable(true);
        adv3331
            .provider
            .StartAdvertisingWithParameters(&adv3331_params)
            .map_err(|e| format!("StartAdvertising(3331): {e}"))?;

        let brand_adv = start_service_data_provider(
            "0x01FF",
            bluetooth_base_uuid128(0x01FF),
            &prefix,
            false,
        )?;

        let sr_bytes = build_scan_response_data(sender_id, device_name, true);
        let sr_adv = start_service_data_provider(
            "0xFFFF",
            bluetooth_base_uuid128(SCAN_RESPONSE_UUID16),
            &sr_bytes,
            false,
        )?;

        eprintln!("mtav1: BLE peripheral started (sender_id={sender_id:04x}, name={device_name})");
        Ok(Self {
            _providers: vec![gatt_guard, adv3331, brand_adv, sr_adv],
            started_at: Instant::now(),
        })
    }

    pub fn needs_restart(&self) -> bool {
        if self.started_at.elapsed() < Duration::from_secs(4) {
            return false;
        }
        self._providers.iter().take(2).any(|p| {
            p.provider.AdvertisementStatus()
                == Ok(GattServiceProviderAdvertisementStatus::Aborted)
        })
    }
}

fn ensure_peripheral_role_supported() -> Result<(), String> {
    let adapter = BluetoothAdapter::GetDefaultAsync()
        .map_err(|e| format!("BluetoothAdapter::GetDefaultAsync: {e}"))?
        .get()
        .map_err(|e| format!("BluetoothAdapter::GetDefaultAsync.get: {e}"))?;
    if adapter.IsLowEnergySupported() != Ok(true) {
        return Err("Bluetooth adapter does not support BLE".into());
    }
    if adapter.IsPeripheralRoleSupported() != Ok(true) {
        return Err("Bluetooth adapter does not support BLE Peripheral Role".into());
    }
    Ok(())
}

fn bluetooth_base_uuid128(uuid16: u16) -> Uuid {
    Uuid::from_fields(
        u32::from(uuid16),
        0x0000,
        0x1000,
        &[0x80, 0x00, 0x00, 0x80, 0x5f, 0x9b, 0x34, 0xfb],
    )
}

fn random_sender_and_prefix() -> (u16, [u8; 6]) {
    let id = Uuid::new_v4();
    let b = id.as_bytes();
    let sender_id = u16::from_be_bytes([b[0], b[1]]);
    let mut prefix = [0u8; 6];
    prefix.copy_from_slice(&b[2..8]);
    (sender_id, prefix)
}

fn build_scan_response_data(
    sender_id: u16,
    device_name: &str,
    supports_5ghz: bool,
) -> [u8; SCAN_RESPONSE_LEN] {
    const NAME_START: usize = 10;
    const NAME_MAX: usize = SCAN_RESPONSE_LEN - NAME_START - 1;
    let mut out = [0u8; SCAN_RESPONSE_LEN];
    out[8..10].copy_from_slice(&sender_id.to_be_bytes());
    let trimmed = device_name.trim();
    let bytes = trimmed.as_bytes();
    if bytes.len() <= NAME_MAX {
        out[NAME_START..NAME_START + bytes.len()].copy_from_slice(bytes);
    } else {
        let mut end = NAME_MAX - 1;
        while end > 0 && !trimmed.is_char_boundary(end) {
            end -= 1;
        }
        out[NAME_START..NAME_START + end].copy_from_slice(&bytes[..end]);
        out[NAME_START + end] = b'\t';
    }
    out[SCAN_RESPONSE_LEN - 1] = u8::from(supports_5ghz);
    out
}

fn write_ibuffer(bytes: &[u8]) -> Result<IBuffer, String> {
    let writer = DataWriter::new().map_err(|e| format!("DataWriter::new: {e}"))?;
    writer
        .WriteBytes(bytes)
        .map_err(|e| format!("DataWriter::WriteBytes: {e}"))?;
    writer
        .DetachBuffer()
        .map_err(|e| format!("DataWriter::DetachBuffer: {e}"))
}

fn read_ibuffer(buf: &IBuffer) -> Result<Vec<u8>, String> {
    let len = buf.Length().map_err(|e| format!("IBuffer::Length: {e}"))? as usize;
    if len == 0 {
        return Ok(Vec::new());
    }
    let mut out = vec![0u8; len];
    DataReader::FromBuffer(buf)
        .and_then(|r| r.ReadBytes(&mut out))
        .map_err(|e| format!("DataReader::ReadBytes: {e}"))?;
    Ok(out)
}

fn create_provider(label: &'static str, uuid: Uuid) -> Result<GattServiceProvider, String> {
    let res = GattServiceProvider::CreateAsync(GUID::from_u128(uuid.as_u128()))
        .map_err(|e| format!("GattServiceProvider::CreateAsync({label}): {e}"))?
        .get()
        .map_err(|e| format!("GattServiceProvider::CreateAsync({label}).get: {e}"))?;
    let err = res
        .Error()
        .map_err(|e| format!("GattServiceProviderResult::Error({label}): {e}"))?;
    if err != BluetoothError::Success {
        return Err(format!("GattServiceProvider({label}) error: {err:?}"));
    }
    res.ServiceProvider()
        .map_err(|e| format!("ServiceProvider({label}): {e}"))
}

fn wrap_provider(label: &'static str, provider: GattServiceProvider) -> AdvertisedProvider {
    let status_token = provider
        .AdvertisementStatusChanged(&TypedEventHandler::new(
            move |_sender,
                  args: &Option<
                windows::Devices::Bluetooth::GenericAttributeProfile::GattServiceProviderAdvertisementStatusChangedEventArgs,
            >| {
                if let Some(args) = args.as_ref() {
                    if let Ok(status) = args.Status() {
                        if matches!(
                            status,
                            GattServiceProviderAdvertisementStatus::Aborted
                                | GattServiceProviderAdvertisementStatus::StartedWithoutAllAdvertisementData
                        ) {
                            eprintln!(
                                "mtav1: BLE provider {label} status={status:?} err={:?}",
                                args.Error().ok()
                            );
                        }
                    }
                }
                Ok(())
            },
        ))
        .ok();
    AdvertisedProvider {
        provider,
        status_token,
    }
}

fn start_service_data_provider(
    label: &'static str,
    uuid: Uuid,
    service_data: &[u8],
    discoverable: bool,
) -> Result<AdvertisedProvider, String> {
    let adv = wrap_provider(label, create_provider(label, uuid)?);
    let params = GattServiceProviderAdvertisingParameters::new()
        .map_err(|e| format!("AdvParams({label}): {e}"))?;
    let _ = params.SetIsConnectable(true);
    let _ = params.SetIsDiscoverable(discoverable);
    params
        .SetServiceData(&write_ibuffer(service_data)?)
        .map_err(|e| format!("SetServiceData({label}): {e}"))?;
    adv.provider
        .StartAdvertisingWithParameters(&params)
        .map_err(|e| format!("StartAdvertisingWithParameters({label}): {e}"))?;
    Ok(adv)
}

fn setup_gatt_server(
    security: &Arc<BleSecurity>,
    local_mac: &str,
    busy: &Arc<AtomicBool>,
    p2p_tx: SyncSender<P2pInfo>,
) -> Result<AdvertisedProvider, String> {
    let gatt_provider = create_provider(
        "0x9955",
        Uuid::from_u128(UUID_SVC_9955_U128),
    )?;
    let service = gatt_provider
        .Service()
        .map_err(|e| format!("gatt_provider.Service: {e}"))?;

    let status_params = GattLocalCharacteristicParameters::new()
        .map_err(|e| format!("GattLocalCharacteristicParameters(STATUS): {e}"))?;
    status_params
        .SetCharacteristicProperties(GattCharacteristicProperties::Read)
        .map_err(|e| format!("SetCharacteristicProperties(Read): {e}"))?;
    status_params
        .SetReadProtectionLevel(GattProtectionLevel::Plain)
        .map_err(|e| format!("SetReadProtectionLevel: {e}"))?;
    let status_char = service
        .CreateCharacteristicAsync(GUID::from_u128(UUID_CHAR_9954_U128), &status_params)
        .map_err(|e| format!("CreateCharacteristicAsync(STATUS): {e}"))?
        .get()
        .map_err(|e| format!("CreateCharacteristicAsync(STATUS).get: {e}"))?
        .Characteristic()
        .map_err(|e| format!("STATUS Characteristic(): {e}"))?;

    let sec_read = Arc::clone(security);
    let mac_read = local_mac.to_owned();
    let busy_read = Arc::clone(busy);
    status_char
        .ReadRequested(&TypedEventHandler::new(
            move |_sender, args: &Option<GattReadRequestedEventArgs>| {
                handle_status_read(args.as_ref(), &sec_read, &mac_read, &busy_read);
                Ok(())
            },
        ))
        .map_err(|e| format!("status_char.ReadRequested: {e}"))?;

    let p2p_params = GattLocalCharacteristicParameters::new()
        .map_err(|e| format!("GattLocalCharacteristicParameters(P2P): {e}"))?;
    p2p_params
        .SetCharacteristicProperties(
            GattCharacteristicProperties::Write
                | GattCharacteristicProperties::WriteWithoutResponse,
        )
        .map_err(|e| format!("SetCharacteristicProperties(Write): {e}"))?;
    p2p_params
        .SetWriteProtectionLevel(GattProtectionLevel::Plain)
        .map_err(|e| format!("SetWriteProtectionLevel: {e}"))?;
    let p2p_char = service
        .CreateCharacteristicAsync(GUID::from_u128(CHAR_P2P_UUID.as_u128()), &p2p_params)
        .map_err(|e| format!("CreateCharacteristicAsync(P2P): {e}"))?
        .get()
        .map_err(|e| format!("CreateCharacteristicAsync(P2P).get: {e}"))?
        .Characteristic()
        .map_err(|e| format!("P2P Characteristic(): {e}"))?;

    let sec_write = Arc::clone(security);
    p2p_char
        .WriteRequested(&TypedEventHandler::new(
            move |_sender, args: &Option<GattWriteRequestedEventArgs>| {
                handle_p2p_write(args.as_ref(), &sec_write, &p2p_tx);
                Ok(())
            },
        ))
        .map_err(|e| format!("p2p_char.WriteRequested: {e}"))?;

    let guard = wrap_provider("0x9955", gatt_provider);
    let gatt_adv = GattServiceProviderAdvertisingParameters::new()
        .map_err(|e| format!("GattServiceProviderAdvertisingParameters: {e}"))?;
    let _ = gatt_adv.SetIsConnectable(true);
    let _ = gatt_adv.SetIsDiscoverable(false);
    guard
        .provider
        .StartAdvertisingWithParameters(&gatt_adv)
        .map_err(|e| format!("StartAdvertisingWithParameters(0x9955): {e}"))?;
    Ok(guard)
}

fn handle_status_read(
    args: Option<&GattReadRequestedEventArgs>,
    security: &BleSecurity,
    local_mac: &str,
    busy: &AtomicBool,
) {
    let Some(args) = args else {
        return;
    };
    let deferral = args.GetDeferral().ok();
    if let Some(req) = args.GetRequestAsync().ok().and_then(|op| op.get().ok()) {
        let info = DeviceInfo {
            state: i32::from(busy.load(Ordering::Acquire)),
            key: Some(security.encoded_public_key()),
            mac: local_mac.to_owned(),
            cat_share: Some(CATSHARE_COMPAT_VERSION),
        };
        let payload = serde_json::to_vec(&info).unwrap_or_default();
        let offset = req.Offset().unwrap_or(0) as usize;
        if offset == 0 {
            eprintln!("mtav1: BLE CHAR_STATUS read (state={})", info.state);
        }
        let slice = payload.get(offset..).unwrap_or(&[]);
        if let Ok(buf) = write_ibuffer(slice) {
            let _ = req.RespondWithValue(&buf);
        }
    }
    if let Some(d) = deferral {
        let _ = d.Complete();
    }
}

fn handle_p2p_write(
    args: Option<&GattWriteRequestedEventArgs>,
    security: &BleSecurity,
    p2p_tx: &SyncSender<P2pInfo>,
) {
    let Some(args) = args else {
        return;
    };
    let deferral = args.GetDeferral().ok();
    if let Some(req) = args.GetRequestAsync().ok().and_then(|op| op.get().ok()) {
        let raw = req.Value().ok().and_then(|b| read_ibuffer(&b).ok());
        if req.Option().ok() == Some(GattWriteOption::WriteWithResponse) {
            let _ = req.Respond();
        }
        if let Some(bytes) = raw {
            match decode_and_decrypt_p2p(&bytes, security) {
                Ok(p2p) => {
                    eprintln!(
                        "mtav1: BLE CHAR_P2P write ssid={} port={}",
                        p2p.ssid, p2p.port
                    );
                    let _ = p2p_tx.send(p2p);
                }
                Err(e) => {
                    eprintln!("mtav1: ignoring invalid CHAR_P2P payload: {e}");
                }
            }
        }
    }
    if let Some(d) = deferral {
        let _ = d.Complete();
    }
}

fn decode_and_decrypt_p2p(raw: &[u8], security: &BleSecurity) -> Result<P2pInfo, String> {
    let mut info: P2pInfo =
        serde_json::from_slice(raw).map_err(|e| format!("parse P2pInfo: {e}"))?;
    if let Some(peer_key) = info.key.as_deref() {
        if !peer_key.trim().is_empty() {
            let cipher = security.derive_session_cipher(peer_key)?;
            info.ssid = cipher.decrypt(&info.ssid)?;
            info.psk = cipher.decrypt(&info.psk)?;
            if !info.mac.trim().is_empty() {
                info.mac = cipher.decrypt(&info.mac)?;
            }
        }
    }
    Ok(info)
}
