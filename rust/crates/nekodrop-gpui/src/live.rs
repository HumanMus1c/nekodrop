// SPDX-License-Identifier: GPL-2.0-only
//! The engine owns a Tokio runtime. Only immutable snapshots cross into GPUI.
use nekodrop_core::{history::TransferRecord, l10n::L, runtime::CoreRuntime};
use nekodrop_win_shell::clipboard;
use serde_json::{Value, json};
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
    time::Duration,
};
use tokio::sync::mpsc;
#[rustfmt::skip]
#[allow(dead_code)]
#[path="../../nekodrop-desktop/src/desktop/transfers.rs"]
mod transfers;
#[rustfmt::skip]
#[path="../../nekodrop-desktop/src/desktop/accounts.rs"]
mod accounts;
mod experiments;
pub(super) mod race;
mod options;
pub(super) mod mcp;
mod plugins {
    include!("../../nekodrop-desktop/src/desktop/plugins_shared.rs");
}
#[cfg(test)]
mod plugin_tests;
mod skins;
mod renewal;

pub(super) fn plugin_cli(args: &[String]) -> Result<i32, String> {
    catalog::cli(args)
}
mod catalog {
    include!("../../nekodrop-desktop/src/desktop/store_shared.rs");
}
use nekodrop_core::modules::{Modules, load_enabled_modules};
use nekodrop_core::updater;
use nekodrop_win_platform::uac;
use std::path::Path;
include!("../../nekodrop-desktop/src/desktop/launch_update.rs");
type Reply = Result<Value, String>;
fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}
struct Desktop {
    plugin_ui: Mutex<plugins::PluginUi>,
    accounts: accounts::Accounts,
    catalog: Mutex<catalog::Catalog>,
    core: CoreRuntime,
    staged: Mutex<Vec<String>>,
}

#[derive(Clone, Default)]
pub struct Snapshot {
    pub apps: crate::apps::Registry,
    pub race: Value,
    pub mcp: mcp::Status,
    pub bars: Vec<Value>,
    pub peer_menu: Value,
    pub tray_groups: Vec<nekodrop_win_shell::contract::ShellPluginMenuGroup>,
    pub plugin_dialog: Option<Value>,
    pub stored: Option<std::time::Instant>,
    pub version: u64,
    pub accent: String,
    pub color_mode: String,
    pub card_radius:Option<u8>,
    pub ui_font: String,
    pub themes: Arc<Vec<Value>>,
    pub system: (bool, u32),
    pub materials: bool,
    pub reduced_motion: bool,
    pub devices: Vec<Value>,
    pub default_devices: Vec<String>,
    pub history: Arc<Vec<TransferRecord>>,
    pub folder: String,
    pub protocols: Vec<String>,
    pub online: bool,
    pub error: String,
    pub files: Vec<String>,
    pub default_dispatch:Value,
    pub hotkey:String,
    pub startup:bool,
    pub hotkey_keys:String,
    pub global_hotkey:bool,
    pub name: String,
    pub options: Vec<bool>,
    pub sort: bool,
    pub contacts: bool,
    pub apple_present: bool,
    pub finder_installed: bool,
    pub finder_look: bool,
    pub language: String,
    pub sort_language: String,
    pub identity_revision:u64,
    pub auto_accept: String,
    pub original_media:bool,
    pub heic:bool,
    pub trusted:Vec<String>,
    pub recent:Vec<String>,
    pub relay_label: String,
    pub available: Arc<Vec<&'static str>>,
    pub relay_on: bool,
    pub update_preview: bool,
    pub view: usize,
    pub views: Vec<usize>,
    pub hub: usize,
    pub tray: usize,
    pub float_dock: String,
    pub client_info: String,
    pub user_agent: String,
    pub wifi: Value,
    pub address: (String, String),
    pub wifi_reply: (u64, Value),
    pub cards: Value,
    pub card_message: String,
    pub update_status: String,
    pub download: Option<crate::motion::Download>,
    pub update_tag: Option<String>,
    pub saved: u64,
}
impl Desktop {
    async fn call(&self, name: &str, args: &Value) -> Reply {
        match name {
            "theme_file"
            | "import_theme_dialog"
            | "remove_custom_theme"
            | "install_store_theme"
            | "open_themes" => self.theme_action(name, args).await,
            "experiment_file"|"experiment_install"|"experiment_remove"=>self.experiment_action(name,args).await,
            "installed" => {
                let root = self
                    .core
                    .paths()
                    .plugins
                    .parent()
                    .ok_or("missing app folder")?;
                let modules = load_enabled_modules(&root.join("modules.json"));
                let settings = self.core.settings().map_err(err)?;
                Ok(
                    json!({"experiments":self.experiments(),"plugins":self.installed_with_options()?,"sources":settings.store_sources,
                    "modules":Modules::ALL.iter().filter(|m|modules.listed(m)).collect::<Vec<_>>()}),
                )
            }
            "save" => {
                self.core.update_settings(args).map_err(err)?;
                if args.get("AppleIdPlusAppPasswordContacts").and_then(Value::as_bool) == Some(false) {
                    self.clear_saved_app_password();
                }
                Ok(Value::Null)
            }
            "plugin_enabled" => {
                let id = args["id"].as_str().ok_or("missing plugin")?;
                if !self
                    .installed()?
                    .iter()
                    .any(|p| p["id"] == id && p["error"].is_null())
                {
                    return Err(L::t("store.moduleMissingOrDamaged"));
                }
                let mut off = self.core.settings().map_err(err)?.plugins_off;
                off.retain(|p| p != id);
                if !args["enabled"].as_bool().ok_or("missing state")? {
                    off.push(id.to_string())
                }
                self.core
                    .update_settings(&json!({"PluginsOff":off}))
                    .map_err(err)?;
                self.core.reload_plugins();
                Ok(Value::Null)
            }
            k if k.starts_with("appleid_")
                || k.starts_with("mac_import_")
                || k.starts_with("xiaomi_lyra_") =>
            {
                self.account_action(k, args).await
            }
            "xiaomi_pairing_info" => crate::xiaomi_share::pairing_info(&self.core, args),
            _ => self.store_action(name, args).await,
        }
    }
}
pub enum Action {
    App(usize,u64,String,Value),
    Race(Value),
    Mcp(bool, bool),
    McpTune(bool),
    McpDuration(usize),
    McpSave(bool),
    McpImport(Value),
    PluginAction(Value),
    PluginAnswer(Value),
    Request(&'static str, Value, tokio::sync::oneshot::Sender<Reply>),
    Transfer(&'static str, Value),
    Stage(Vec<String>),
    Explorer(Vec<String>,bool),
    SendVisible(bool),
    Unstage(String),
    Skip(String),
    Report,
    Clear,
    Delete(Option<String>),
    Settings(Value),
    Service(Value),
    BackgroundCheck,
    Update(Option<String>),
    Dismiss,
    Foreground(bool),
    Look(bool, bool),
    Stop,
}
#[derive(Clone)]
pub struct Live {
    tx: mpsc::UnboundedSender<Action>,
    data: Arc<Mutex<Snapshot>>,
}
impl Live {
    pub async fn request(&self, name: &'static str, args: Value) -> Reply {
        let (tx, rx) = tokio::sync::oneshot::channel();
        self.send(Action::Request(name, args, tx));
        rx.await.map_err(|_| L::t("err.backgroundStopped"))?
    }
    pub fn send(&self, a: Action) {
        let _ = self.tx.send(a);
    }
    pub fn changed(&self, version: u64) -> Option<Snapshot> {
        let s = self.data.lock().ok()?;
        (s.version != version).then(|| s.clone())
    }
    pub fn start() -> (Self, std::thread::JoinHandle<()>) {
        let (tx, rx) = mpsc::unbounded_channel();
        let data = Arc::new(Mutex::new(Snapshot::default()));
        let out = data.clone();
        let handle = std::thread::spawn(move || {
            let result = tokio::runtime::Builder::new_multi_thread()
                .worker_threads(2)
                .enable_all()
                .build()
                .map_err(err)
                .and_then(|rt| {
                    rt.block_on(async {
                        let core = CoreRuntime::open_desktop(true).map_err(err)?;
                        let events = core.subscribe();
                        run(core, rx, &out, events).await
                    })
                });
            if let Err(e) = result {
                let mut s = out.lock().unwrap();
                s.error = e;
                s.version += 1
            }
        });
        (Self { tx, data }, handle)
    }
}
impl Snapshot {
    fn apply_appearance(&mut self, settings: &nekodrop_core::settings::Settings) {
        self.accent.clone_from(&settings.accent);
        self.color_mode.clone_from(&settings.color_mode);
        self.card_radius = settings.card_radius.map(|v| v.min(20));
        self.ui_font.clone_from(&settings.ui_font);
    }

    fn sync_modules(&mut self, modules: &nekodrop_core::modules::EnabledModules, saved: bool) {
        self.available = Arc::new(modules.enabled_list());
        self.finder_installed = modules.has(Modules::FINDER);
        self.finder_look = self.finder_installed && saved;
    }

    fn sync_views(&mut self, modules: &nekodrop_core::modules::EnabledModules, saved: &str) {
        self.views.clear();
        self.views.extend(Modules::VIEWS.iter().enumerate()
            .filter_map(|(i, id)| modules.has(id).then_some(i)));
        let selected = modules.resolve_view(Some(saved));
        self.view = Modules::VIEWS.iter().position(|&id| id == selected).unwrap_or_default();
    }
}

/// Read the same appearance settings as the live runtime before opening windows.
/// The remaining snapshot is populated asynchronously as usual.
pub fn startup_appearance() -> Snapshot {
    let mut snapshot = Snapshot {
        system: crate::skin::system(),
        materials: crate::material::supported(),
        themes: Arc::new(crate::skin::builtins()),
        ..Snapshot::default()
    };
    if let Ok(paths) = nekodrop_core::persistence::AppPaths::discover() {
        if let Ok(settings) = nekodrop_core::persistence::SettingsRepository(paths.settings.clone()).load() {
            snapshot.apply_appearance(&settings);
        }
        if load_enabled_modules(&paths.plugins.with_file_name("modules.json")).has(Modules::THEMES) {
            snapshot.themes = Arc::new(skins::discover(&paths.settings.with_file_name("themes")));
        } else {
            snapshot.themes = Arc::new(Vec::new());
        }
    }
    snapshot
}

#[cfg(test)]
#[test]
fn startup_appearance_uses_saved_mode_and_accent() {
    let mut settings = nekodrop_core::settings::Settings::default();
    settings.color_mode = "dark".into();
    settings.accent = "rose".into();
    let mut snapshot = Snapshot {
        system: (false, 0x0067c0),
        ..Snapshot::default()
    };
    snapshot.apply_appearance(&settings);
    assert_eq!(snapshot.color_mode, "dark");
    assert_eq!(snapshot.accent, "rose");
    assert!(crate::skin::native(&snapshot).dark);

    settings.color_mode = "system".into();
    snapshot.apply_appearance(&settings);
    assert!(!crate::skin::native(&snapshot).dark);
    snapshot.system.0 = true;
    assert!(crate::skin::native(&snapshot).dark);
}

#[test]
fn installed_view_changes_preserve_original_indices() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("modules.json");
    let mut s = Snapshot::default();
    for (ids, expected, selected) in [
        (vec!["radar","list","grid"], vec![0,1,2], 1),
        (vec!["radar","grid"], vec![0,2], 0),
        (vec!["grid"], vec![2], 2),
        (vec!["radar"], vec![0], 0),
    ] {
        nekodrop_core::modules::save_enabled_modules(&file, &ids).unwrap();
        s.sync_views(&load_enabled_modules(&file), "list");
        assert_eq!((s.views.clone(),s.view),(expected,selected));
    }
}

#[test]
fn finder_switch_and_tray_follow_module_changes() {
    use nekodrop_core::{modules::save_enabled_modules, settings::Settings};
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("modules.json");
    let mut editor = crate::Ui::new(&["qa".into(), "--settings".into()]);
    for (version, installed, saved, enabled) in [
        (1, false, true, false),
        (2, true, false, false),
        (3, true, true, true),
        (4, false, true, false),
        (5, true, false, false),
    ] {
        let mut ids = vec![Modules::VIEW_RADAR];
        if installed { ids.push(Modules::FINDER); }
        save_enabled_modules(&file, &ids).unwrap();
        let mut state = Snapshot { version, ..Default::default() };
        state.sync_modules(&load_enabled_modules(&file), saved);
        assert_eq!(state.finder_installed, installed);
        assert_eq!(state.finder_look, enabled);
        let raw = Settings { finder_look: saved, ..Default::default() };
        assert_eq!(crate::shell::snapshot(&raw, &state).finder_look, enabled);
        if version == 3 { editor.finder_look = true; }
        editor.apply(state);
        assert_eq!(editor.finder_look, enabled);
    }
}

// Keep only allow-listed stages and numeric progress in memory. No peer,
// filename, raw worker log, transfer ID or account data goes into this section.
#[derive(Default)]
struct TransferTrace {
    entries: std::collections::VecDeque<(u64, String, &'static str, u64, u64)>,
}
impl TransferTrace {
    fn record(&mut self, frame: &Value) {
        let Some(protocol @ ("airdrop" | "quickshare" | "localsend" | "mta" | "mtav1" | "huaweishare" | "xiaomi" | "xiaomi-lyra"))
            = frame["protocol"].as_str() else { return };
        let d = &frame["data"];
        let stage = match frame["event"].as_str() {
            Some("protocol.started") => "started",
            Some("protocol.log") if protocol == "xiaomi-lyra" => {
                let line = d["line"].as_str().unwrap_or_default();
                if !line.starts_with("Lyra receiver ") { return; }
                if line.contains("did not reach UDP port") {
                    "rx-udp-timeout"
                } else if line.contains("did not ask for a media port") {
                    "rx-port-timeout"
                } else if line.contains("did not finish signing in") {
                    "rx-auth-timeout"
                } else {
                    "rx-setup-error"
                }
            }
            Some("protocol.event") => match d["event"].as_str() {
                Some("asked") => "offered",
                Some("incoming") => "rx",
                Some("stored") => "stored",
                Some("lost") => "lost",
                Some("send") => match d["state"].as_str() {
                    Some("sending") => "tx",
                    Some("asking") => "asking",
                    Some("sent" | "done") => "sent",
                    Some("failed") => "failed",
                    Some("declined") => "declined",
                    Some("cancelled") => "cancelled",
                    _ => return,
                },
                _ => return,
            },
            _ => return,
        };
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default().as_millis() as u64;
        if matches!(stage, "tx" | "rx") && self.entries.back().is_some_and(|(t, p, s, _, _)|
            p == protocol && *s == stage && now.saturating_sub(*t) < 1000) { return; }
        if self.entries.len() >= 256 { self.entries.pop_front(); }
        self.entries.push_back((now, protocol.to_owned(), stage,
            d["done"].as_u64().unwrap_or(0), d["total"].as_u64().unwrap_or(0)));
    }
    fn report(&self) -> String {
        use std::fmt::Write;
        let mut text = String::from("Recent transfers: unix_ms protocol stage bytes total\n");
        for (t, p, s, n, total) in &self.entries {
            let _ = writeln!(text, "{t} {p} {s} {n} {total}");
        }
        text
    }
}

#[test]
fn transfer_report_is_bounded_and_excludes_private_data() {
    let mut trace = TransferTrace::default();
    for _ in 0..300 {
        trace.record(&json!({"event":"protocol.event","protocol":"xiaomi-lyra","data":
            {"event":"asked","name":"private","files":["private"],"total":101}}));
    }
    trace.record(&json!({"event":"protocol.log","protocol":"xiaomi-lyra","data":
        {"line":"Lyra receiver private: the phone did not reach UDP port 7777"}}));
    for (message, stage) in [
        ("the phone did not ask for a media port", "rx-port-timeout"),
        ("the phone did not finish signing in", "rx-auth-timeout"),
        ("other error", "rx-setup-error"),
    ] {
        trace.record(&json!({"event":"protocol.log","protocol":"xiaomi-lyra","data":
            {"line":format!("Lyra receiver private: {message}")}}));
        assert_eq!(trace.entries.back().unwrap().2, stage);
    }
    assert_eq!(trace.entries.len(), 256);
    let report = trace.report();
    assert!(!report.contains("private"));
    assert!(report.contains("xiaomi-lyra offered 0 101"));
    assert!(report.contains("rx-udp-timeout"));
}

#[test]
fn speed_log_excludes_private_engine_events() {
    assert!(speed_metric("2026-12-16 10:10:01,001 INFO AirDrop TX bytes=42 upload_ms=1 ack_ms=2 upload_MiB_s=0.1 total_MiB_s=0.1"));
    assert!(speed_metric("2026-12-16 10:10:01,001 INFO AirDrop RX bytes=42 receive_ms=1 finish_ms=2 ack_ms=0 receive_MiB_s=0.1"));
    assert!(!speed_metric("2026-12-16 INFO receiving as device into folder"));
    assert!(!speed_metric(" INFO AirDrop TX bytes=7\nprivate"));
}

fn speed_metric(line: &str) -> bool {
    line.len() <= 256 && (line.contains(" INFO AirDrop TX bytes=") || line.contains(" INFO AirDrop RX bytes="))
        && line.bytes().all(|b| b.is_ascii_alphanumeric() || b" -_=:,.".contains(&b))
}

// Listening is controlled by Discoverable. Searching for send targets is
// independent: no search on a tray-only launch, and no teardown between
// quick panel visits or in the middle of a transfer (3.2.0 StopLookingLater).
#[derive(Default)]
struct Browse {
    panel: bool,
    stop_at: Option<std::time::Instant>,
}
impl Browse {
    fn update(&mut self, on: bool, visible: bool, now: std::time::Instant) {
        if on {
            self.stop_at = None;
        } else {
            let hold = if self.panel { 90 } else { 0 };
            self.stop_at.get_or_insert(now + Duration::from_secs(hold));
        }
        self.panel = visible;
    }

    fn should_stop(&mut self, idle: bool, now: std::time::Instant) -> bool {
        if idle && self.stop_at.is_some_and(|at| now >= at) {
            self.stop_at = None;
            return true;
        }
        false
    }
}

#[test]
fn search_lifetime_is_not_receiver_lifetime() {
    let mut b = Browse::default();
    let now = std::time::Instant::now();
    assert!(!b.panel && b.stop_at.is_none());
    b.update(true, true, now);
    b.update(false, false, now);
    assert!(!b.should_stop(true, now + Duration::from_secs(89)));
    b.update(true, true, now + Duration::from_secs(89));
    assert!(!b.should_stop(true, now + Duration::from_secs(91)));
    b.update(false, false, now + Duration::from_secs(92));
    assert!(!b.should_stop(false, now + Duration::from_secs(183)));
    assert!(b.should_stop(true, now + Duration::from_secs(184)));
    b.update(true, false, now);
    b.update(false, false, now);
    assert!(b.should_stop(true, now)); // explicit short discovery
}

async fn run(
    core: CoreRuntime,
    mut rx: mpsc::UnboundedReceiver<Action>,
    out: &Mutex<Snapshot>,
    mut events: tokio::sync::broadcast::Receiver<Value>,
) -> Result<(), String> {
    let mut previous = core.settings().map_err(err)?;
    if previous
        .plugin_settings
        .as_ref()
        .is_some_and(|m| !m.is_empty())
    {
        let store = nekodrop_core::modules::ModuleSettingsStore::new(
            core.paths().settings.with_file_name("module-settings"),
        );
        if store.migrate_from_settings(
            &mut previous,
            nekodrop_win_platform::dpapi_cipher().as_ref(),
        ) {
            core.update_settings(&json!({"PluginSettings":null}))
                .map_err(err)?;
        }
    }
    let d = Arc::new(Desktop {
        plugin_ui: Mutex::default(),
        accounts: Default::default(),
        catalog: Default::default(),
        core,
        staged: Mutex::default(),
    });

    let mut tr = transfers::Transfers::default();
    let mut race = race::Bridge::default();
    let (race_tx,mut race_rx)=mpsc::unbounded_channel();
    let identity_dir=d.core.paths().settings.with_file_name("appleid");
    let mut renewal=renewal::Renewal::new(std::time::Instant::now());
    let (identity_tx,mut identity_rx)=mpsc::unbounded_channel();
    let mut send_visible=false;
    let mut dispatch=None;
    let mut settings = d.core.settings().map_err(err)?;
    L::use_lang(&settings.language);
    tr.reconcile(&d.core, &settings);
    let mut browse = Browse::default();
    let mut radio = crate::radio::Radio::new(d.core.service_link().is_some());
    radio.configure(&d.core, &settings, false);
    if let Some(link) = d.core.service_link() {
        link.request_status().await;
    }
    let module_file = d.core.paths().plugins.with_file_name("modules.json");
    let mut modules = load_enabled_modules(&module_file);
    let mut s = Snapshot {
        themes: Arc::new(d.themes()),
        system: crate::skin::system(),
        materials: crate::material::supported(),
        reduced_motion: !crate::motion::enabled(),
        ..Snapshot::default()
    };
    s.sync_modules(&modules, settings.finder_look);
    // The public service event is sanitized for plugins. Only the local UI
    // may subscribe to the private SSID, scan and saved-network snapshots.
    let mut station = d.core.service_link().map(|l| l.subscribe_state());
    if let Some(rx) = &mut station {
        s.wifi = rx.borrow_and_update().clone().unwrap_or_default();
    }
    #[cfg(test)]
    let fixture = std::env::var_os("NEKODROP_TEST_ROOT")
        .map(std::path::PathBuf::from)
        .filter(|p| {
            p.join("test-fixture").is_file()
                && p.join("station.json").is_file()
                && station.is_none()
        });
    #[cfg(test)]
    if let Some(dir) = fixture.clone() {
        // Exercise the very same private watch channel as ServiceLink.
        let (tx, rx) = tokio::sync::watch::channel(None);
        station = Some(rx);
        tokio::spawn(async move {
            while !tx.is_closed() {
                if let Some(raw) = std::fs::read(dir.join("station.json"))
                    .ok()
                    .and_then(|v| serde_json::from_slice::<Value>(&v).ok())
                {
                    tx.send_if_modified(|prev| {
                        if prev.as_ref() == Some(&raw) {
                            false
                        } else {
                            *prev = Some(raw);
                            true
                        }
                    });
                }
                tokio::time::sleep(Duration::from_millis(80)).await;
            }
        });
    }
    let mut yielded = std::collections::HashSet::<String>::new();
    let mut air_active = false;
    let mut mtav1_hold = false;
    let mut requests = tokio::task::JoinSet::new();
    let mut recent = TransferTrace::default();
    let mut check_receiver = tokio::time::interval(Duration::from_secs(60));
    check_receiver.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    let mut repair: Option<tokio::task::AbortHandle> = None;
    let mut tick = tokio::time::interval(Duration::from_millis(40));
    tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    let (mut dirty, mut history, mut counter) = (true, true, 0u64);
    let (results, mut updates) = mpsc::unbounded_channel::<Input>();
    let mut pending: Option<updater::Release> = None;
    let mut updating = false;
    let mut timer = tokio::time::interval_at(
        tokio::time::Instant::now() + Duration::from_secs(60),
        Duration::from_secs(6 * 3600),
    );
    timer.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    let mut access = mcp::Access::default();
    access.init(&d,&mut s.mcp);
    enum Input {
        Identity(bool,bool,bool),
        Updated(String, Option<updater::Release>),
        Progress(updater::DownloadProgress),
        Command(Option<Action>),
        Frame(Result<Value, tokio::sync::broadcast::error::RecvError>),
        Tick,
        Radio(crate::radio::Signal),
    }
    loop {
        let input = tokio::select! {
                 Some(_)=requests.join_next(), if !requests.is_empty()=>continue,
                 _=check_receiver.tick(), if settings.xiaomi_share_on=>{
                     // A successful sender sign-in may still lack a receiver certificate.
                     // Registration is rate limited by ensure_receive. Never race a QR login.
                     if repair.as_ref().is_some_and(|task| !task.is_finished()) { continue; }
                     let desk = d.clone();
                     repair = Some(requests.spawn(async move {
                         let Ok(slot) = desk.accounts.xiaomi.try_lock() else { return };
                         if slot.is_none() && desk.core.module_enabled(Modules::XIAOMI) {
                             let _ = nekodrop_core::xiaomi_account::XiaomiLyraAccountManager::ensure_receive().await;
                         }
                     }));
                     continue;
                 },
                 call=access.next()=>{
                    if let Some(call)=call { access.answer(call,&mut s,&d,&recent,!tr.finished(),&events); }
                    else { access.revoke(&d,&mut s.mcp);access.configure(&mut s.mcp,false,false);s.mcp.failed=true; }
                    dirty=true;
                    continue;
                 }
                 cmd=rx.recv()=>Input::Command(cmd),
                 Some(msg)=race_rx.recv()=>Input::Command(Some(Action::Race(msg))),
                 Some(event)=identity_rx.recv()=>event,
                 Some(event)=updates.recv()=>event,
                 _=timer.tick()=>{if !settings.check_updates||updating||pending.is_some(){continue} Input::Command(Some(Action::BackgroundCheck))},
                 ev=events.recv()=>Input::Frame(ev),
                 _=tick.tick()=>Input::Tick,
        Some(sig)=radio.events.recv()=>Input::Radio(sig),
               };
        if let Input::Frame(Ok(v)) = &input {
            recent.record(v);
            if s.mcp.enabled{access.observe(v);}
        }
        match input {
            Input::Identity(automatic,changed,pending)=>{
                let now=std::time::Instant::now();
                if automatic{
                    renewal.finish(now,settings.apple_id_on,&identity_dir,changed);
                }else{
                    if pending{renewal.retry(now)}
                    renewal.reload|=changed;
                }
                s.identity_revision+=1;
                dirty=true;
            }
            Input::Progress(p) => {
                if let Some(download) = &mut s.download {
                    download.aim(p.percent, std::time::Instant::now());
                    s.update_status = if p.percent == 100 {
                        L::t("update.verifying")
                    } else if p.percent > 0 {
                        format!("{} · {:.1} MB/s", L::f("store.downloadingPct",
                            &[&download.tag, &p.percent]), p.bytes_per_second as f64 / 1_000_000.)
                    } else {
                        L::f("store.downloading", &[&download.tag])
                    };
                    dirty = true;
                }
            }
            Input::Updated(msg, r) => {
                updating = false;
                if r.is_some() {
                    s.download = None;
                } else if let Some(download) = &mut s.download {
                    download.finished = true;
                }
                s.update_status = msg;
                s.update_preview = r.as_ref().is_some_and(|r| r.preview);
                s.update_tag = r.as_ref().map(|r| r.tag.clone());
                pending = r;
                dirty = true;
            }
            Input::Radio(sig) => radio.handle(sig, &d.core, tr.is_looking()).await,
            Input::Command(cmd) => {
                let Some(cmd) = cmd else { break };
                dirty = true;
                s.error.clear();
                match cmd {
                    Action::App(slot,rev,id,values)=>{
                        if let Ok((owner,msg))=s.apps.dispatch(slot,rev,&id,&values){
                            if !d.core.page_command(owner,&msg){s.error="插件页面已失效，请重新打开".into();}
                        }
                    }
                    Action::Race(msg)=>{
                        if let Err(e)=race.action(&d,&mut s,msg,&race_tx){
                            race.fail(&d,&mut s,e);
                        }
                    }
                    Action::Mcp(on,write)=>{
                        access.set_access(&d,&mut s.mcp,on,write);
                    }
                    Action::McpDuration(i)=>access.grant(&d,&mut s.mcp,i),
                    Action::McpSave(reset)=>{
                        s.mcp.failed=access.profile(&d,&s,None,reset,!tr.finished()).is_err();
                    }
                    Action::McpImport(file)=>{
                        s.mcp.failed=access.profile(&d,&s,Some(file),false,!tr.finished()).is_err();
                    }
                    Action::McpTune(tune)=>{
                        s.mcp.tune=s.mcp.write && tune;
                        if !s.mcp.tune {access.restore(&d);}
                    }
                    Action::Stop => break,
                    Action::Request("hardware_options",args,tx)=>{
                        let result=(||->Reply{
                            for command in args.as_array().ok_or_else(|| L::t("set.card.missingOptions"))? {
                                if command["do"]=="experiment-transfer"{
                                    access.experiment(&d,&s.wifi,command,!tr.finished()).map_err(|_|L::t("mcp.invalid"))?;
                                    continue
                                }
                                #[cfg(test)]
                                if fixture.is_some(){println!("QA hardware {command}");continue;}
                                let link=d.core.service_link().filter(|v|v.is_connected()).ok_or_else(|| L::t("status.noService"))?;
                                if !link.try_send_command(command.clone()){return Err(L::t("mode.notSent"))}
                            }
                            Ok(Value::Null)
                        })();
                        let _=tx.send(result);
                    }
                    Action::PluginAction(args) => {
                        if let Err(e) = d.plugin_action(&args) {s.error=e;}
                    }
                    Action::PluginAnswer(args) => {
                        if let Err(e) = d.answer_plugin_dialog(&args).await {s.error=e;}
                    }
                    // Serialize edits in the same order as focus changes. A close
                    // after editing must not cancel a pending write.
                    Action::Request("save_plugin_setting", args, tx) => {
                        let result = d.save_option(&args, tr.is_looking());
                        match &result {
                            Err(e) => s.error = e.clone(),
                            Ok(v) => {
                                if let Some(warning) = v["warning"].as_str() {
                                    s.error = warning.to_owned();
                                }
                            }
                        }
                        let _ = tx.send(result);
                    }
                    Action::Request(name, args, mut tx) => {
                        let desktop = d.clone();
                        let notify=identity_tx.clone();
                        requests.spawn(async move {
                            tokio::select! {
                                biased;
                                _=tx.closed(), if !matches!(name, "remove_plugin" | "install_plugin_file" | "install_store_plugin" | "update_all_plugins" | "set_builtin_modules")=>{},
                                result=desktop.call(name,&args)=>{
                                    if let Ok(value)=&result {
                                        if matches!(name,"appleid_refresh"|"appleid_sign_in"|"appleid_submit_2fa"|"mac_import_apply"|"appleid_import_contacts_vcf"|"appleid_sign_out")
                                            && value["phase"]!="needs_2fa"{
                                            let pending=value["phase"]=="signing_in";
                                            let reload=!pending && name!="appleid_sign_out" && !(name=="appleid_import_contacts_vcf" && value==0);
                                            let _=notify.send(Input::Identity(false,reload,pending));
                                        }
                                    }
                                    let _=tx.send(result);
                                }
                            }
                        });
                    }
                    action @ (Action::Update(_) | Action::BackgroundCheck) => {
                        let automatic = matches!(action, Action::BackgroundCheck);
                        let tag = if let Action::Update(v) = action {
                            v
                        } else {
                            None
                        };
                        let skipped = settings.skip_version.clone();
                        if updating {
                            continue;
                        }
                        let tx = results.clone();
                        if let Some(tag) = tag {
                            let Some(r) = pending.take().filter(|r| {
                                r.tag == tag && (!r.preview || settings.preview_updates)
                            }) else {
                                s.update_tag = None;
                                s.update_status = L::t("update.channelChanged");
                                continue;
                            };
                            s.update_tag = None;
                            s.update_status = L::f("store.downloading", &[&tag]);
                            s.download = Some(crate::motion::Download::new(tag, std::time::Instant::now()));
                            let folder = d.core.paths().settings.with_file_name("updates");
                            let source = settings.update_source.clone();
                            let delete = settings.delete_installer_after_install;
                            let show = settings.update_launch == "window";
                            tokio::spawn(async move {
                                let result = async {
                                    let path = updater::download_verified_installer(
                                        &r, &source, &folder, Some(&|p| {
                                            let _ = tx.send(Input::Progress(p));
                                        }),
                                    )
                                    .await?;
                                    if !updater::verify_file_sha256(&path, &r.sha256)
                                        .map_err(err)?
                                    {
                                        return Err(L::t("update.verifyFailed"));
                                    }
                                    launch_update(&path, delete, show)
                                }
                                .await;
                                let (msg, release) = match result {
                                    Ok(()) => (L::t("update.installerStarted"), None),
                                    Err(e) => (format!("{}: {e}", L::t("update.failed")), Some(r)),
                                };
                                let _ = tx.send(Input::Updated(msg, release));
                            });
                        } else {
                            s.download = None;
                            s.update_status = L::t("update.checking");
                            let preview = settings.preview_updates;
                            tokio::spawn(async move {
                                let result = updater::check_updates(
                                    preview,
                                    &updater::default_update_cache_path(),
                                )
                                .await;
                                let response = match (result.status, result.release) {
                                    (updater::CheckStatus::Available, Some(r))
                                        if automatic && r.version.to_string() == skipped =>
                                    {
                                        (L::t("update.skipped"), None)
                                    }
                                    (updater::CheckStatus::Available, Some(r)) => {
                                        let key = if r.preview { "update.barPreview" } else { "update.bar" };
                                        (L::f(key, &[&r.version]), Some(r))
                                    }
                                    (updater::CheckStatus::UpToDate, _) => {
                                        (L::t("update.none"), None)
                                    }
                                    (updater::CheckStatus::RateLimited, _) => {
                                        (L::t("update.rateLimited"), None)
                                    }
                                    _ => (L::t("update.checkFailed"), None),
                                };
                                let _ = tx.send(Input::Updated(response.0, response.1));
                            });
                        }
                        updating = true;
                        s.update_tag = None;
                    }
                    Action::Delete(key) => {
                        let mut rows = d.core.history();
                        if let Some(id) = key {
                            rows.retain(|r| r.id != id)
                        } else {
                            rows.clear()
                        }
                        if let Err(e) = d.core.save_history(&rows) {
                            s.error = e.to_string()
                        }
                        history = true;
                    }
                    Action::Foreground(active) => {
                        tr.set_foreground(active);
                        if active && browse.panel { tr.wake_empty_radar(&d.core); }
                    }
                    Action::Transfer("answer_toast", mut args) => {
                        if let Some(id) = args["token"].as_str().and_then(|t| tr.pending_token(t)) {
                            args["requestId"] = json!(id);
                            if let Err(e) = tr.command(&d, "answer_request", &args) {
                                s.error = e;
                            }
                        }
                    }
                    Action::Look(on, visible) => {
                        let resuming = visible && !browse.panel && tr.is_looking();
                        browse.update(on, visible, std::time::Instant::now());
                        if on {
                            tr.look(&d.core, true);
                            radio.look(true);
                            if resuming { tr.wake_empty_radar(&d.core); }
                        }
                        if let Some(link) = d.core.service_link() {
                            link.set_panel_visible(visible).await;
                            if on {
                                link.wake().await;
                            }
                        }
                    }
                    Action::Dismiss => { s.error.clear(); }
                    Action::Transfer("send_to_devices",args) if s.race["dir"]==0
                        && race.matches_staged(&d,&s,&args)
                        && !tr.race_recipient(&args["deviceIds"],s.race["protocol"].as_str().unwrap_or(""))=>{
                            s.error="请选择一台使用本轮竞速协议的设备".into();
                        }
                    Action::Transfer(name, args) => match tr.command(&d, name, &args) {
                        Ok(_) => {
                            if name == "send_to_devices" && args["files"].is_null() {
                                d.staged.lock().unwrap().clear()
                            }
                        }
                        Err(e) => s.error = e,
                    },
                    Action::Unstage(path) => {
                        tr.cancel_defaults();
                        d.staged.lock().unwrap().retain(|v| v != &path)
                    },
                    Action::Skip(tag) => {
                        if let Some(r) = pending.as_ref().filter(|r| r.tag == tag) {
                            if let Err(e) = d
                                .core
                                .update_settings(&json!({"SkipVersion":r.version.to_string()}))
                            {
                                s.error = e.to_string()
                            } else {
                                s.update_tag = None;
                                s.update_status.clear();
                                pending = None;
                            }
                        }
                    }
                    Action::Explorer(files,automatic)=>{
                        tr.merge_batch(&mut d.staged.lock().unwrap(),files);
                        dispatch=(automatic && !s.finder_look && !settings.default_devices.is_empty())
                            .then(||(tr.batch,std::time::Instant::now()+Duration::from_millis(260)));
                    }
                    Action::SendVisible(on)=>{
                        send_visible=on;
                        if !on {dispatch=None;tr.cancel_defaults();}
                    }
                    Action::Stage(files) => {
                        tr.cancel_defaults();
                        if files.is_empty() {
                            s.error = L::t("clip.nothingToSend")
                        } else {
                            let mut staged = d.staged.lock().unwrap();
                            for path in files {
                                if !staged.contains(&path) {
                                    staged.push(path)
                                }
                            }
                        }
                    }
                    Action::Report => {
                        let status = d.core.status();
                        let trace = recent.report();
                        let xiaomi = settings.xiaomi_share_on;
                        let wifi_diag: Vec<String> = [
                            ("wifiError", s.wifi["wifiError"].as_str()),
                            ("detail", s.wifi["detail"].as_str()),
                            ("concurrentFallback", s.wifi["concurrentFallback"].as_str()),
                        ]
                        .into_iter()
                        .filter_map(|(k, v)| v.filter(|s| !s.is_empty()).map(|s| format!("{k}: {s}")))
                        .collect();
                        requests.spawn(async move {
                            let Some(file) = rfd::AsyncFileDialog::new()
                                .set_file_name("nekodrop-diagnostics.txt")
                                .save_file()
                                .await
                            else {
                                return;
                            };
                            use nekodrop_core::xiaomi_account::XiaomiLyraAccountManager as Lyra;
                            let receiver = if !xiaomi { "off" } else if Lyra::try_load_receive().is_some() {
                                "ready"
                            } else if Lyra::try_load().is_some() { "missing" } else { "signed-out" };
                            let extra = if wifi_diag.is_empty() {
                                String::new()
                            } else {
                                format!("{}\n", wifi_diag.join("\n"))
                            };
                            let report = format!(
                                "NekoDrop {}\n{}\n{extra}Lyra receiver: {receiver}\n{trace}\n{}",
                                nekodrop_core::APP_VERSION,
                                status,
                                nekodrop_win_platform::ble::scan_mta_diagnostics()
                                    .await
                                    .text
                            );
                            if let Err(e) = tokio::fs::write(file.path(), report).await {
                                rfd::AsyncMessageDialog::new()
                                    .set_title(L::t("report.saveFailed"))
                                    .set_description(e.to_string())
                                    .show()
                                    .await;
                            }
                        });
                    }
                    Action::Clear => {tr.cancel_defaults();d.staged.lock().unwrap().clear()},
                    Action::Service(v) => {
                        if v["do"]=="card-manual"||v["do"]=="cards"{s.card_message.clear();}
                        #[cfg(test)]
                        if fixture.is_some() {
                            if v["do"]=="cards"{
                                if let Ok(data)=std::fs::read(fixture.as_ref().unwrap().join("cards.json")){
                                    s.cards=serde_json::from_slice(&data).unwrap();
                                }
                            }
                            if v["do"]=="card-manual"{s.card_message=L::t(if v["model"]=="wrong"{"set.card.mismatch"}else{"set.card.applied"});}
                            let mut safe = v.clone();
                            if let Some(password) = safe.as_object_mut().unwrap().remove("password")
                            {
                                safe["fixturePasswordMatches"] = json!(password == "Test12345");
                            }
                            if safe["do"] == "wifi-connect"
                                && safe["ssid"] == "NeedsPassword"
                                && safe["fixturePasswordMatches"].is_null()
                            {
                                s.wifi_reply = (
                                    s.wifi_reply.0 + 1,
                                    json!({"ssid":"NeedsPassword","error":"password needed"}),
                                );
                            }
                            println!("QA station {safe}");
                            continue;
                        }
                        #[cfg(test)]
                        if v["do"] == "mode" {
                            println!("QA service dispatch {v}")
                        }
                        if !d
                            .core
                            .service_link()
                            .is_some_and(|l| l.is_connected() && l.try_send_command(v))
                        {
                            s.error = L::t("status.noService")
                        }
                    }
                    Action::Settings(patch) => match d.core.update_settings(&patch) {
                        Ok(()) => {}
                        Err(e) => s.error = e.to_string(),
                    },
                }
            }
            Input::Frame(ev) => match ev {
                Ok(v) => match v["event"].as_str().unwrap_or("") {
                    "protocol.log" if v["protocol"] == "airdrop" => {
                        if let Some(line) = v["data"]["line"].as_str().filter(|line| speed_metric(line)) {
                            if s.mcp.enabled {access.sample(line,&s.wifi);}
                            let file = d.core.paths().settings.with_file_name("airdrop-speed.log");
                            let line = format!("{} {} mta={} quickshare={}\n",
                                nekodrop_core::APP_VERSION, line, settings.mta_on, settings.quick_share_on);
                            requests.spawn_blocking(move || {
                                use std::io::Write;
                                if file.metadata().is_ok_and(|m| m.len() >= 1024 * 1024) {
                                    let _ = std::fs::rename(&file, file.with_extension("log.old"));
                                }
                                if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(file) {
                                    let _ = f.write_all(line.as_bytes());
                                }
                            });
                        }
                    }
                    "plugin.call" if v["data"]["name"]=="set_page"=>{
                        let data=&v["data"];
                        let owner=v["protocol"].as_str().unwrap_or("");
                        let outcome=(||->Result<(),String>{
                            let id=owner.strip_prefix("plugin:").ok_or("missing plugin id")?;
                            let installed=d.installed()?;
                            let item=installed.iter().find(|p|p["enabled"]==true&&p["id"]==id&&
                                p["grantedPermissions"].as_array().is_some_and(|a|a.iter().any(|k|k=="ui-bar"))).ok_or("inactive app")?;
                            s.apps.mount(owner,item["name"].as_str().unwrap_or(id),&data["args"]["page"],false)
                        })();
                        let _=d.core.protocol("plugin.reply",&json!({"protocol":owner,"id":data["id"],"ok":outcome.is_ok(),"error":outcome.err()}));
                        dirty=true;
                    }
                    "plugin.call" if v["protocol"]==race::WORKER && v["data"]["name"]=="race_state"=>{
                        let data=&v["data"];
                        let _=d.core.protocol("plugin.reply",&json!({"protocol":race::WORKER,"id":data["id"],"ok":true}));
                        if let Err(e)=race.view(&d,&mut s,&data["args"]["view"]){race.fail(&d,&mut s,e);}
                        dirty=true;
                    }
                    "plugin.call" => {
                        // Mutating UI frames must preserve worker ordering. URL confirmation
                        // is the only call that can wait for the user inside the dispatcher.
                        if v["data"]["name"] == "open_url" {
                            let desk = d.clone();
                            requests.spawn(async move {desk.dispatch_plugin_call(&v, |_|Ok(())).await;});
                        } else {
                            d.dispatch_plugin_call(&v, |_|Ok(())).await;
                            dirty=true;
                        }
                    }
                    "protocol.stopped" | "protocol.failed" if v["protocol"].as_str().is_some_and(|id|id.starts_with("plugin:")) => {
                        s.apps.remove(v["protocol"].as_str().unwrap_or(""));
                        if v["protocol"]==race::WORKER{race.stop(&d,&mut s);}
                        d.plugin_ui.lock().unwrap().clear(v["protocol"].as_str().unwrap());
                        if v["event"]=="protocol.failed" {s.error=format!("{}: {}",v["protocol"],v["data"]["reason"].as_str().map(str::to_owned).unwrap_or_else(|| L::t("err.startFailed")));}
                        dirty=true;
                    }
                    "protocol.stopped" if v["protocol"] == "airdrop" => {
                        tr.air_stopped();
                        dirty = true;
                    }
                    "protocol.stopped" if v["protocol"] == "mtav1" => {
                        tr.clear_mtav1_holds();
                        dirty = true;
                    }
                    "protocol.started" => {
                        if v["protocol"]=="quickshare"{ radio.proxy(&d.core); }
                        access.buffers.started(v["protocol"].as_str().unwrap_or_default(),&d);
                    }

                    "protocol.event" => {
                        if v["protocol"] == "quickshare" && v["data"]["event"] == "bt_ready" {
                            radio.ready(&settings, &v["data"])
                        }
                        // An offer is already activity. Cancel a pending on-demand
                        // hand-back before waiting for a decision or an upload.
                        if v["protocol"] == "airdrop" && (v["data"]["event"] == "asked"
                            || v["data"]["event"] == "send" && v["data"]["state"] == "asking")
                        {
                            if let Some(link) = d.core.service_link() { link.touch().await; }
                        }
                        if race.active() {
                            if let Err(e)=race.observe(&d,&mut s,&tr,&v,&race_tx){race.fail(&d,&mut s,e);}
                        }
                        if let Err(e) = tr.event(&d.core, &v) {
                            s.error = e
                        }
                        if modules.has(Modules::XIAOMI) {
                            crate::xiaomi_share::pairing_ready(&v);
                        }
                        let data = &v["data"];
                        if data["event"] == "stored" {
                            s.stored = Some(std::time::Instant::now());
                        }
                        history |= matches!(data["event"].as_str(), Some("stored" | "lost"))
                            || data["event"] == "send"
                                && !matches!(
                                    data["state"].as_str(),
                                    Some("sending" | "asking" | "progress" | "finishing")
                                );
                        dirty = true;
                    }
                    "settings.changed" | "plugins.changed" => {
                        if v["event"]=="plugins.changed" {
                            modules = load_enabled_modules(&module_file);
                            if !modules.has(Modules::XIAOMI) {
                                crate::xiaomi_share::reset_pairing();
                            }
                            let installed=d.installed().unwrap_or_default();
                            d.plugin_ui.lock().unwrap().retain_granted(&installed);
                            s.apps.retain(&installed);
                            if !s.race.is_null() && s.apps.find(race::WORKER).is_none(){race.stop(&d,&mut s);}
                        }
                        s.saved += 1;
                        s.themes = Arc::new(d.themes());
                        let was_enabled=settings.apple_id_on;
                        let was_listening = settings.discoverable;
                        let prev_language=settings.language.clone();
                        let was_xiaomi = settings.xiaomi_share_on;
                        settings = d.core.settings().map_err(err)?;
                        if !settings.xiaomi_share_on {
                            if let Some(task) = repair.take() { task.abort(); }
                        } else if !was_xiaomi {
                            check_receiver.reset_immediately();
                        }
                        // A stale preference must not activate Finder after removal or
                        // silently opt the user back in on a fresh installation.
                        if settings.finder_look && s.finder_installed != modules.has(Modules::FINDER) {
                            settings.finder_look = false;
                            if let Err(e) = d.core.update_settings(&json!({"FinderLook": false})) {
                                s.error = e.to_string();
                            }
                        }
                        s.sync_modules(&modules, settings.finder_look);
                        if settings.language != prev_language {
                            L::use_lang(&settings.language);
                        }
                        if !was_enabled && settings.apple_id_on {renewal.retry(std::time::Instant::now());}
                        tr.reconcile(&d.core, &settings);
                        radio.configure(&d.core, &settings, tr.is_looking());
                        if !was_listening && settings.discoverable {
                            if let Some(link) = d.core.service_link() { link.wake().await; }
                        }
                        dirty = true
                    }
                    "protocol.failed" => {
                        s.error = format!(
                            "{}: {}",
                            v["protocol"].as_str().unwrap_or(""),
                            v["data"]["reason"].as_str().map(str::to_owned).unwrap_or_else(|| L::t("err.startFailed"))
                        );
                        dirty = true
                    }
                    "service.cards" => {
                        s.cards = v["data"].clone();
                        dirty = true
                    }
                    "service.card-manual" => {
                        s.card_message = L::t(
                            if v["data"]["error"].as_str().unwrap_or_default().is_empty() {
                                "set.card.applied"
                            } else {
                                "set.card.mismatch"
                            },
                        );
                        dirty = true
                    }
                    "service.wifi-connect" => {
                        s.wifi_reply = (s.wifi_reply.0 + 1, v["data"].clone());
                        dirty = true
                    }
                    _ => {}
                },
                Err(tokio::sync::broadcast::error::RecvError::Closed) => break,
                Err(_) => {
                    access.gap(&d);
                    s.error = L::t("err.eventQueueFull");
                    history = true;
                    dirty = true
                }
            },
            Input::Tick => {
                race.poll(&d,&s);
                counter += 1;
                if s.download.as_ref().is_some_and(|d| d.settled(std::time::Instant::now())) {
                    s.download = None;
                    dirty = true;
                }
                if browse.should_stop(tr.finished(), std::time::Instant::now()) {
                    tr.look(&d.core, false);
                    radio.look(false);
                    dirty = true;
                }
                if renewal.start(std::time::Instant::now(),settings.apple_id_on,&identity_dir){
                    let path=identity_dir.clone();
                    let desktop=d.clone();
                    let notify=identity_tx.clone();
                    requests.spawn(async move{
                        let changed=renewal::refresh(&desktop,&path).await;
                        let _=notify.send(Input::Identity(true,changed,false));
                    });
                }
                if renewal.reload && tr.reload_identity(&d.core,&settings){
                    renewal.reload=false;
                    dirty=true;
                }
                if let Some((batch,due))=dispatch {
                    if send_visible && std::time::Instant::now()>=due {
                        dispatch=tr.poll_defaults(&d,batch).then(||(batch,std::time::Instant::now()+Duration::from_millis(400)));
                        dirty=true;
                    }
                }
                if let Some(rx) = &mut station {
                    if rx.has_changed().unwrap_or(false) {
                        let raw = rx.borrow_and_update().clone().unwrap_or_default();
                        if s.wifi != raw {
                            s.wifi = raw;
                            if race.mode_changed(&s) {
                                race.fail(&d, &mut s, "网络模式发生变化，请重跑".into());
                            }
                            dirty = true;
                        }
                    }
                }
                if counter % 50 == 1 || dirty && s.wifi["wifi"] != "connected" {
                    let a = if cfg!(test) {
                        (String::new(), String::new())
                    } else {
                        let a = if s.wifi["wifi"] == "connected" {
                            nekodrop_core::networking::LanAddress::station(
                                s.wifi["stationTapId"].as_str(),
                            )
                            .map(|a| {
                                (
                                    a.ipv4.to_string(),
                                    a.gateway.map(|g| g.to_string()).unwrap_or_default(),
                                )
                            })
                            .unwrap_or_default()
                        } else {
                            Default::default()
                        };
                        a
                    };
                    if a != s.address {
                        s.address = a;
                        dirty = true;
                    }
                }
                if counter % 25 == 1 {
                    dirty |= access.expire(&mut s.mcp);
                    if !s.mcp.tune{access.restore(&d);}
                    access.buffers.tick(&d,s.mcp.tune);
                    if s.mcp.trial!=access.buffers.active(){s.mcp.trial=access.buffers.active();dirty=true;}
                    let system = crate::skin::system();
                    let materials = crate::material::supported();
                    let reduced_motion=!crate::motion::enabled();
                    dirty |= s.system != system || s.materials != materials || s.reduced_motion!=reduced_motion;
                    s.reduced_motion=reduced_motion;
                    s.materials = materials;
                    s.system = system;
                    dirty |= tr.sweep();
                    let status = d.core.status();
                    let protocols =
                        serde_json::from_value::<Vec<String>>(status["protocols"].clone())
                            .unwrap_or_default();
                    dirty |= s.protocols != protocols;
                    s.protocols = protocols;
                    s.online = !s.protocols.is_empty();
                    if counter % 250 == 1 && (browse.panel || tr.has_air_work()) {
                        if let Some(link) = d.core.service_link() {
                            link.touch().await;
                        }
                    }
                }
                if history {
                    s.history = Arc::new(d.core.history());
                    history = false;
                    dirty = true
                }
                if dirty {
                    {
                        let ui=d.plugin_ui.lock().unwrap();
                        (s.bars,s.peer_menu)=ui.snapshot();
                        s.tray_groups=ui.tray();
                        s.plugin_dialog=ui.dialog();
                    }
                    {
                        let mode = s.wifi["effectiveMode"]
                            .as_str()
                            .or_else(|| s.wifi["mode"].as_str());
                        tr.set_service_concurrent(mode == Some("concurrent"));
                    }
                    s.devices = tr.devices(&settings);
                    s.default_devices.clone_from(&settings.default_devices);
                    #[cfg(test)]
                    if let Ok(raw)=std::env::var("NEKODROP_QA_NEARBY"){
                        s.devices=serde_json::from_str(&raw).unwrap();
                    }
                    if !s.race.is_null(){
                        let enabled=tr.race_protocols();
                        if !enabled.as_array().is_some_and(|items| items.contains(&s.race["protocol"])){
                            if race.active(){race.fail(&d,&mut s,"所选协议已关闭，请重新选择".into());}
                            s.race["protocol"]=enabled[0].clone();
                        }
                        s.race["protocols"]=enabled;
                    }
                    s.files = d.staged.lock().unwrap().clone();
                    s.default_dispatch=tr.auto_status.clone();
                    s.hotkey=if settings.hotkey{settings.hotkey_keys.clone()}else{String::new()};
                    s.startup=settings.start_with_windows;
                    s.hotkey_keys=settings.hotkey_keys.clone();
                    s.global_hotkey=settings.hotkey;
                    s.folder = settings
                        .effective_save_folder()
                        .to_string_lossy()
                        .into_owned();
                    s.apply_appearance(&settings);
                    s.sort = settings.sort_received_files;
                    s.language = settings.language.clone();
                    s.sort_language = settings.sort_folder_language.clone();
                    s.contacts = settings.receive == "contacts";
                    s.auto_accept = settings.auto_accept_mode.clone();
                    s.original_media=settings.media_format=="original";
                    s.heic=settings.auto_convert_heic;
                    s.trusted=settings.always_accept.clone();
                    s.recent=settings.recent_senders.clone();
                    s.relay_on = settings.relay_on;
                    s.relay_label = if modules.has(Modules::RELAY) {
                        crate::quick::relay_label(&settings)
                    } else { String::new() };
                    let identity_changed={
                        let prev=out.lock().unwrap();
                        s.version==0 || s.saved!=prev.saved || s.identity_revision!=prev.identity_revision
                    };
                    if identity_changed{
                        s.apple_present=nekodrop_core::appleid::AppleIdentity::in_use(&identity_dir,settings.apple_id_on);
                    }
                    s.sync_views(&modules, &settings.device_view);
                    s.hub = match settings.hub_icon.as_str() {
                        "desktop" => 1,
                        "laptop" => 2,
                        _ => 0,
                    };
                    s.tray = usize::from(settings.tray_icon == "mono");
                    s.float_dock = settings.drag_float_dock.clone();
                    s.client_info = settings.apple_id_client_info.clone();
                    s.user_agent = settings.apple_id_user_agent.clone();
                    s.name = settings.device_name.clone();
                    s.options = vec![
                        settings.discoverable,
                        settings.local_send_on,
                        settings.quick_share_on,
                        settings.huawei_share_on,
                        settings.xiaomi_share_on,
                        settings.mta_on,
                        settings.show_transfer_speed,
                        settings.check_updates,
                        settings.preview_updates,
                        settings.delete_installer_after_install,
                        settings.apple_id_on,
                        settings.preserve_timestamps,
                        settings.auto_copy_received_text,
                        settings.drag_float_window,
                        modules.has(Modules::APPLE_ID_PLUS) && settings.apple_id_plus_on,
                        settings.mta_v1_on,
                        settings.apple_id_plus_no_header_fallback,
                        settings.apple_id_plus_app_password_contacts,
                    ];
                    s.version += 1;
                    if !s.race.is_null() || crate::mcp::installed() || access.buffers.saved() || s.mcp.buffers.is_null(){
                        s.mcp.buffers=access.buffers.summary();
                        s.mcp.saved=access.buffers.saved();
                        s.mcp.trial=access.buffers.active();
                    }
                    *out.lock().unwrap() = s.clone();
                    dirty = false
                }
            }
        }
        if dirty {
            let (air, mta_busy) = tr.radio_activity();
            let mtav1_busy = tr.mtav1_busy();
            radio.yield_ble(air);
            yielded.retain(|id| tr.yield_workers().any(|name| name == id));
            for name in tr.yield_workers() {
                let pause = air
                    && !(name == "mta" && mta_busy)
                    && !(name == "mtav1" && mtav1_busy);
                if pause != yielded.contains(name)
                    && d.core.protocol("protocol.yield", &json!({"protocol":name,"on":pause})).is_ok() {
                    if pause { yielded.insert(name.clone()); } else { yielded.remove(name); }
                }
            }
            if let Some(link) = d.core.service_link() {
                if mtav1_busy != mtav1_hold {
                    link.hold_radio(mtav1_busy).await;
                    mtav1_hold = mtav1_busy;
                }
                if air != air_active {
                    if air { link.touch().await; }
                    else if tr.finished() { link.transfer_done().await; }
                }
            }
            air_active = air;
        }
    }
    drop(radio);
    tr.look(&d.core, false);
    if let Some(link) = d.core.service_link() {
        if mtav1_hold {
            link.hold_radio(false).await;
        }
        link.set_panel_visible(false).await;
        link.client_quit(Duration::from_millis(750)).await;
    }
    requests.shutdown().await;
    Arc::try_unwrap(d)
        .map_err(|_| "desktop request still alive")?
        .core
        .shutdown()
        .await;
    Ok(())
}

#[cfg(test)]
#[test]
fn loopback() {
    use nekodrop_core::{
        persistence::AppPaths,
        protocols::{ProtocolSpec, Readiness, ShareProtocol},
        settings::Settings,
    };
    use nekodrop_localsend::{Config, Engine, tls::Identity};
    use std::fs;
    // Exercise the real TLS engines on ephemeral loopback sockets with no LAN advertisement.
    struct Adapter(Arc<Engine>,tokio::sync::broadcast::Sender<Value>);
    impl ShareProtocol for Adapter {
        fn apply(&self, _: &Settings) {}
        fn look(&self, _: bool) {}
        fn cancel(&self, id: &str) {
            self.0.cancel(id)
        }
        fn answer(&self, id: &str, accept: bool) {
            self.0.answer(id, accept)
        }
        fn send_files(&self, id: &str, peer: &str, files: &[String]) {
            self.0.send_files(id, peer, files);
        }
        fn submit(&self, v: &Value) -> Result<(), String> {
            let id = v["id"].as_str().unwrap_or_default();
            match v["do"].as_str().unwrap_or_default() {
                "buffers"=>{
                    let result=nekodrop_transfer::tuning::command("localsend",v);
                    self.1.send(json!({"event":"protocol.event","protocol":"localsend","data":result})).unwrap();
                }
                "look" => {}
                "answer" => self.answer(id, v["accept"] == true),
                "send" => self.send_files(
                    id,
                    v["peer"].as_str().unwrap(),
                    &serde_json::from_value::<Vec<String>>(v["files"].clone()).unwrap(),
                ),
                _ => return Err(format!("unexpected {v}")),
            }
            Ok(())
        }
    }
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().to_owned();
    let folder = root.join("inbox");
    fs::create_dir(&folder).unwrap();
    let data = root.join("profile");
    fs::create_dir(&data).unwrap();
    let identity = Identity::load(None).unwrap();
    let fingerprint = identity.fingerprint.clone();
    let (tx, rx) = mpsc::unbounded_channel();
    let out = Arc::new(Mutex::new(Snapshot::default()));
    let observer = out.clone();
    let rt = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(3)
        .enable_all()
        .build()
        .unwrap();
    rt.block_on(async move {
        let socket = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = socket.local_addr().unwrap().port();
        let (engine, mut wire) =
            Engine::new(Config::new("GPUI".into(), folder.clone()), identity, port);
        tokio::spawn(engine.clone().serve(socket));
        let (forward, events) = tokio::sync::broadcast::channel(1000);
        let changes=forward.clone();
        let status=forward.clone();
        tokio::spawn(async move {
            while let Some(data) = wire.recv().await {
                let _ = forward
                    .send(json!({"event":"protocol.event","protocol":"localsend","data":data}));
            }
        });
        let spec = ProtocolSpec {
            name: "localsend".into(),
            enabled: Box::new(|s| s.local_send_on),
            owns_peer: Box::new(|p| p.starts_with("ls:")),
            owns_request: Box::new(|p| p.starts_with("lsr:")),
            detect: Box::new(Readiness::yes),
            create: Box::new(move || Arc::new(Adapter(engine.clone(),status.clone()))),
            sends_urls: true,
            untrusted_names: true,
            resident: false,
        };
        let core = CoreRuntime::new(AppPaths::new(&data, &root), vec![spec]);
        core.update_settings(&json!({"Discoverable":false,"LocalSendOn":true,"SaveFolder":folder}))
            .unwrap();
        // Merge real settings events with this test's loopback-only protocol stream.
        let mut updates=core.subscribe();
        tokio::spawn(async move {
            while let Ok(event)=updates.recv().await {
                if event["event"]=="settings.changed" && changes.send(event).is_err(){break}
            }
        });
        let actor = tokio::spawn(async move { run(core, rx, &out, events).await });
        let bridge=if std::env::var_os("NEKODROP_MCP_LOOPBACK").is_some() {
            let (ready,started)=tokio::sync::oneshot::channel();
            let (done,finish)=tokio::sync::oneshot::channel();
            let commands=tx.clone();
            let state=observer.clone();
            let task=tokio::spawn(async move {mcp::exercise(&commands,&state,ready,finish).await});
            started.await.unwrap();
            Some((done,task))
        }else{None};
        tx.send(Action::Look(true, true)).unwrap();
        let result = tokio::time::timeout(Duration::from_secs(20), async {
            let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
            let mut cfg = Config::new("GPUI QA".into(), root.join("return"));
            cfg.take_all = true;
            let (peer, _events) = Engine::new(
                cfg,
                Identity::load(None).unwrap(),
                listener.local_addr().unwrap().port(),
            );
            let server = tokio::spawn(peer.clone().serve(listener));
            peer.remember(
                &json!({"alias":"GPUI","protocol":"https","port":port,"fingerprint":fingerprint}),
                "127.0.0.1".parse().unwrap(),
            )
            .unwrap();
            let wait = || tokio::time::sleep(Duration::from_millis(60));
            while !observer.lock().unwrap().online {
                wait().await
            }
            wait().await;
            let bytes = (0..131073).map(|i| (i % 251) as u8).collect::<Vec<_>>();
            let path = root.join("payload.bin");
            fs::write(&path, &bytes).unwrap();
            let first = peer.send_files(
                "qa-in",
                &fingerprint,
                &[path.to_string_lossy().into_owned()],
            );
            let req = loop {
                let v = observer
                    .lock()
                    .unwrap()
                    .devices
                    .iter()
                    .find_map(|v| v["ask"]["id"].as_str().map(str::to_owned));
                if let Some(id) = v {
                    let shell =
                        crate::shell::snapshot(&Default::default(), &observer.lock().unwrap());
                    assert_eq!(
                        nekodrop_win_shell::tray::tray_receive_status(&shell).0,
                        nekodrop_win_shell::tray::TrayReceiveState::Waiting
                    );
                    println!("GPUI TLS offer -> native waiting badge");
                    break id;
                }
                wait().await
            };
            tx.send(Action::Transfer(
                "answer_request",
                json!({"requestId":req,"accept":true}),
            ))
            .unwrap();
            first.await.unwrap();
            while !observer
                .lock()
                .unwrap()
                .history
                .iter()
                .any(|r| r.is_received() && !r.failed())
            {
                wait().await
            }
            assert_eq!(fs::read(folder.join("payload.bin")).unwrap(), bytes);
            println!("GPUI actor: receive + explicit accept + history + 131073 bytes verified");
            let id = observer
                .lock()
                .unwrap()
                .devices
                .iter()
                .find(|v| v["name"] == "GPUI QA" && v["forAsk"] == false)
                .unwrap()["id"]
                .clone();
            for pinned in [true,false] {
                tx.send(Action::Transfer("toggle_default_device",json!({"deviceId":id}))).unwrap();
                for _ in 0..50 {
                    if observer.lock().unwrap().devices.iter().any(|v| v["id"]==id && v["isDefault"]==pinned){break}
                    wait().await;
                }
                let state=observer.lock().unwrap();
                assert!(state.devices.iter().any(|v| v["id"]==id && v["isDefault"]==pinned));
                assert_eq!(state.default_devices.len(),usize::from(pinned));
                println!("GPUI TLS peer default={pinned}");
            }
            tx.send(Action::Stage(vec![path.to_string_lossy().into_owned()]))
                .unwrap();
            tx.send(Action::Transfer(
                "send_to_devices",
                json!({"deviceIds":[id]}),
            ))
            .unwrap();
            while !observer
                .lock()
                .unwrap()
                .history
                .iter()
                .any(|r| r.is_sent() && !r.failed())
            {
                wait().await
            }
            assert_eq!(fs::read(root.join("return/payload.bin")).unwrap(), bytes);
            let shell = crate::shell::snapshot(&Default::default(), &observer.lock().unwrap());
            assert_eq!(
                nekodrop_win_shell::tray::tray_receive_status(&shell).0,
                nekodrop_win_shell::tray::TrayReceiveState::Idle
            );
            println!(
                "GPUI actor: stage + send + history + 131073 bytes verified; native badge idle"
            );
            server.abort()
        })
        .await;
        if let Some((done,task))=bridge {done.send(()).unwrap();task.await.unwrap();}
        tx.send(Action::Stop).unwrap();
        actor.await.unwrap().unwrap();
        let s = observer.lock().unwrap();
        assert!(
            result.is_ok(),
            "timeout: {:?} {:?} {} {:?}",
            s.protocols,
            s.devices,
            s.error,
            s.history
        );
    })
}

// GUI fixture: only run in a child process with an explicit private profile. No service,
// system tray, shell registration, or actual user credentials are involved.
#[cfg(test)]
#[test]
#[ignore = "interactive window; requires NEKODROP_TEST_ROOT and isolated LOCALAPPDATA"]
fn upgrade_settings_window() {
    use nekodrop_core::persistence::AppPaths;
    let root = std::path::PathBuf::from(std::env::var_os("NEKODROP_TEST_ROOT").expect("test root"));
    let local = std::env::var_os("LOCALAPPDATA").unwrap();
    assert_eq!(root.join("profile").as_os_str(), local);
    assert!(root.join("test-fixture").is_file());
    let paths = AppPaths::new(&root.join("profile/nekodrop"), &root.join("app"));
    let (tx, rx) = mpsc::unbounded_channel();
    let data = Arc::new(Mutex::new(Snapshot::default()));
    let out = data.clone();
    let thread = std::thread::spawn(move || {
        tokio::runtime::Runtime::new().unwrap().block_on(async {
            let core = CoreRuntime::new(paths, vec![]);
            let events = core.subscribe();
            run(core, rx, &out, events).await.unwrap()
        })
    });
    let live = Live { tx, data };
    let l = live.clone();
    gpui::Application::new().run(move |cx| {
        cx.on_window_closed(|cx| {
            if cx.windows().is_empty() {
                cx.quit()
            }
        })
        .detach();
        let mut ui = super::Ui::new(&["qa".into(), "--settings".into()]);
        if std::env::var_os("NEKODROP_QA_NATIVE_MENU").is_some() {
            assert!(!std::env::current_exe().unwrap().with_file_name("nekodrop-service-rs.exe").exists());
            assert!(!std::env::current_exe().unwrap().with_file_name("nekodrop-engine.exe").exists());
            ui.live = Some(l.clone());
            let (tx, rx) = std::sync::mpsc::channel();
            super::shell::start(&ui, cx, tx, rx).unwrap();
            let link = l.clone();
            cx.spawn(async move |cx| {
                let mut version = 0;
                let mut last = String::new();
                loop {
                    cx.background_executor().timer(Duration::from_millis(100)).await;
                    if let Some(s) = link.changed(version) {
                        version = s.version;
                        let next = format!("devices={:?} menus={} dialog={:?} staged={} error={}",
                            s.devices.iter().map(|d| &d["id"]).collect::<Vec<_>>(),
                            s.tray_groups.len(), s.plugin_dialog.as_ref().map(|v| &v["title"]), s.files.len(), s.error);
                        if next != last { println!("QA {next}"); last = next; }
                    }
                }
            }).detach();
        } else if std::env::var_os("NEKODROP_QA_PLUGIN_UI").is_some() {
            let link = l.clone();
            cx.spawn(async move |cx| {
                let mut version=0;
                let mut active=None;
                let mut counts=(0,0);
                loop {
                    cx.background_executor().timer(Duration::from_millis(80)).await;
                    if let Some(s)=link.changed(version) {
                        version=s.version;
                        let next=(s.bars.len(),s.tray_groups.len());
                        if counts!=next {println!("QA UI bars={} menus={}",next.0,next.1);counts=next;}
                        if s.plugin_dialog.is_some() && active.is_none(){println!("QA dialog {}",s.plugin_dialog.as_ref().unwrap()["title"]);}
                        if cx.update(|cx|crate::plugin_views::sync_prompt(&mut active,s.plugin_dialog.as_ref(),&link,cx)).is_err(){break;}
                    }
                }
            }).detach();
        }
        ui.live = Some(l);
        if let Ok(paths)=std::env::var("NEKODROP_QA_SEND"){
            let args:Vec<String>=serde_json::from_str(&paths).unwrap();
            let (send,files)=super::send_args(&args);
            ui.dispatch(Action::Explorer(files,send));
            ui.open(super::Send,cx)
        }else if std::env::var_os("NEKODROP_QA_MAIN").is_some() {
            ui.open(super::Main, cx)
        } else {
            ui.open(super::Settings, cx)
        }
        cx.activate(true);
    });
    live.send(Action::Stop);
    thread.join().unwrap();
}
