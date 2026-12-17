// SPDX-License-Identifier: GPL-2.0-only
//! Core `Supervisor` state machine for `nekodrop-service`.
//!
//! Manages operating mode (`concurrent` / `ondemand` / `off`), effective mode downgrade
//! for on-demand-only adapters, radio & Wi-Fi state snapshots (100% wire-compatible with
//! C# `NekoDropService` over `\\.\pipe\nekodrop`), control command handling, and radio event
//! ingestion via `RadioControlParser`.

use crate::awdl_policy::{AwdlChannelPolicy, RxDeafDetector, TxStallDetector};
use crate::card_catalog::{builtin_profiles, AdapterCapabilities, AdapterProfile};
use crate::config::{NetMode, ServiceConfig};
use crate::control_parser::{parse_radio_line, RadioControlEvent};
use crate::passive_wake_gate::PassiveWakeGate;
use crate::radio_backends;
use crate::radio_plugin_host::RadioPluginHost;
use nekodrop_contracts::service_protocol::events;
use serde_json::{json, Value};
use std::collections::HashSet;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RadioState {
    Off,
    Starting,
    On,
    Error,
}

impl RadioState {
    pub fn as_str(self) -> &'static str {
        match self {
            RadioState::Off => "off",
            RadioState::Starting => "starting",
            RadioState::On => "on",
            RadioState::Error => "error",
        }
    }
}

use crate::{
    card::{self, CardCandidate, CardInfo},
    card_catalog::{manual_models, manual_profile},
    known_networks::{now_ms, utc, KnownNetworks},
    radio_backends::{chip_traits, ChipTraits, RadioLaunch, RadioStart},
    tap_net::Adapter,
    wifi_selection::{self as selection, ApKey, WifiAp},
    wlan::{SavedProfile, WlanNetwork},
};
use std::collections::{HashMap, VecDeque};
use uuid::Uuid;
#[path = "supervisor_handback.rs"]
mod handback;
#[path = "supervisor_launch.rs"]
mod launch;
#[path = "supervisor_mock.rs"]
mod mock;
#[path = "supervisor_watchdog.rs"]
mod watchdog;
#[path = "supervisor_wifi.rs"]
mod wifi;
#[path = "supervisor_windows.rs"]
mod windows;
pub use mock::selftest;
pub use windows::WindowsHardwareBackend;

type Result<T> = std::result::Result<T, String>;
type Callback = Arc<dyn Fn(&Value) + Send + Sync>;
type Log = Arc<dyn Fn(&str) + Send + Sync>;
pub enum Gateway {
    Missing,
    Silent(std::net::Ipv4Addr),
    Alive(std::net::Ipv4Addr),
}
pub struct Native {
    pub current_denied: bool,
    pub current: Option<WlanNetwork>,
    pub saved: Vec<SavedProfile>,
    pub mac: Option<String>,
    pub radio: Option<bool>,
}
pub struct Output {
    pub generation: u64,
    pub radio: bool,
    pub line: String,
}
/// Blocking operations run on the serialized supervisor worker, outside the state lock.
pub trait HardwareBackend: Send + Sync {
    fn initialize(&self) -> Result<()>;
    fn background(&self, job: Box<dyn FnOnce() + Send>) -> Option<std::thread::JoinHandle<()>>;
    fn bind_pending(&self, c: &CardInfo) -> bool;
    fn still_off_bus(&self, c: &CardInfo) -> bool;
    fn known(&self) -> KnownNetworks;
    fn persist(&self, c: &ServiceConfig);
    fn find(&self, instance: Option<&str>) -> Option<CardInfo>;
    fn candidates(&self) -> Vec<CardCandidate>;
    fn manual(&self, hw: &str, model: &str);
    fn native(&self, c: &CardInfo) -> Native;
    fn wired(&self) -> bool;
    fn backup(&self, c: &CardInfo) -> Result<()>;
    /// Ensures required firmware blobs for `c` exist on disk before taking the card.
    fn ensure_firmware(&self, _c: &CardInfo) -> Result<()> {
        Ok(())
    }
    fn bind_proxy(&self, c: &CardInfo) -> Result<()>;
    fn bind_vendor(&self, c: &CardInfo, inf: &str) -> Result<()>;
    /// True once the Windows driver runs on the card, waiting a few seconds for it.
    fn vendor_running(&self, c: &CardInfo) -> bool;
    fn restart(&self, c: &CardInfo) -> bool;
    fn restore(
        &self,
        c: &CardInfo,
        preferred: &str,
        radio: Option<bool>,
        reconnect: bool,
        cancel: &dyn Fn() -> bool,
    ) -> bool;
    fn sync_wake(&self, c: &CardInfo, cancel: &dyn Fn() -> bool);
    fn repair_awdl_ipv6(&self) -> crate::awdl_ipv6::Ipv6;
    fn tap(&self) -> Option<Adapter>;
    fn station(
        &self,
        tap: &Adapter,
        net: &WlanNetwork,
        cfg: &ServiceConfig,
        instance: &str,
    ) -> Result<String>;
    fn release(&self, id: Uuid) -> Result<()>;
    fn has_gateway(&self, id: Uuid) -> bool;
    fn ping(&self, id: Uuid) -> Gateway;
    fn dns(&self, id: Uuid, joined: Instant);
    fn radio(&self, launch: RadioLaunch, generation: u64) -> Result<()>;
    fn awdl(
        &self,
        channel: i32,
        he: bool,
        single: bool,
        stable: bool,
        generation: u64,
    ) -> Result<()>;
    fn stop(&self, traits: ChipTraits, awdl_only: bool) -> bool;
    fn command(&self, line: &str);
    fn alive(&self, radio: bool) -> bool;
    fn output(&self) -> Vec<Output>;
}
#[derive(Clone, Copy, PartialEq, Debug)]
enum Work {
    Launch(i32),
    Return,
    Switch(bool),
}
struct SupervisorRuntime {
    epoch: u64,
    generation: u64,
    pending: Option<Work>,
    wanted: bool,
    stopping: bool,
    quit_return: bool,
    resume: bool,
    shutdown: bool,
    retained: bool,
    switch: Option<(bool, u64, Instant)>,
    version: u64,
    card: Option<CardInfo>,
    radio_before: Option<bool>,
    /// Why the card is being started, moved or returned; `tick` logs them.
    notes: Vec<String>,
    /// The network Windows was on when the card was last taken, to go back to (#473).
    windows_ssid: String,
    slow_scans: u32,
    proxy_ready: bool,
    awdl_started: bool,
    vendor_returned: bool,
    he: bool,
    hold: bool,
    retries: u32,
    retry_at: Option<Instant>,
    dma_until: Option<Instant>,
    /// When Windows woke from sleep, until the radio has been looked after.
    woke: Option<Instant>,
    /// The radio stopped without resetting the card, until Windows has reset it.
    unclean: bool,
    quick: Option<Instant>,
    stall: Option<Instant>,
    passive: Option<Instant>,
    peer: Option<(i32, Instant)>,
    avoid5: bool,
    commands: VecDeque<String>,
    known: KnownNetworks,
    net: Option<WlanNetwork>,
    manual: bool,
    user_off: bool,
    station: bool,
    confirmed: bool,
    joined: Option<Instant>,
    probe: Option<Instant>,
    gateway: Option<std::net::Ipv4Addr>,
    answered: HashSet<std::net::Ipv4Addr>,
    failures: u32,
    yield_until: Option<Instant>,
    scan: Vec<WifiAp>,
    rows: Vec<WifiAp>,
    scan_at: Option<Instant>,
    scan_start: Option<Instant>,
    /// awdl0's missing IPv6 was looked into once since the service started (#504).
    ipv6_checked: bool,
    pending_join: Option<Value>,
    pending_scan: Option<String>,
    scan_count: u8,
    failed: HashMap<ApKey, Instant>,
    hidden: HashSet<String>,
    // None lets a pending boot scan bypass the usual disconnect delay.
    down: Option<Instant>,
    awdl_data: Option<u64>,
    unicast: Option<u64>,
    unhandled_at: Option<Instant>,
    unhandled_count: u64,
}
impl SupervisorRuntime {
    fn new(known: KnownNetworks, now: Instant) -> Self {
        Self {
            epoch: 0,
            generation: 0,
            pending: None,
            wanted: false,
            stopping: false,
            quit_return: false,
            resume: false,
            shutdown: false,
            retained: false,
            switch: None,
            version: 0,
            card: None,
            radio_before: None,
            notes: vec![],
            windows_ssid: String::new(),
            slow_scans: 0,
            proxy_ready: false,
            awdl_started: false,
            vendor_returned: false,
            he: false,
            hold: false,
            retries: 0,
            retry_at: None,
            dma_until: None,
            woke: None,
            unclean: false,
            quick: None,
            stall: None,
            passive: None,
            peer: None,
            avoid5: false,
            commands: VecDeque::new(),
            known,
            net: None,
            manual: false,
            user_off: false,
            station: false,
            confirmed: false,
            joined: None,
            probe: None,
            gateway: None,
            answered: HashSet::new(),
            failures: 0,
            yield_until: None,
            scan: vec![],
            rows: vec![],
            scan_at: None,
            scan_start: None,
            ipv6_checked: false,
            pending_join: None,
            pending_scan: None,
            scan_count: 0,
            failed: HashMap::new(),
            hidden: HashSet::new(),
            down: Some(now),
            awdl_data: None,
            unicast: None,
            unhandled_at: None,
            unhandled_count: 0,
        }
    }
}
fn should_resume_after_quit(m: NetMode, wake: bool) -> bool {
    m == NetMode::Concurrent || m == NetMode::OnDemand && wake
}
fn wake_can_start(
    retry: bool,
    hold: bool,
    stopping: bool,
    recovering: bool,
    backoff: bool,
) -> bool {
    !stopping && (retry || !hold && !recovering && !backoff)
}
fn keep_user_wifi_off(mode: NetMode, off: bool) -> bool {
    off && mode == NetMode::Concurrent
}
fn can_skip_start(
    restart: bool,
    wanted: bool,
    pending: bool,
    switch: bool,
    state: RadioState,
) -> bool {
    !restart
        && wanted
        && (pending || switch || matches!(state, RadioState::On | RadioState::Starting))
}
fn can_switch_awdl(
    previous: NetMode,
    selected: NetMode,
    live: bool,
    station: bool,
    retained: bool,
    active: bool,
) -> bool {
    live && station
        && match selected {
            NetMode::Off => retained || previous == NetMode::Concurrent && active,
            NetMode::Concurrent => retained,
            _ => false,
        }
}
fn awdl_pipe_confirmed(
    resume: bool,
    attached: bool,
    changed: bool,
    before: u64,
    version: u64,
) -> bool {
    resume == attached && (!changed || version > before)
}
impl SupervisorInner {
    fn traits(&self) -> ChipTraits {
        chip_traits(
            self.active_profile
                .as_ref()
                .unwrap_or(&self.profiles[0])
                .chip,
        )
    }
    fn card(&mut self, c: &CardInfo) {
        self.active_profile = Some(c.profile.clone());
        self.caps = c.profile.capabilities.clone();
        self.card_name = format!("{} {}", c.profile.vendor_name, c.profile.family_name)
    }
    fn mode_selection_noop(&self, m: NetMode) -> bool {
        m == self.config.mode
            && m == self.effective_mode()
            && self.state == RadioState::On
            && self.rt.wanted
            && !self.rt.user_off
            && self.concurrent_fallback.is_empty()
            && !self.rt.hold
            && self.config.unsupported_networks.is_empty()
    }
    fn note(&mut self, line: impl Into<String>) {
        if self.rt.notes.len() < 32 {
            self.rt.notes.push(line.into())
        }
    }
    fn queue(&mut self, w: Work) {
        self.rt.epoch += 1;
        self.rt.pending = Some(w);
        self.mode_changing = true;
        self.rt.stopping = w == Work::Return;
        self.rt.wanted = !self.rt.stopping;
        self.rt.switch = None;
        self.rt.retry_at = None;
        self.rt.commands.clear();
    }
    fn effective_pin(&self)->i32 {
        if let Some((_ ,_, "pinChannel",ch))=self.trial{ch}else{self.config.pin_channel}
    }
    fn channel(&self) -> i32 {
        [
            self.effective_pin(),
            self.channel,
            self.config.peer_channel,
            self.config.start_channel,
        ]
        .into_iter()
        .find(|c| matches!(c, 6 | 44 | 149))
        .unwrap_or(6)
    }
    fn start(&mut self, restart: bool) {
        if self.config.paused_after_quit || self.effective_mode() == NetMode::Off {
            return;
        }
        if self.rt.quit_return {
            self.rt.resume = true;
            return;
        }
        if can_skip_start(
            restart,
            self.rt.wanted,
            self.mode_changing,
            self.rt.switch.is_some(),
            self.state,
        ) {
            return;
        }
        self.rt.hold = false;
        self.rt.retries = 0;
        self.rt.dma_until = None;
        self.rt.avoid5 = false;
        self.queue(Work::Launch(self.channel()))
    }
    fn stop(&mut self) {
        self.rt.resume = false;
        self.rt.quick = None;
        self.rt.pending_join = None;
        self.rt.pending_scan = None;
        if !self.rt.wanted
            && (self.rt.stopping || self.rt.vendor_returned && self.state == RadioState::Off)
        {
            return;
        }
        self.queue(Work::Return)
    }
    fn mode(&mut self, m: NetMode) {
        if self.mode_selection_noop(m) {
            return;
        }
        let prev = self.effective_mode();
        self.config.mode = m;
        self.rt.hold = false;
        self.concurrent_fallback.clear();
        self.config.unsupported_networks.clear();
        self.rt.user_off = keep_user_wifi_off(m, self.rt.user_off);
        if self.config.paused_after_quit {
            return;
        }
        let selected = self.effective_mode();
        let pending = self.rt.switch.is_some() || matches!(self.rt.pending, Some(Work::Switch(_)));
        if can_switch_awdl(
            prev,
            selected,
            self.traits().live_station_mode_switch,
            self.rt.wanted
                && !self.rt.user_off
                && self.rt.station
                && self.wifi == "connected"
                && self.config.station_tap_id.is_some(),
            self.rt.retained || pending,
            self.state == RadioState::On && self.awdl_attached && !self.mode_changing,
        ) {
            if !(pending && prev == selected
                || !pending && self.rt.retained && selected == NetMode::Off)
            {
                self.queue(Work::Switch(selected == NetMode::Concurrent))
            }
        } else if selected == NetMode::Concurrent {
            self.start(prev != NetMode::Concurrent && self.rt.wanted)
        } else {
            self.stop()
        }
    }
    fn panel(&mut self, id: u64, visible: bool, now: Instant) {
        let before = self.visible_panels.is_empty();
        if visible {
            self.visible_panels.insert(id);
            self.last_use = now
        } else {
            self.visible_panels.remove(&id);
        }
        if before != self.visible_panels.is_empty() && self.traits().panel_hints {
            self.rt
                .commands
                .push_back(if before { "panel-open" } else { "panel-closed" }.into())
        }
    }
}

pub struct SupervisorInner {
    // Runtime overlay, never serialized to ServiceConfig. Only the owning
    // control connection can end a trial before the watchdog deadline.
    trial: Option<(u64, Instant, &'static str, i32)>,
    next_trial: Option<Instant>,
    rt: SupervisorRuntime,
    pub config: ServiceConfig,
    pub state: RadioState,
    pub mode_changing: bool,
    pub channel: i32,
    pub detail: String,
    pub wifi: String,
    pub ssid: String,
    pub wifi_error: String,
    pub concurrent_fallback: String,
    pub scanning: bool,
    pub card_name: String,
    pub active_profile: Option<AdapterProfile>,
    pub caps: AdapterCapabilities,
    pub profiles: Vec<AdapterProfile>,
    pub visible_panels: HashSet<u64>,
    pub radio_holds: HashSet<u64>,
    pub tx_stall: TxStallDetector,
    pub rx_deaf: RxDeafDetector,
    pub passive_wake_gate: PassiveWakeGate,
    pub rx_to_us: i64,
    pub rx_awdl: i64,
    pub awdl_attached: bool,
    pub last_use: Instant,
    pub last_data: Instant,
    pub last_awdl_heard: Instant,
    pub started_at: Instant,
}

impl SupervisorInner {
    fn stop_trial(&mut self, now: Instant) {
        if self.trial.take().is_some() {
            self.next_trial = Some(now + Duration::from_secs(120));
            self.relaunch();
        }
    }

    fn launch_config(&self) -> ServiceConfig {
        let mut cfg = self.config.clone();
        if let Some((_, _, key, raw)) = self.trial {
            let value=raw!=0;
            match key {
                "pinChannel"=>{cfg.pin_channel=raw;if raw!=0{cfg.peer_channel=0;}},
                "highThroughput" => cfg.high_throughput = value,
                "dataPlaneAccel" => cfg.data_plane_accel = value,
                "coexPlan" => cfg.coex_plan = value,
                "stationWifi6" => cfg.station_wifi6=value,
                "fastUnlock" => cfg.fast_unlock=value,
                _ => {}
            }
        }
        cfg
    }

    pub fn effective_mode(&self) -> NetMode {
        match self.config.mode {
            NetMode::Concurrent if !self.caps.supports_concurrent_wifi => NetMode::OnDemand,
            NetMode::Concurrent if !self.concurrent_fallback.is_empty() => NetMode::OnDemand,
            other => other,
        }
    }

    fn channel_widths(&self) -> &'static [i32] {
        let Some(p) = self.active_profile.as_ref() else { return &[]; };
        let narrow = self.config.ax201_sof_narrow_149
            .unwrap_or(!crate::card_catalog::is_ax201_sof_hr_7a70(p));
        radio_backends::channel_widths(p, narrow)
    }

    pub fn snapshot(&self) -> Value {
        let profile = self.active_profile.as_ref().unwrap_or(&self.profiles[0]);
        let supported_options = radio_backends::supported_options(profile).to_wire_names();
        json!({
            "event": events::STATE,
            "radio": self.state.as_str(),
            "mode": self.config.mode.as_wire_str(),
            "modeChanging": self.mode_changing,
            "stationRetained": self.rt.retained,
            "effectiveMode": self.effective_mode().as_wire_str(),
            "channel": self.channel,
            "country": self.config.country,
            "fastUnlock": self.config.fast_unlock,
            "coexPlan": self.config.coex_plan,
            "pinChannel": self.config.pin_channel,
            "supportedWidths": self.channel_widths(),
            "channelWidth": self.config.channel_widths.get(&profile.hardware_id()).copied()
                .filter(|w|self.channel_widths().contains(w)).unwrap_or(0),
            "highThroughput": self.config.high_throughput,
            "dataPlaneAccel": self.config.data_plane_accel,
            "stationWifi6": self.config.station_wifi6,
            "supportedOptions": supported_options,
            "radioSaved": self.config.radio_baseline.is_some() || self.config.channel_baseline.is_some(),
            "radioTrial": self.trial.map(|(_,_,key,on)|json!({"key":key,"on":if key=="pinChannel"{json!(on)}else{json!(on!=0)}})),
            "keepWindowsMac": self.config.keep_windows_mac,
            "quickReleaseOnDemand": self.config.quick_release_ondemand,
            "idleSeconds": self.config.idle_seconds,
            "card": self.card_name,
            "hardwareId":self.active_profile.as_ref().map(|p|p.hardware_id()),
            "manualCard": self.config.manual_card,
            "manualModel": self.config.manual_model,
            "wifi": self.wifi,
            "stationTapId": self.config.station_tap_id.filter(|_|self.rt.station),
            "detail": self.detail,
            "deaf": self.state==RadioState::On&&self.rx_deaf.is_deaf(),
            "ssid": self.ssid,
            "scanning": self.scanning,
            "wifiError": self.wifi_error,
            "concurrentFallback": self.concurrent_fallback,
            "networks": self.networks(),
            "known": self.rt.known.all().iter().map(|k|json!({"ssid":k.ssid,"auto":k.auto_connect,"hidden":k.hidden})).collect::<Vec<_>>(),
        })
    }
}

/// The state mutex only protects logical transitions. The worker gate
/// serializes PnP and process work. Never join the reconnect task with
/// the state locked, since its cancellation check reads the current epoch.
type StateChangeCallback = Arc<dyn Fn(&Value) + Send + Sync>;

pub struct Supervisor {
    hw: Arc<dyn HardwareBackend>,
    worker: Mutex<()>,
    reconnect: Mutex<Option<std::thread::JoinHandle<()>>>,
    log_cb: Option<Log>,
    inner: Arc<Mutex<SupervisorInner>>,
    on_state_change: Option<StateChangeCallback>,
}

impl Supervisor {
    pub fn new(config: ServiceConfig, plugin_host: &RadioPluginHost) -> Self {
        Self::with_backend(
            config,
            plugin_host,
            Arc::new(WindowsHardwareBackend::new(
                crate::default_config_path().parent().unwrap().to_owned(),
                plugin_host.all_profiles(),
            )),
        )
    }
    pub fn with_backend(
        config: ServiceConfig,
        plugin_host: &RadioPluginHost,
        hw: Arc<dyn HardwareBackend>,
    ) -> Self {
        let mut profiles = builtin_profiles();
        profiles.extend(plugin_host.all_profiles());
        let now = Instant::now();
        let inner = SupervisorInner {
            trial: None,
            next_trial: None,
            rt: SupervisorRuntime::new(hw.known(), now),
            config,
            state: RadioState::Off,
            mode_changing: false,
            channel: 0,
            detail: String::new(),
            wifi: String::new(),
            ssid: String::new(),
            wifi_error: String::new(),
            concurrent_fallback: String::new(),
            scanning: false,
            card_name: String::new(),
            active_profile: None,
            caps: AdapterCapabilities::INTEL_DEFAULT,
            profiles,
            visible_panels: HashSet::new(),
            radio_holds: HashSet::new(),
            tx_stall: TxStallDetector::new(),
            rx_deaf: RxDeafDetector::new(),
            passive_wake_gate: PassiveWakeGate::new(),
            rx_to_us: 0,
            rx_awdl: 0,
            awdl_attached: false,
            last_use: now,
            last_data: now,
            last_awdl_heard: now,
            started_at: now,
        };
        Self {
            hw,
            worker: Mutex::new(()),
            reconnect: Mutex::new(None),
            log_cb: None,
            inner: Arc::new(Mutex::new(inner)),
            on_state_change: None,
        }
    }

    pub fn with_state_callback(mut self, cb: Arc<dyn Fn(&Value) + Send + Sync>) -> Self {
        self.on_state_change = Some(cb);
        self
    }

    pub fn snapshot(&self) -> Value {
        self.inner
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .snapshot()
    }

    /// Windows woke from sleep at `at`, which may have cut the card's power. The
    /// next tick restarts a radio that was started before that.
    pub fn woke(&self, at: Instant) {
        let mut s = self.lock();
        s.rt.woke = s.rt.woke.max(Some(at));
    }

    pub fn state(&self) -> RadioState {
        self.inner.lock().unwrap_or_else(|e| e.into_inner()).state
    }

    pub fn profile_count(&self) -> usize {
        self.inner
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .profiles
            .len()
    }

    fn emit_change(&self, snap: &Value) {
        if let Some(cb) = &self.on_state_change {
            cb(snap);
        }
    }

    pub fn boot(&self) {
        if let Err(e) = self.hw.initialize() {
            let mut s = self.lock();
            s.state = RadioState::Error;
            s.detail = e;
            s.rt.shutdown = true;
            drop(s);
            self.publish();
            return;
        }
        let cfg = self.lock().config.clone();
        self.hw.manual(&cfg.manual_card, &cfg.manual_model);
        let card = self.hw.find(None);
        let mut s = self.lock();
        if let Some(c) = card {
            s.card(&c)
        }
        if !s.config.paused_after_quit && s.effective_mode() == NetMode::Concurrent {
            s.start(false)
        } else {
            s.stop()
        }
        drop(s);
        self.publish()
    }
    fn wait_restore(&self) {
        let task = self
            .reconnect
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .take();
        if let Some(task) = task {
            let _ = task.join();
        }
    }
    pub fn shutdown(&self) {
        {
            let mut s = self.lock();
            if s.rt.shutdown {
                return;
            }
            s.rt.shutdown = true;
            s.rt.quit_return = false;
            s.rt.resume = false;
            s.queue(Work::Return)
        }
        self.tick(Instant::now());
        for _ in 0..15 {
            if !self.lock().rt.stopping {
                break;
            }
            std::thread::sleep(Duration::from_secs(2));
            self.tick(Instant::now())
        }
        self.wait_restore()
    }
    fn lock(&self) -> std::sync::MutexGuard<'_, SupervisorInner> {
        self.inner.lock().unwrap_or_else(|e| e.into_inner())
    }
    fn publish(&self) {
        self.emit_change(&self.snapshot())
    }
    fn save(&self, s: &SupervisorInner) {
        self.hw.persist(&s.config)
    }
    fn log_notes(&self) {
        let notes = std::mem::take(&mut self.lock().rt.notes);
        for n in notes {
            self.log(&n)
        }
    }
    fn log(&self, line: &str) {
        if let Some(cb) = &self.log_cb {
            cb(line)
        }
    }
    pub fn with_log_callback(mut self, cb: Log) -> Self {
        self.log_cb = Some(cb);
        self
    }
    pub fn dump(plugin_host: &RadioPluginHost) -> Value {
        let mut profiles = builtin_profiles();
        profiles.extend(plugin_host.all_profiles());
        json!({"event":"cards","cards":profiles.iter().map(|p|json!({"hardwareId":p.hardware_id(),"vendor":p.vendor_name,"family":p.family_name,"concurrent":p.capabilities.supports_concurrent_wifi,"pluginId":p.plugin_id})).collect::<Vec<_>>()})
    }
    pub fn handle_command(&self, id: u64, cmd: &Value) -> Vec<Value> {
        self.dispatch(id, cmd, Instant::now())
    }
    fn dispatch(&self, id: u64, cmd: &Value, now: Instant) -> Vec<Value> {
        let action = cmd["do"].as_str().unwrap_or("");
        let mut replies = vec![];
        if action == "cards" {
            return vec![
                json!({"event":"cards","candidates":self.hw.candidates().iter().map(|c|json!({"hw":c.hardware_id,"name":c.name,"recognized":c.recognized})).collect::<Vec<_>>(),"models":manual_models().iter().map(|m|json!({"key":m.key,"name":m.name,"vendor":m.vendor_id})).collect::<Vec<_>>()}),
            ];
        }
        let mut s = self.lock();
        if s.rt.shutdown && action != "status" {
            return replies;
        }
        let on = cmd["on"].as_bool();
        let ssid = cmd["ssid"].as_str().unwrap_or_default();
        let mut save = false;
        match action {
            "status" => return vec![s.snapshot()],
            "radio-profile" => {
                if cmd["reset"]==true {
                    s.stop_trial(now);
                    if let Some([ch,peer])=s.config.channel_baseline.take(){
                        s.config.pin_channel=ch;
                        s.config.peer_channel=peer;
                        s.rt.peer=None;
                        s.rt.avoid5=false;
                        save=true;
                    }
                    if let Some(old)=s.config.radio_baseline.take(){
                        let c=&mut s.config;
                        for (slot,prior) in [&mut c.high_throughput,&mut c.data_plane_accel,&mut c.coex_plan,&mut c.station_wifi6,&mut c.fast_unlock].into_iter().zip(old){
                            if let Some(v)=prior{*slot=v;}
                        }
                        save=true;
                    }
                    if save{s.relaunch();}
                }else if let Some(options)=cmd["options"].as_object(){
                    let Some(profile)=s.active_profile.as_ref() else{return replies};
                    let allowed=radio_backends::supported_options(profile).to_wire_names();
                    let keys=["highThroughput","dataPlaneAccel","coexPlan","stationWifi6","fastUnlock"];
                    if s.trial.is_some() || cmd["card"]!=profile.hardware_id() ||
                        !options.iter().all(|(k,v)|if k=="pinChannel"{matches!(v.as_u64(),Some(0|6|44|149))}
                            else{keys.contains(&k.as_str())&&allowed.contains(&k.as_str())&&v.is_boolean()}) {return replies;}
                    let c=&mut s.config;
                    for (i,slot) in [&mut c.high_throughput,&mut c.data_plane_accel,&mut c.coex_plan,&mut c.station_wifi6,&mut c.fast_unlock].into_iter().enumerate(){
                        if let Some(v)=options.get(keys[i]).and_then(Value::as_bool).filter(|v|*v!=*slot){
                            c.radio_baseline.get_or_insert([None;5])[i].get_or_insert(*slot);
                            *slot=v;
                            save=true;
                        }
                    }
                    if let Some(ch)=cmd["options"]["pinChannel"].as_i64().map(|v|v as i32).filter(|ch|*ch!=c.pin_channel){
                        c.channel_baseline.get_or_insert([c.pin_channel,c.peer_channel]);
                        c.pin_channel=ch;
                        if ch!=0{c.peer_channel=0;}
                        s.rt.peer=None;
                        s.rt.avoid5=false;
                        save=true;
                    }
                    if save{s.relaunch();}
                }else if let Some((owner,deadline,key,on))=s.trial {
                    if owner!=id || now>=deadline || s.state!=RadioState::On || s.mode_changing || s.rx_deaf.is_deaf(){ return replies; }
                    let cfg=&mut s.config;
                    if key=="pinChannel"{
                        cfg.channel_baseline.get_or_insert([cfg.pin_channel,cfg.peer_channel]);
                        cfg.pin_channel=on;
                        if on!=0{cfg.peer_channel=0;}
                    }else{
                    let (index,slot)=match key{
                        "highThroughput"=>(0,&mut cfg.high_throughput),
                        "dataPlaneAccel"=>(1,&mut cfg.data_plane_accel),
                        "coexPlan"=>(2,&mut cfg.coex_plan),
                        "stationWifi6"=>(3,&mut cfg.station_wifi6),
                        "fastUnlock"=>(4,&mut cfg.fast_unlock),
                        _=>return replies
                    };
                    cfg.radio_baseline.get_or_insert([None;5])[index].get_or_insert(*slot);
                    *slot=on!=0;
                    }
                    s.trial=None;
                    s.next_trial=Some(now+Duration::from_secs(120));
                    save=true;
                }
            }
            "radio-trial" => {
                if cmd["stop"] == true {
                    if s.trial.is_some_and(|t| t.0 == id) {
                        s.stop_trial(now);
                    }
                } else {
                    let Some(profile) = s.active_profile.as_ref() else { return replies };
                    let (key,on,unchanged)=if cmd["key"]=="pinChannel"{
                        let Some(ch @ (0|6|44|149))=cmd["on"].as_i64() else{return replies};
                        ("pinChannel",ch as i32,s.config.pin_channel==ch as i32)
                    }else{
                        let Some(key) = radio_backends::supported_options(profile).to_wire_names()
                            .into_iter().find(|&k| cmd["key"] == k && matches!(k, "highThroughput" | "dataPlaneAccel" | "coexPlan" | "fastUnlock" | "stationWifi6"))
                        else { return replies };
                        let Some(on) = on else { return replies };
                        (key,i32::from(on),s.snapshot()[key]==on)
                    };
                    if s.trial.is_some() || s.next_trial.is_some_and(|t| now < t)
                        || s.state != RadioState::On || s.mode_changing || s.rt.stopping
                        || s.rt.retained || s.rt.pending.is_some() || s.config.card_off_bus
                        || s.rx_deaf.is_deaf() || !s.concurrent_fallback.is_empty()
                        || unchanged { return replies; }
                    s.trial = Some((id, now + Duration::from_secs(120), key, on));
                    s.relaunch();
                }
            }
            "client-open" => {
                if !s.config.paused_after_quit {
                    return replies;
                }
                s.config.paused_after_quit = false;
                save = true;
                if should_resume_after_quit(s.effective_mode(), false) {
                    s.start(false)
                }
            }
            "client-quit" => {
                s.config.paused_after_quit = true;
                save = true;
                s.radio_holds.remove(&id);
                s.panel(id, false, now);
                s.stop();
                s.rt.quit_return = s.rt.stopping;
                replies.push(json!({"event":"client-quit"}))
            }
            "hold-radio" => {
                if on.unwrap_or(false) {
                    s.radio_holds.insert(id);
                    if s.effective_mode() == NetMode::OnDemand && s.rt.wanted {
                        s.stop();
                    } else {
                        return replies;
                    }
                } else {
                    s.radio_holds.remove(&id);
                    return replies;
                }
            }
            "stop" => s.stop(),
            "touch" => {
                s.last_use = now;
                s.rt.quick = None;
                return replies;
            }
            "transfer-done" => {
                if s.effective_mode() == NetMode::OnDemand
                    && s.state == RadioState::On
                    && s.config.quick_release_ondemand
                {
                    s.rt.quick = Some(now + Duration::from_secs(5))
                }
                return replies;
            }
            "panel-visible" => {
                s.panel(
                    id,
                    on.or_else(|| cmd["visible"].as_bool()).unwrap_or(false),
                    now,
                );
                return replies;
            }
            "wake" => {
                let retry = cmd["retry"] == true;
                let ble = cmd["fromBle"] == true;
                if s.config.paused_after_quit
                    || s.config.mode == NetMode::Off
                    || (s.effective_mode() == NetMode::OnDemand && !s.radio_holds.is_empty())
                    || !wake_can_start(
                        retry,
                        s.rt.hold,
                        s.rt.stopping && !s.rt.quit_return,
                        s.rt.wanted && s.state == RadioState::Error,
                        [s.rt.retry_at, s.rt.dma_until]
                            .into_iter()
                            .flatten()
                            .any(|t| now < t),
                    )
                {
                    return replies;
                }
                let recovering = self
                    .reconnect
                    .lock()
                    .unwrap()
                    .as_ref()
                    .is_some_and(|t| !t.is_finished())
                    || s.rt.stopping
                    || !s.rt.wanted && s.state == RadioState::Error && !s.rt.vendor_returned;
                if ble && !retry && !s.passive_wake_gate.observe(now, recovering) {
                    return replies;
                }
                if !ble || !s.rt.wanted {
                    s.last_use = now
                }
                if !ble {
                    s.rt.quick = None
                }
                s.start(false)
            }
            "mode" => {
                if let Some(m) = cmd["mode"].as_str().and_then(NetMode::parse_wire) {
                    if s.mode_selection_noop(m) {
                        return replies;
                    }
                    s.mode(m);
                    save = true
                }
            }
            "card-manual" => {
                let hw = cmd["hw"].as_str().unwrap_or("").trim();
                let model = if hw.is_empty() {
                    ""
                } else {
                    cmd["model"].as_str().unwrap_or("")
                };
                let error = if !hw.is_empty() && manual_profile(hw, model).is_none() {
                    "this model does not fit this card"
                } else {
                    s.config.manual_card = hw.into();
                    s.config.manual_model = model.into();
                    save = true;
                    self.hw.manual(hw, model);
                    if s.rt.wanted {
                        s.rt.resume = true;
                        s.rt.quit_return = true;
                        s.queue(Work::Return)
                    } else if let Some(card) = self.hw.find(None) {
                        s.card(&card)
                    } else {
                        s.card_name.clear()
                    }
                    ""
                };
                replies.push(json!({"event":"card-manual","error":error}))
            }
            "wifi-scan" => s.scan(ssid, false, now),
            "wifi-connect" => {
                let request = json!({"ssid":ssid,"password":cmd["password"],"auto":cmd["auto"],"hidden":cmd["hidden"]});
                let why = s.connect(&request, None, now);
                replies.push(json!({"event":"wifi-connect","ssid":cmd["ssid"],"error":why}))
            }
            "wifi-auto" => {
                if on.unwrap_or(true) {
                    s.rt.hidden.remove(ssid);
                }
                s.rt.known.set_auto_connect(ssid, on.unwrap_or(true))
            }
            "wifi-forget" => {
                s.rt.known.forget(ssid);
                if s.ssid == ssid
                    || s.rt
                        .pending_join
                        .as_ref()
                        .is_some_and(|v| v["ssid"] == ssid)
                {
                    s.disconnect()
                }
            }
            "wifi-disconnect" => s.disconnect(),
            "idle-seconds" => {
                if let Some(v) = cmd["seconds"].as_i64() {
                    s.config.idle_seconds = v.clamp(15, 600) as i32;
                    save = true
                }
            }
            "channel-width" => {
                let Some(card) = s.active_profile.as_ref().map(|p| p.hardware_id()) else {return replies};
                let Some(raw) = cmd["width"].as_i64() else {return replies};
                let Ok(width) = i32::try_from(raw) else {return replies};
                let allowed = s.channel_widths();
                if cmd["card"] != card || allowed.is_empty()
                    || (width != 0 && !allowed.contains(&width))
                    || s.config.channel_widths.get(&card).copied().unwrap_or(0) == width
                {
                    return replies;
                }
                if width == 0 {
                    s.config.channel_widths.remove(&card);
                } else {
                    s.config.channel_widths.insert(card, width);
                }
                save = true;
                s.relaunch()
            }
            "pin-channel" => {
                let ch = match cmd["channel"].as_i64() {
                    Some(v @ (6 | 44 | 149)) => v as i32,
                    _ => 0,
                };
                if s.config.pin_channel == ch {
                    return replies;
                }
                s.config.pin_channel = ch;
                s.rt.peer = None;
                s.rt.avoid5 = false;
                if ch != 0 {
                    s.config.peer_channel = 0
                }
                save = true;
                s.relaunch()
            }
            _ => {
                let value = on.unwrap_or(action == "keep-windows-mac");
                let flag = match action {
                    "fast-unlock" => &mut s.config.fast_unlock,
                    "high-throughput" => &mut s.config.high_throughput,
                    "coex-plan" => &mut s.config.coex_plan,
                    "data-plane-accel" => &mut s.config.data_plane_accel,
                    "station-wifi6" => &mut s.config.station_wifi6,
                    "keep-windows-mac" => &mut s.config.keep_windows_mac,
                    "quick-release-ondemand" => &mut s.config.quick_release_ondemand,
                    _ => return replies,
                };
                if *flag == value {
                    return replies;
                }
                *flag = value;
                save = true;
                if action == "quick-release-ondemand" {
                    if !value {
                        s.rt.quick = None
                    }
                } else {
                    s.relaunch()
                }
            }
        }
        if save {
            self.save(&s)
        }
        let snap = s.snapshot();
        drop(s);
        self.emit_change(&snap);
        replies
    }
    pub fn on_client_disconnect(&self, id: u64) {
        let mut s = self.lock();
        let now = Instant::now();
        s.radio_holds.remove(&id);
        s.panel(id, false, now);
        if s.trial.is_some_and(|t| t.0 == id) {
            s.stop_trial(now);
        }
    }
}
