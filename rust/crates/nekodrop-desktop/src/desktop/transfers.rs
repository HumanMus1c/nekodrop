#[path = "notifications.rs"]
mod notifications;
use super::*;
use nekodrop_win_shell::{contract::ToastPayload, toast::{show_toast, dismiss_ask}};
use nekodrop_core::{
    default_target::{DefaultDevices, DefaultTarget},
    device_roster::{DeviceRoster, PeerDevice, TransferRequest},
    history::{TransferHistory, TransferRecord},
    settings::Settings,
    xiaomi_pairing::XiaomiSharePairing,
};
use std::{
    collections::HashSet,
    path::{Path, PathBuf},
    time::Instant,
};
use uuid::Uuid;

// One meter per transfer; use monotonic time and the original WPF smoothing.
#[derive(Default)]
struct Meter {
    previous: Option<(Instant, u64)>,
    rate: Option<f64>,
    done: u64,
}
impl Meter {
    fn update(&mut self, bytes: u64, now: Instant) {
        if bytes < self.done {
            *self = Self::default();
        }
        self.done = bytes;
        let (last, base) = *self.previous.get_or_insert((now, bytes));
        let dt = now.saturating_duration_since(last).as_secs_f64();
        if dt >= 0.25 && bytes > base {
            let current = (bytes - base) as f64 / dt;
            self.rate = Some(self.rate.map_or(current, |old| old * 0.65 + current * 0.35));
            self.previous = Some((now, bytes));
        }
    }
    fn label(&self, mut base: String, enabled: bool) -> String {
        if enabled {
            if let Some(bps) = self.rate.filter(|v| *v >= 1024.) {
                let (divisor, unit) = if bps >= 1048576. {
                    (1048576., "MB/s")
                } else {
                    (1024., "KB/s")
                };
                base.push_str(&format!(" · {:.1} {unit}", bps / divisor));
            }
        }
        base
    }
}
fn percent(key: &str, progress: f64) -> String {
    L::t(key).replace("{0:P0}", &format!("{:.0}%", progress * 100.))
}
fn outgoing_records(
    peer: &str,
    files: Vec<String>,
    status: &str,
    error: &str,
    transferred: u64,
) -> Vec<TransferRecord> {
    use nekodrop_core::media_and_folders::SendRules;
    let make = || TransferRecord {
        direction: "sent".into(),
        peer: peer.to_owned(),
        status: status.to_owned(),
        error: error.to_owned(),
        ..Default::default()
    };
    if files.iter().all(|v| TransferHistory::is_web_url(v)) {
        return files
            .into_iter()
            .map(|url| TransferRecord {
                name: TransferHistory::short_url_label(&url),
                url,
                ..make()
            })
            .collect();
    }
    let first = SendRules::name(&files[0]);
    let name = if files.len() == 1 {
        first
    } else {
        L::f("send.summary", &[&first, &files.len(), &(files.len() - 1)])
    };
    let bytes = files
        .iter()
        .filter_map(|path| std::fs::metadata(path).ok())
        .filter(|m| m.is_file())
        .fold(0u64, |sum, m| sum.saturating_add(m.len()));
    vec![TransferRecord {
        name,
        paths: files,
        bytes: if bytes == 0 { transferred } else { bytes },
        ..make()
    }]
}

struct Outgoing {
    device: String,
    relay_from: Option<String>,
    items: Vec<String>,
    progress: f64,
    armed: Option<Instant>,
    meter: Meter,
}
struct Incoming {
    protocol: String,
    what: String,
    total: u64,
    progress: f64,
    meter: Meter,
    receiving: bool,
    token: String,
    icon: Option<PathBuf>,
    deferred: Option<ToastPayload>,
}
#[derive(Default)]
pub(super) struct Transfers {
    peers: Vec<PeerDevice>,
    // Pin the UI selection itself, not just the send-time address lookup.
    air_targets: HashMap<String, String>,
    plugin_labels: HashMap<String, String>,
    stale: HashMap<String, Instant>,
    outgoing: HashMap<String, Outgoing>,
    outcomes: HashMap<String, String>,
    reset_at: HashMap<String, Instant>,
    incoming: HashMap<String, Incoming>,
    foreground: bool,
    workers: HashSet<String>,
    service_concurrent: bool,
    mtav1_radio_holds: HashSet<String>,
    looking: Option<Instant>,
    pairing: XiaomiSharePairing,
    pub pulse: u64,
    pub batch: u64,
    last_batch: Option<Instant>,
    defaults: Option<nekodrop_core::default_target::DefaultAutoDispatch>,
    pub auto_status: Value,
}
fn field<'a>(v: &'a Value, k: &str) -> &'a str {
    v[k].as_str().unwrap_or_default()
}
fn family(protocol: &str) -> &str {
    match protocol {
        "mta" => "mta2",
        "huaweishare" => "huawei",
        p => p,
    }
}
fn worker(protocol: &str) -> &str {
    match protocol {
        "mta2" => "mta",
        "huawei" => "huaweishare",
        p => p,
    }
}

fn describe(msg: &Value) -> String {
    use nekodrop_core::media_and_folders::MediaTypes;
    let mut counts = [0, 0, msg["links"].as_u64().unwrap_or_default(), 0];
    for file in msg["files"].as_array().into_iter().flatten() {
        let name = file.as_str().unwrap_or_else(|| field(file, "name"));
        let kind = field(file, "type");
        if MediaTypes::is_image(name) || kind.starts_with("image/") {
            counts[0] += 1;
        } else if MediaTypes::is_video(name) || kind.starts_with("video/") {
            counts[1] += 1;
        } else {
            counts[3] += 1;
        }
    }
    let parts = ["what.photos","what.videos","what.links","what.files"]
        .into_iter().zip(counts).filter(|(_, n)| *n > 0)
        .map(|(key,n)| L::f(key, &[&n])).collect::<Vec<_>>();
    if parts.is_empty() { L::t("what.some") } else { parts.join(&L::t("what.join")) }
}
fn record(core: &CoreRuntime, item: TransferRecord) -> Result<(), String> {
    let mut items = core.history();
    items.insert(0, item);
    core.save_history(&items).map_err(err)
}
impl Transfers {
    // Match WPF SyncMtaRadioYield. Pending prompts do not own the radio.
    // Derive from all live jobs so one completion cannot unpause another send.
    pub fn radio_activity(&self) -> (bool, bool) {
        let air = self.peers.iter().any(|p| p.protocol == "airdrop" && p.busy
            && matches!(p.state.as_str(), "sending" | "finishing"))
            || self.incoming.values().any(|r| r.protocol == "airdrop" && r.receiving);
        let mta = self.peers.iter().any(|p| worker(&p.protocol) == "mta" && p.busy)
            || self.incoming.values().any(|r| worker(&r.protocol) == "mta");
        (air, mta)
    }

    pub fn mtav1_busy(&self) -> bool {
        self.peers.iter().any(|p| worker(&p.protocol) == "mtav1" && p.busy)
            || self.incoming.values().any(|r| worker(&r.protocol) == "mtav1")
            || !self.mtav1_radio_holds.is_empty()
    }

    pub fn set_service_concurrent(&mut self, on: bool) {
        self.service_concurrent = on;
    }

    pub fn clear_mtav1_holds(&mut self) {
        self.mtav1_radio_holds.clear();
    }

    pub fn yield_workers(&self) -> impl Iterator<Item=&String> {
        self.workers.iter().filter(|id| matches!(id.as_str(), "mta" | "mtav1" | "quickshare")
            || id.starts_with("plugin:"))
    }

    pub fn cancel_defaults(&mut self) {
        self.batch = self.batch.wrapping_add(1);
        self.defaults = None;
        self.auto_status = Value::Null;
    }
    pub fn merge_batch(&mut self, staged: &mut Vec<String>, paths: Vec<String>) {
        self.cancel_defaults();
        if !self
            .last_batch
            .is_some_and(|t| t.elapsed() < Duration::from_secs(2))
        {
            staged.clear();
        }
        self.last_batch = Some(Instant::now());
        for item in paths {
            if !staged.contains(&item) {
                staged.push(item);
            }
        }
    }
    pub fn poll_defaults(&mut self, d: &Desktop, batch: u64) -> bool {
        if self.batch != batch {
            return false;
        }
        let Ok(s) = d.core.settings() else {
            return false;
        };
        let targets = DefaultDevices::load(&s.default_devices);
        let files = d.staged.lock().unwrap().clone();
        if targets.is_empty() || files.is_empty() {
            self.cancel_defaults();
            return false;
        }
        let now = Instant::now();
        let session = self.defaults.get_or_insert_with(|| {
            let mut a = nekodrop_core::default_target::DefaultAutoDispatch::new();
            a.start(&targets, now, None);
            a
        });
        if session.targets() != targets.as_slice() {
            self.cancel_defaults();
            return false;
        }
        let peers = self
            .peers
            .iter()
            .filter(|p| !self.stale.contains_key(&p.id))
            .cloned()
            .collect::<Vec<_>>();
        let ready = session.poll(&peers, &s, now);
        let waiting = session.is_waiting();
        let pending = session
            .pending()
            .iter()
            .map(|d| d.name.clone())
            .collect::<Vec<_>>();
        let reasons = session
            .disabled()
            .iter()
            .map(|t| {
                let reason = DefaultDevices::protocol_blocked_reason(t, &s);
                if reason.is_empty() { L::f("def.ambiguous", &[&t.name]) } else { reason }
            })
            .collect::<Vec<_>>();
        self.auto_status = if waiting || session.timed_out() || !reasons.is_empty() {
            json!({"phase":if waiting{"waiting"}else if session.timed_out(){"timeout"}else{"blocked"},"pendingNames":pending,"pendingCount":pending.len(),"seconds":session.remaining_seconds(now),"dispatchedCount":session.dispatched_device_ids().len(),"reasons":reasons})
        } else {
            Value::Null
        };
        if !ready.is_empty() {
            if let Err(e) = self.send(&d.core, files, ready.into_iter().map(|p| p.id).collect()) {
                eprintln!("default dispatch: {e}");
            }
        }
        waiting
    }

    // Re-read certificate material only after the last live transfer completes.
    #[allow(dead_code)]
    pub fn reload_identity(&mut self,core:&CoreRuntime,s:&Settings)->bool{
        if !s.apple_id_on || !self.workers.contains("airdrop"){return true}
        if !self.incoming.is_empty() || !self.outgoing.is_empty(){return false}
        if core.protocol("protocol.stop",&json!({"protocol":"airdrop"})).is_err(){return false}
        self.workers.remove("airdrop");
        self.air_stopped();
        self.reconcile(core,s);
        true
    }
    pub fn reconcile(&mut self, core: &CoreRuntime, s: &Settings) {
        let mut wanted = HashSet::new();
        for (name, on) in [
            ("airdrop", s.discoverable),
            ("mta", s.mta_on),
            ("mtav1", s.mta_v1_on),
            ("localsend", s.local_send_on),
            ("quickshare", s.quick_share_on),
            ("huaweishare", s.huawei_share_on),
            ("xiaomi", s.xiaomi_share_on),
            ("xiaomi-lyra", s.xiaomi_share_on),
        ] {
            if on {
                wanted.insert(name.to_string());
            }
        }
        self.plugin_labels.clear();
        if let Some(plugins) = core.plugins(None)["plugins"].as_array() {
            for item in plugins {
                let id = field(item, "id");
                if !s.plugins_off.iter().any(|x| x == id) {
                    let protocol = format!("plugin:{id}");
                    let label = field(item, "name");
                    self.plugin_labels.insert(protocol.clone(), if label.is_empty() { id } else { label }.to_owned());
                    wanted.insert(protocol);
                }
            }
        }
        if self.workers.contains("airdrop") && !wanted.contains("airdrop") {
            self.air_stopped();
        }
        self.workers.retain(|p| {
            if wanted.contains(p) {
                return true;
            }
            let _ = core.protocol("protocol.stop", &json!({"protocol":p}));
            self.peers.retain(|d| worker(&d.protocol) != p);
            if p == "mtav1" {
                self.mtav1_radio_holds.clear();
            }
            false
        });
        for name in wanted {
            if self.workers.contains(&name) {
                continue;
            }
            match core.protocol(
                "protocol.start",
                &json!({"protocol":name,"folder":s.effective_save_folder()}),
            ) {
                Ok(_) => {
                    if self.looking.is_some() {
                        let _ = core.protocol("protocol.look", &json!({"protocol":name,"on":true}));
                    }
                    self.workers.insert(name);
                }
                Err(e) => eprintln!("{name}: {e}"),
            }
        }
    }
    pub fn look(&mut self, core: &CoreRuntime, on: bool) {
        if self.looking.is_some() == on {
            return;
        }
        self.looking = on.then(Instant::now);
        for protocol in &self.workers {
            let _ = core.protocol("protocol.look", &json!({"protocol":protocol,"on":on}));
        }
    }
    pub fn has_air_work(&self) -> bool {
        self.incoming.values().any(|r| r.protocol == "airdrop")
            || self.peers.iter().any(|p| p.protocol == "airdrop" && p.busy)
    }

    pub fn wake_empty_radar(&self, core: &CoreRuntime) {
        if self.is_looking() && self.finished() && self.workers.contains("airdrop")
            && !self.peers.iter().any(|p| p.protocol == "airdrop" && !self.stale.contains_key(&p.id))
        {
            // The engine rate-limits BLE pulses and suppresses them during transfers.
            let _ = core.protocol("protocol.look", &json!({"protocol":"airdrop","on":true}));
        }
    }

    pub fn finished(&self) -> bool {
        self.incoming.is_empty() && self.outgoing.is_empty()
    }
    pub fn idle(&self) -> bool {
        self.looking.is_none() && self.finished()
    }
    pub fn is_looking(&self) -> bool {
        self.looking.is_some()
    }
    fn reset_completed(&mut self, now: Instant) -> bool {
        let mut changed = false;
        for p in &mut self.peers {
            if self.reset_at.get(&p.id).is_some_and(|at| now >= *at) {
                self.reset_at.remove(&p.id);
                if !p.busy && matches!(p.state.as_str(), "sent" | "cancelled") {
                    p.state.clear();
                    changed = true;
                }
            }
        }
        changed
    }

    pub fn sweep(&mut self) -> bool {
        let secs = match self.looking {
            None => 600,
            Some(at) if at.elapsed().as_secs() < 20 => 20,
            _ => 5,
        };
        let before = self.peers.len();
        self.peers.retain(|p| {
            p.busy
                || p.ask.is_some()
                || !self
                    .stale
                    .get(&p.id)
                    .is_some_and(|t| t.elapsed().as_secs() >= secs)
        });
        self.prune_results();
        let mut changed = self.peers.len() != before;
        changed |= self.reset_completed(Instant::now());
        for send in self.outgoing.values_mut() {
            if send.armed.is_some_and(|t| t.elapsed().as_secs() >= 3) {
                send.armed = None;
                changed = true;
            }
        }
        changed
    }
    pub fn targets(&self, s: &Settings) -> Vec<Value> {
        DefaultDevices::load(&s.default_devices)
            .iter()
            .map(|t| {
                json!({"id":t.key,"name":t.name,"protocol":t.protocol,
            "present":self.peers.iter().any(|d|t.matches(d)&&!self.stale.contains_key(&d.id))})
            })
            .collect()
    }
    pub fn devices(&self, s: &Settings) -> Vec<Value> {
        let defaults = DefaultDevices::load(&s.default_devices);
        self.peers.iter().map(|p|{
            let send=self.outgoing.values().find(|v|v.device==p.id);
            let pct=send.map_or(if p.state=="sent"{1.}else{0.},|v|v.progress);
            let ask=p.ask.as_ref().and_then(|a|{
                let info=self.incoming.get(&a.id)?;
                Some(json!({"id":a.id,"sender":a.sender,"model":a.model,"what":info.what,
                    "wants":L::f("ask.wants",&[&info.what]),"peerId":a.peer_id,"peerAddress":a.peer_address,
                    "status":if info.receiving {
                        let text=if info.total>0{percent("req.receivingPct",info.progress)}else{L::t("req.receiving")};
                        info.meter.label(text,s.show_transfer_speed)
                    }else{L::t("req.waiting")},"progress":info.progress,
                    "receiving":info.receiving,"receiveProgressKnown":info.total>0,"totalBytes":info.total}))
            });
            let model=p.model.to_lowercase();
            let kind=if model.contains("pad")||model.contains("tablet"){"tablet"}else if model.contains("book")||model.contains("laptop"){"laptop"}
                else if model.contains("desktop")||model.contains("windows")||model.contains("imac"){"desktop"}else{"phone"};
            let mut status=match p.state.as_str(){
                "sending"|"finishing"=>send.map_or_else(||percent("send.sending",pct),|v|v.meter.label(percent("send.sending",pct),s.show_transfer_speed&&p.state=="sending")),
                "asking"|"sent"|"declined"|"cancelled"=>L::t(&format!("send.{}",p.state)),
                "failed"|"partial"=>self.outcomes.get(&p.id).cloned().unwrap_or_else(||L::t("send.failedTitle")),
                _=>String::new()
            };
            let concurrent_blocked = self.service_concurrent && worker(&p.protocol) == "mtav1";
            let unsupported = p.unsupported || concurrent_blocked;
            if status.is_empty() {
                if concurrent_blocked {
                    status = L::t("mtav1.concurrentHint");
                } else if p.unsupported {
                    status = L::t("dev.mtaV1");
                }
            }
            json!({"id":p.id,"name":p.name,"model":p.model,"protocol":p.protocol,"address":p.address,
                "protocolLabel":self.plugin_labels.get(&p.protocol).cloned().unwrap_or_else(||DefaultTarget::protocol_label(&p.protocol)),"isMta":p.protocol=="mta2","unsupported":unsupported,
                "deviceKind":kind,"artIconUrl":null,"status":status,"progress":pct,"busy":p.busy,
                "stale":self.stale.contains_key(&p.id),"confirmCancel":send.is_some_and(|v|v.armed.is_some()),
                "isDefault":DefaultDevices::contains(&defaults,p),"canCancel":p.busy,"state":p.state,"ask":ask,"forAsk":p.for_ask})
        }).collect()
    }
    pub fn set_foreground(&mut self, active: bool) {
        self.foreground = active;
        if !active && !cfg!(test) {
            for req in self.incoming.values_mut().filter(|r| !r.receiving) {
                if let Some(ask) = req.deferred.take() {
                    let _ = show_toast(&ask);
                }
            }
        }
    }
    pub fn pending_token(&self, token: &str) -> Option<String> {
        self.incoming
            .iter()
            .find(|(_, req)| req.token == token && !req.receiving)
            .map(|(id, _)| id.clone())
    }
    fn clear_request(&mut self, id: &str) {
        if let Some(req) = self.incoming.remove(id) {
            if !req.receiving && req.deferred.is_none() {
                dismiss_ask(&req.token);
            }
        }
        for p in &mut self.peers {
            if p.ask.as_ref().is_some_and(|a| a.id == id) {
                p.ask = None;
            }
        }
        self.peers.retain(|p| !p.for_ask || p.ask.is_some());
    }
    // A browse target is valid for one discovery only. Never revive it by
    // name or by address. A live upload can outlast that target; keep just
    // the request as a non-sendable row until a new peer can adopt it.
    fn retire_air_target(&mut self, id: &str, remove: bool) {
        self.stale.entry(id.into()).or_insert_with(Instant::now);
        let Some(i) = self.peers.iter().position(|p| p.protocol == "airdrop" && p.id == id) else { return };
        if self.peers[i].busy {
            return;
        }
        if let Some(req) = self.peers[i].ask.take() {
            self.peers.remove(i);
            DeviceRoster::attach_with_protocol(&mut self.peers, "airdrop", req);
        } else if remove {
            self.peers.remove(i);
        }
    }

    fn retire_old_address(&mut self, address: &str) {
        if address.is_empty() { return; }
        self.peers.retain(|p| {
            p.protocol != "airdrop" || p.busy || p.ask.is_some()
                || !self.stale.contains_key(&p.id)
                || !DeviceRoster::same_peer(p, address)
        });
    }

    pub fn air_stopped(&mut self) {
        let ended: Vec<_> = self.incoming.iter()
            .filter(|(_, r)| r.protocol == "airdrop")
            .map(|(id, _)| id.clone()).collect();
        for id in ended { self.clear_request(&id); }
        self.air_targets.clear();
        // The supervisor reports failed outgoing jobs before "stopped".
        // Also discard orphaned jobs if we missed the terminal frame.
        self.outgoing.retain(|_, job| !self.peers.iter().any(|p|
            p.id == job.device && p.protocol == "airdrop"));
        self.peers.retain(|p| p.protocol != "airdrop");
        self.prune_results();
    }

    fn prune_results(&mut self) {
        self.stale.retain(|id, _| self.peers.iter().any(|p| &p.id == id));
        self.outcomes.retain(|id, _| self.peers.iter().any(|p| &p.id == id));
        self.reset_at.retain(|id, _| self.peers.iter().any(|p| &p.id == id));
    }

    fn receive_row(&mut self, protocol: &str, msg: &Value, sender: &str, model: &str) {
        let peer = msg["peer"].as_str().filter(|s| !s.is_empty());
        let address = msg["address"].as_str().filter(|s| !s.is_empty())
            .or_else(|| if protocol == "airdrop" { peer } else { None });
        if protocol == "airdrop" {
            self.retire_old_address(address.unwrap_or_default());
        }
        DeviceRoster::attach_with_protocol(&mut self.peers, family(protocol), TransferRequest {
            id: field(msg, "id").into(),
            sender: sender.into(),
            model: model.into(),
            peer_id: peer.map(str::to_owned),
            peer_address: address.map(str::to_owned),
        });
    }

    fn recover_incoming(&mut self, msg: &Value) {
        let id = field(msg, "id");
        // Progress comes only from the built-in receiver after it accepted
        // an upload. Rebuild the display, never issue a second answer.
        if !self.incoming.contains_key(id) {
            self.incoming.insert(id.into(), Incoming {
                protocol: "airdrop".into(), what: L::t("what.some"), total: 0,
                progress: 0., meter: Meter::default(), receiving: true,
                icon: None, deferred: None, token: Uuid::new_v4().to_string(),
            });
            self.receive_row("airdrop", msg, "AirDrop", "");
        } else if let Some(req) = self.peers.iter().filter(|p| p.protocol == "airdrop")
            .filter_map(|p| p.ask.as_ref()).find(|r| r.id == id && r.peer_address.is_none())
            .cloned()
        {
            if msg["address"].is_string() || msg["peer"].is_string() {
                self.receive_row("airdrop", msg, &req.sender, &req.model);
            }
        }
    }

    #[allow(dead_code)]
    pub(super) fn race_protocols(&self) -> Value {
        json!(nekodrop_transfer::tuning::PROTOCOLS
            .into_iter().filter(|p|self.workers.contains(*p)).collect::<Vec<_>>())
    }
    #[allow(dead_code)]
    pub(super) fn race_recipient(&self, ids:&Value, protocol:&str)->bool{
        let Some([id])=ids.as_array().map(Vec::as_slice) else{return false};
        self.peers.iter().any(|p|id.as_str()==Some(p.id.as_str()) && worker(&p.protocol)==protocol)
    }
    #[allow(dead_code)]
    pub(super) fn race_peer(&self, protocol:&str, id:&str, path:&str)->Option<&str>{
        let item=self.outgoing.get(id)?;
        if item.relay_from.is_some() || item.items.len()!=1 || item.items[0]!=path{return None}
        self.peers.iter().find(|p|p.id==item.device && worker(&p.protocol)==protocol).map(|p|p.id.as_str())
    }

    pub fn event(&mut self, core: &CoreRuntime, frame: &Value) -> Result<bool, String> {
        let protocol = field(frame, "protocol");
        let msg = &frame["data"];
        let id = field(msg, "id");
        let event = field(msg, "event");
        if protocol == "airdrop" && event == "ready" {
            self.air_stopped();
            return Ok(false);
        }
        if id.is_empty() && event != "pairing_ready" {
            return Ok(false);
        }
        let target;
        let id = if protocol == "airdrop" && event == "peer" && field(msg, "targetId").starts_with("airdrop:") {
            let token = field(msg, "targetId");
            if let Some(old) = self.air_targets.insert(id.into(), token.into()) {
                if old != token {
                    self.retire_air_target(&old, true);
                }
            }
            token
        } else if protocol == "airdrop" && event == "peer_gone" {
            target = self.air_targets.remove(id);
            target.as_deref().unwrap_or(id)
        } else {
            id
        };
        match event {
            "peer" => {
                self.stale.remove(id);
                if protocol == "airdrop" {
                    self.retire_old_address(msg["address"].as_str().unwrap_or_else(|| field(msg, "id")));
                }
                let index = self
                    .peers
                    .iter()
                    .position(|p| p.id == id)
                    .unwrap_or_else(|| {
                        self.peers
                            .push(PeerDevice::new(id, field(msg, "name"), family(protocol)));
                        self.peers.len() - 1
                    });
                let p = &mut self.peers[index];
                if worker(&p.protocol) != protocol {
                    return Ok(false);
                }
                p.name = field(msg, "name").into();
                p.model = field(msg, "model").into();
                p.unsupported = msg["unsupported"] == true;
                p.address = msg["address"].as_str().unwrap_or_else(|| {
                    if protocol == "airdrop" { field(msg, "id") } else { "" }
                }).into();
                DeviceRoster::adopt(&mut self.peers, index);
            }
            "radio_need" if protocol == "mtav1" => {
                if msg["on"] == true {
                    self.mtav1_radio_holds.insert(id.into());
                } else {
                    self.mtav1_radio_holds.remove(id);
                }
            }
            "peer_gone" => {
                if self
                    .peers
                    .iter()
                    .any(|p| p.id == id && worker(&p.protocol) == protocol)
                {
                    if protocol == "airdrop" {
                        self.retire_air_target(id, msg["superseded"] == true);
                    } else {
                        self.stale.insert(id.into(), Instant::now());
                    }
                }
            }
            "pairing_ready" if protocol == "xiaomi" => {
                self.pairing.ready(
                    field(msg, "address"),
                    msg["port"]
                        .as_u64()
                        .and_then(|v| v.try_into().ok())
                        .unwrap_or_default(),
                );
            }
            "asked" => {
                let sender = msg["sender"].as_str().unwrap_or("NekoDrop");
                let model = field(msg, "model");
                let mut what = describe(msg);
                if protocol == "quickshare" {
                    let pin = field(msg, "pin");
                    if pin.len() != 4 || !pin.bytes().all(|c| c.is_ascii_digit()) {
                        core.protocol(
                            "transfer.answer",
                            &json!({"protocol":protocol,"id":id,"accept":false}),
                        )?;
                        return Ok(false);
                    }
                    what.push_str(" · ");
                    what.push_str(&L::f("qs.pin", &[&pin]));
                }
                let s = core.settings().map_err(err)?;
                let key = format!("{sender}|{model}");
                // Only AirDrop offers are eligible for remembered sender rules.
                // Failure to persist the menu must not interrupt the current offer.
                if protocol == "airdrop" && s.recent_senders.first() != Some(&key) {
                    let mut recent = s.recent_senders.clone();
                    recent.retain(|v| v != &key);
                    recent.insert(0, key.clone());
                    recent.truncate(8);
                    if let Err(e) = core.update_settings(&json!({"RecentSenders":recent})) {
                        eprintln!("saving recent senders: {e}");
                    }
                }
                let trusted = protocol == "xiaomi-lyra" && msg["trusted"] == true;
                let remembered = protocol == "airdrop" && s.always_accept.contains(&key);
                let waits = msg["waits"] != false;
                let auto = if protocol == "localsend" {
                    s.auto_accept_mode == "everyone"
                } else {
                    (protocol == "airdrop" || trusted)
                        && (!waits
                            || s.auto_accept_mode == "everyone"
                            || (s.auto_accept_mode == "contacts"
                                && (msg["contact"] == true || trusted))
                            || remembered)
                };
                if waits && auto {
                    core.protocol(
                        "transfer.answer",
                        &json!({"protocol":protocol,"id":id,"accept":true}),
                    )?;
                }
                let token = Uuid::new_v4().to_string();
                let icon = notifications::icon(protocol, msg);
                let mut deferred = None;
                if waits && !auto {
                    let ask = ToastPayload::Ask {
                        id: token.clone(),
                        sender: sender.into(),
                        what: what.clone(),
                        protocol: protocol.into(),
                        hero_image_path: icon.clone(),
                        allow_always: protocol == "airdrop",
                        title_text: if protocol == "airdrop" {
                            L::f("ask.title", &[&sender])
                        } else {
                            L::f("ask.via", &[&sender, &protocol])
                        },
                        accept_label: L::t("accept"),
                        always_accept_label: L::t("accept.always"),
                        decline_label: L::t("decline"),
                    };
                    if self.foreground || cfg!(test) {
                        deferred = Some(ask);
                    } else {
                        let _ = show_toast(&ask);
                    }
                }
                self.incoming.insert(
                    id.into(),
                    Incoming {
                        protocol: protocol.into(),
                        what,
                        total: msg["total"].as_u64().unwrap_or_default(),
                        progress: 0.,
                        meter: Meter::default(),
                        receiving: auto || !waits,
                        icon,
                        deferred,
                        token,
                    },
                );
                self.receive_row(protocol, msg, sender, model);
                return Ok(waits && !auto);
            }
            "incoming" | "answered" => {
                if event == "incoming" && protocol == "airdrop" {
                    self.recover_incoming(msg);
                }
                if let Some(req) = self.incoming.get_mut(id).filter(|r| r.protocol == protocol) {
                    if event == "answered" && matches!(field(msg, "how"), "declined" | "expired" | "left") {
                        self.clear_request(id);
                        return Ok(false);
                    }
                    if !req.receiving {
                        dismiss_ask(&req.token);
                        req.deferred = None;
                    }
                    req.receiving = true;
                    if let Some(done) = msg["done"].as_u64() {
                        req.meter.update(done, Instant::now());
                    }
                    if let Some(bytes) = msg["total"].as_u64() {
                        req.total = bytes;
                    }
                    if req.total > 0 {
                        req.progress = (req.meter.done as f64 / req.total as f64).min(1.);
                    }
                }
            }
            "stored" | "lost" => {
                let Some(req) = self.incoming.get(id).filter(|r| r.protocol == protocol) else {
                    return Ok(false);
                };
                let sender = self
                    .peers
                    .iter()
                    .filter_map(|p| p.ask.as_ref())
                    .find(|a| a.id == id)
                    .map(|r| r.sender.clone())
                    .unwrap_or_default();
                if event == "stored" {
                    let mut paths = Vec::new();
                    let settings = core.settings().map_err(err)?;
                    let folder = msg["folder"]
                        .as_str()
                        .map(PathBuf::from)
                        .unwrap_or_else(|| settings.effective_save_folder());
                    for name in msg["names"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter_map(Value::as_str)
                    {
                        if Path::new(name).file_name().and_then(|n| n.to_str()) == Some(name) {
                            paths.push(folder.join(name).to_string_lossy().into_owned());
                        }
                    }
                    let mut relay = None;
                    let mut relay_missing = false;
                    if settings.relay_on && !protocol.starts_with("plugin:") {
                        use nekodrop_core::relay::Relay;
                        let rules = Relay::working(&Relay::load(&settings.relay_rules), &settings);
                        let source = self
                            .peers
                            .iter()
                            .filter_map(|p| p.ask.as_ref())
                            .find(|a| a.id == id)
                            .and_then(|a| a.peer_id.as_deref());
                        if let Some(target) =
                            Relay::target_for(&rules, family(protocol), source, &sender)
                        {
                            relay = self
                                .peers
                                .iter()
                                .find(|d| {
                                    target.is_device(d)
                                        && !d.for_ask
                                        && !self.stale.contains_key(&d.id)
                                })
                                .map(|d| d.id.clone());
                            relay_missing = relay.is_none();
                        }
                    }
                    // Never move, convert or forward files outside the configured receive directory.
                    let trusted_dir = folder.canonicalize().is_ok_and(|path| {
                        Some(path) == settings.effective_save_folder().canonicalize().ok()
                    });
                    let trusted = trusted_dir && !protocol.starts_with("plugin:");
                    let link = notifications::link(msg, &paths, trusted);
                    let url = link.as_str();
                    if trusted {
                        let language = if settings.sort_folder_language == "auto" {
                            L::code()
                        } else {
                            &settings.sort_folder_language
                        };
                        for file in &mut paths {
                            let source = PathBuf::from(&file);
                            if !source.is_file() || source.is_symlink() {
                                continue;
                            }
                            let converted = if settings.auto_convert_heic
                                && source
                                    .extension()
                                    .is_some_and(|s| s.eq_ignore_ascii_case("heic"))
                            {
                                nekodrop_media::heic::try_convert_heic_to_jpg(&source).ok()
                            } else {
                                None
                            };
                            let mut group = vec![source.clone()];
                            if let Some(path) = converted {
                                group.push(path);
                            }
                            if settings.sort_received_files && relay.is_none() && url.is_empty() {
                                nekodrop_core::receive_sort::organize(
                                    &folder, &source, &mut group, false, None, language,
                                );
                            }
                            if let Some(path) = group.last() {
                                *file = path.to_string_lossy().into_owned();
                            }
                        }
                    }
                    if settings.auto_copy_received_text {
                        if let Some(text) = notifications::copy_text(&paths, url, trusted) {
                            let _ = clipboard::set_clipboard_text(&text);
                        }
                    }
                    let forward = if trusted_dir {
                        paths
                            .iter()
                            .filter(|p| Path::new(p).is_file() && !Path::new(p).is_symlink())
                            .cloned()
                            .collect::<Vec<_>>()
                    } else {
                        vec![]
                    };
                    let name = paths
                        .first()
                        .and_then(|p| Path::new(p).file_name())
                        .and_then(|p| p.to_str())
                        .unwrap_or(&req.what)
                        .to_string();
                    let item = TransferRecord {
                        peer: sender,
                        name,
                        paths,
                        url: url.into(),
                        bytes: req.total.max(req.meter.done),
                        ..Default::default()
                    };
                    let token = req.token.clone();
                    let icon = req.icon.clone();
                    if let Err(error) = record(core, item.clone()) {
                        self.clear_request(id);
                        return Err(error);
                    }
                    self.pulse += 1;
                    let mut relayed = false;
                    if let Some(target) = relay {
                        let items = if !url.is_empty() {
                            vec![url.to_owned()]
                        } else {
                            forward
                        };
                        if !items.is_empty() {
                            match self.send_with_origin(core, items, vec![target], Some(&item.peer)) {
                                Ok(()) => relayed = true,
                                Err(e) => { relay_missing = true; eprintln!("relay: {e}"); }
                            }
                        }
                    }
                    if !self.foreground && !cfg!(test) && !relayed {
                        if relay_missing {
                            notifications::done(&token, L::t("mta.relay.noTargetTitle"),
                                L::f("mta.relay.noTargetBody", &[&item.peer]), Some(folder));
                        } else {
                            notifications::received(item, token, folder, icon, trusted);
                        }
                    }
                } else if !self.foreground && !cfg!(test) && field(msg, "reason") != "cancelled" {
                    notifications::done(&req.token, L::f("done.lost", &[&sender]), field(msg, "reason").into(), None);
                }
                self.clear_request(id);
            }
            "send" => {
                let Some(send) = self.outgoing.get_mut(id) else {
                    return Ok(false);
                };
                let Some(p) = self
                    .peers
                    .iter_mut()
                    .find(|p| p.id == send.device && worker(&p.protocol) == protocol)
                else {
                    return Ok(false);
                };
                let state = field(msg, "state");
                if let Some(done) = msg["done"].as_u64().or_else(|| msg["sent"].as_u64()) {
                    if state == "sending" {
                        send.meter.update(done, Instant::now());
                    } else {
                        send.meter.done = done;
                    }
                    if let Some(total) = msg["total"].as_u64().filter(|n| *n > 0) {
                        send.progress = (done as f64 / total as f64).min(1.);
                    }
                }
                p.state = if state == "done" { "sent" } else { state }.into();
                if matches!(
                    p.state.as_str(),
                    "sent" | "declined" | "failed" | "cancelled"
                ) {
                    p.busy = false;
                    let send = self.outgoing.remove(id).expect("active transfer");
                    let count = send.items.len();
                    let indices = if p.state == "sent" && msg["allFilesSent"] == false {
                        msg["sentItems"]
                            .as_array()
                            .map(|a| a.iter().filter_map(Value::as_u64).collect::<HashSet<_>>())
                    } else {
                        None
                    };
                    let mut ok = Vec::new();
                    let mut missed = Vec::new();
                    for (index, file) in send.items.into_iter().enumerate() {
                        if indices
                            .as_ref()
                            .is_some_and(|items| !items.contains(&(index as u64)))
                        {
                            missed.push(file)
                        } else {
                            ok.push(file)
                        }
                    }
                    let mut batch = Vec::new();
                    if !missed.is_empty() {
                        self.outcomes
                            .insert(p.id.clone(), L::f("send.partial", &[&ok.len(), &count]));
                        p.state = "partial".into();
                        batch.extend(outgoing_records(&p.name, ok, "done", "", send.meter.done));
                        batch.extend(outgoing_records(
                            &p.name,
                            missed,
                            "failed",
                            &L::t("send.notDelivered"),
                            0,
                        ));
                    } else {
                        let reason = field(msg, "reason");
                        if p.state == "failed" {
                            let key =
                                nekodrop_core::media_and_folders::SendRules::failure_status_key(
                                    reason,
                                );
                            let text = if key == "send.genericFailure" {
                                if reason.is_empty() {
                                    L::t("send.failedTitle")
                                } else {
                                    L::t("send.failed") + reason
                                }
                            } else {
                                L::t("send.failed") + &L::t(key)
                            };
                            self.outcomes.insert(p.id.clone(), text);
                        }
                        let status = if p.state == "sent" { "done" } else { &p.state };
                        batch.extend(outgoing_records(
                            &p.name,
                            ok,
                            status,
                            reason,
                            send.meter.done,
                        ));
                    }
                    // Match 3.2.0: completion is feedback, not a permanent device state.
                    if matches!(p.state.as_str(), "sent" | "cancelled") {
                        let ms = if p.state == "sent" { 3500 } else { 2200 };
                        self.reset_at.insert(p.id.clone(), Instant::now() + std::time::Duration::from_millis(ms));
                    }
                    if !self.foreground && !cfg!(test) {
                        let summary = batch.first().map(|row| {
                            if row.is_link() && count > 1 { L::f("send.summary", &[&row.name, &count, &(count - 1)]) }
                            else { row.name.clone() }
                        }).unwrap_or_default();
                        let detail = || self.outcomes.get(&p.id).cloned().unwrap_or_default();
                        match (send.relay_from, p.state.as_str()) {
                            (Some(from), state) => {
                                let folder = core.settings().ok().map(|s| s.effective_save_folder());
                                let (title, body) = match state {
                                    "sent" => (L::f("mta.relay.doneTitle", &[&from,&p.name]), L::f("mta.relay.doneKept", &[&summary])),
                                    "partial" => (L::t("send.partialTitle"), L::f("mta.relay.keptLocal", &[&detail()])),
                                    _ => (L::f("mta.relay.failedTitle", &[&from]), L::f("mta.relay.keptLocal", &[&detail()])),
                                };
                                notifications::done(id, title, body, folder);
                            }
                            (None, "sent") => notifications::done(id, L::f("done.sent", &[&p.name]), summary, None),
                            (None, "partial") => notifications::done(id, L::t("send.partialTitle"), detail(), None),
                            (None, "failed") => notifications::done(id, L::t("send.failedTitle"), detail(), None),
                            _ => {}
                        }
                    }
                    batch.extend(core.history());
                    core.save_history(&batch).map_err(err)?;
                }
            }
            _ => {}
        }
        Ok(false)
    }
    fn send(
        &mut self,
        core: &CoreRuntime,
        files: Vec<String>,
        devices: Vec<String>,
    ) -> Result<(), String> {
        self.send_with_origin(core, files, devices, None)
    }
    fn send_with_origin(
        &mut self,
        core: &CoreRuntime,
        files: Vec<String>,
        devices: Vec<String>,
        relay_from: Option<&str>,
    ) -> Result<(), String> {
        if files.is_empty() {
            return Err("empty payload".into());
        }
        let urls = files.iter().all(|item| TransferHistory::is_web_url(item));
        if devices.is_empty() {
            return Err("no recipients".into());
        }
        let mut errors = vec![];
        for key in devices {
            if self.service_concurrent
                && self
                    .peers
                    .iter()
                    .any(|p| p.id == key && worker(&p.protocol) == "mtav1")
            {
                errors.push(L::t("mtav1.concurrentHint"));
                continue;
            }
            let Some(p) = self
                .peers
                .iter_mut()
                .find(|p| p.id == key && !p.busy && !p.for_ask && !p.unsupported && !self.stale.contains_key(&key))
            else {
                errors.push(key);
                continue;
            };
            let id = Uuid::new_v4().to_string();
            let payload = if urls { "urls" } else { "files" };
            match core.protocol(
                "transfer.send",
                &json!({"protocol":worker(&p.protocol),"id":id,"peer":p.id,(payload):files}),
            ) {
                Ok(_) => {
                    p.busy = true;
                    self.outcomes.remove(&key);
                    self.reset_at.remove(&key);
                    p.state = "asking".into();
                    self.outgoing.insert(
                        id,
                        Outgoing {
                            device: key,
                            relay_from: relay_from.map(str::to_owned),
                            items: files.clone(),
                            progress: 0.,
                            armed: None,
                            meter: Meter::default(),
                        },
                    );
                }
                Err(e) => {
                    p.state = "failed".into();
                    self.outcomes
                        .insert(key, L::t("send.failed") + &e.to_string());
                    errors.push(format!("{}: {e}", p.name));
                }
            }
        }
        if !errors.is_empty() {
            return Err(errors.join("; "));
        }
        Ok(())
    }
    pub fn command(&mut self, d: &Desktop, cmd: &str, a: &Value) -> Reply {
        let core = &d.core;
        let device = field(a, "deviceId");
        match cmd {
            "dismiss_default_dispatch" => self.cancel_defaults(),
            "send_to_devices" => {
                self.cancel_defaults();
                let files: Vec<String> = if a["files"].is_null() {
                    d.staged.lock().unwrap().clone()
                } else {
                    serde_json::from_value(a["files"].clone()).map_err(err)?
                };
                let devices = serde_json::from_value(a["deviceIds"].clone()).map_err(err)?;
                self.send(core, files, devices)?;
            }
            "arm_or_cancel_transfer" => {
                if let Some((id, send)) = self.outgoing.iter_mut().find(|(_, s)| s.device == device)
                {
                    if send.armed.is_some_and(|at| at.elapsed().as_secs() < 3) {
                        let p = self
                            .peers
                            .iter()
                            .find(|p| p.id == device)
                            .ok_or("unknown device")?;
                        core.protocol(
                            "transfer.cancel",
                            &json!({"protocol":worker(&p.protocol),"id":id}),
                        )?;
                        send.armed = None;
                    } else {
                        send.armed = Some(Instant::now());
                    }
                }
            }
            "disarm_all_cancels" => {
                for send in self.outgoing.values_mut() {
                    send.armed = None;
                }
            }
            "answer_request" => {
                let id = field(a, "requestId");
                let request = self.incoming.get_mut(id).ok_or("offer expired")?;
                let accept = a["accept"] == true;
                core.protocol(
                    "transfer.answer",
                    &json!({"protocol":request.protocol,"id":id,"accept":accept}),
                )?;
                if accept {
                    dismiss_ask(&request.token);
                    request.deferred = None;
                    request.receiving = true;
                    if request.protocol == "airdrop" && a["alwaysAccept"] == true {
                        if let Some(ask) = self
                            .peers
                            .iter()
                            .filter_map(|p| p.ask.as_ref())
                            .find(|r| r.id == id)
                        {
                            let mut names = core.settings().map_err(err)?.always_accept;
                            let key = format!("{}|{}", ask.sender, ask.model);
                            if !names.contains(&key) {
                                names.push(key);
                                core.update_settings(&json!({"AlwaysAccept":names}))
                                    .map_err(err)?;
                            }
                        }
                    }
                } else {
                    self.clear_request(id);
                }
            }
            "toggle_default_device" => {
                let p = self
                    .peers
                    .iter()
                    .find(|p| p.id == device)
                    .ok_or("unknown device")?;
                let mut defaults =
                    DefaultDevices::load(&core.settings().map_err(err)?.default_devices);
                let added = DefaultDevices::toggle(&mut defaults, p);
                core.update_settings(&json!({"DefaultDevices":DefaultDevices::save(&defaults)}))
                    .map_err(err)?;
                return Ok(json!(added));
            }
            "set_default_targets" => {
                let targets = a["targets"]
                    .as_array()
                    .ok_or("targets required")?
                    .iter()
                    .map(|v| {
                        DefaultTarget::new(field(v, "protocol"), field(v, "id"), field(v, "name"))
                    })
                    .collect::<Vec<_>>();
                core.update_settings(&json!({"DefaultDevices":DefaultDevices::save(&targets)}))
                    .map_err(err)?;
            }
            "xiaomi_pairing_info" => {
                if !core.module_enabled(nekodrop_core::modules::Modules::XIAOMI) {
                    self.pairing = Default::default();
                    return Err(L::t("mx.err.notInstalled"));
                }
                if self.pairing.pairing().is_none() {
                    core.protocol(
                        "protocol.start",
                        &json!({"protocol":"xiaomi","qrPreview":true}),
                    )?;
                    return Ok(json!({"ip":"","port":0,"ssid":"","ready":false,"qrDataUrl":""}));
                }
                self.pairing
                    .use_name(core.settings().map_err(err)?.device_name);
                // Only auto-detect on initial load. An empty input is intentional.
                let ssid = a["ssid"]
                    .as_str()
                    .map(str::to_owned)
                    .unwrap_or_else(|| XiaomiSharePairing::read_network_hint().ssid);
                let key = if ssid.is_empty() {
                    ""
                } else {
                    field(a, "networkKey")
                };
                let payload = self.pairing.pairing_payload(&ssid, key)?;
                let info = self.pairing.pairing().ok_or("not ready")?;
                return Ok(
                    json!({"ip":info.address,"port":info.port,"ssid":ssid,"ready":true,
                    "qrDataUrl":nekodrop_media::qr::generate_png_data_url(&payload).map_err(err)?}),
                );
            }
            _ => return Err(format!("unknown desktop command: {cmd}")),
        }
        Ok(Value::Null)
    }
}

#[cfg(test)]
mod transfer_parity {
    use super::*;
    fn with_airdrop(test: impl FnOnce(&CoreRuntime, &mut Transfers)) {
        let tmp = tempfile::tempdir().unwrap();
        let core = CoreRuntime::new(
            nekodrop_core::persistence::AppPaths::new(tmp.path(), tmp.path()),
            vec![],
        );
        let mut tr = Transfers::default();
        tr.foreground = true;
        test(&core, &mut tr);
    }

    fn air(core: &CoreRuntime, tr: &mut Transfers, data: Value) {
        tr.event(core, &json!({"protocol":"airdrop","data":data})).unwrap();
    }

    #[test]
    fn reverse_receive_uses_current_target_not_grey_predecessor() {
        with_airdrop(|core, tr| {
            for handle in ["airdrop:old", "airdrop:new"] {
                air(core, tr, json!({"event":"peer","id":"fe80::1","address":"fe80::1",
                    "targetId":handle,"name":"phone"}));
            }
            air(core, tr, json!({"event":"asked","id":"rx","sender":"phone",
                "peer":"fe80::1","address":"fe80::1%20","waits":false}));
            let rows = tr.devices(&Settings::default());
            let row = rows.iter().find(|r|r["ask"]["id"]=="rx").unwrap();
            assert_eq!(row["id"], "airdrop:new");
            assert_eq!(rows.len(), 1);
            assert!(tr.stale.contains_key("airdrop:old"));
            air(core, tr, json!({"event":"stored","id":"rx","names":["a.txt"]}));
            assert!(tr.finished());
            assert!(tr.devices(&Settings::default())[0]["ask"].is_null());
        });
    }

    #[test]
    fn reverse_receive_after_lost_browse_clears_placeholder_on_finish() {
        with_airdrop(|core, tr| {
            air(core, tr, json!({"event":"peer","id":"fe80::1","address":"fe80::1",
                "targetId":"airdrop:old","name":"phone"}));
            air(core, tr, json!({"event":"peer_gone","id":"fe80::1"}));
            air(core, tr, json!({"event":"asked","id":"rx","sender":"phone",
                "peer":"fe80::1","waits":false}));
            let rows = tr.devices(&Settings::default());
            assert_eq!(rows.len(), 1);
            assert_eq!(rows[0]["forAsk"], true);
            assert_eq!(rows[0]["stale"], false);
            air(core, tr, json!({"event":"lost","id":"rx","reason":"cancelled"}));
            assert!(tr.finished());
            assert!(tr.devices(&Settings::default()).is_empty());
        });
    }

    #[test]
    fn reverse_receive_keeps_live_offer_when_search_stops_then_restarts() {
        with_airdrop(|core, tr| {
            let publish = |tr: &mut Transfers, target: &str| {
                air(core, tr, json!({"event":"peer","id":"fe80::1","address":"fe80::1",
                    "targetId":target,"name":"phone"}));
            };
            publish(tr, "airdrop:one");
            air(core, tr, json!({"event":"asked","id":"rx","sender":"phone","peer":"fe80::1","waits":false}));
            air(core, tr, json!({"event":"incoming","id":"rx","done":1,"total":2}));
            air(core, tr, json!({"event":"peer_gone","id":"fe80::1"}));
            assert!(tr.has_air_work() && tr.peers[0].for_ask);
            publish(tr, "airdrop:two");
            let rows = tr.devices(&Settings::default());
            assert_eq!(rows.len(), 1);
            assert_eq!(rows[0]["id"], "airdrop:two");
            assert_eq!(rows[0]["ask"]["progress"], 0.5);
            air(core, tr, json!({"event":"stored","id":"rx","names":["a.txt"]}));
            assert!(!tr.has_air_work());
            assert!(tr.peers[0].ask.is_none());
        });
    }

    #[test]
    fn reverse_receive_recovers_progress_after_missed_ask() {
        with_airdrop(|core, tr| {
            air(core, tr, json!({"event":"incoming","id":"rx","address":"fe80::9","done":50,"total":100}));
            assert_eq!(tr.radio_activity(), (true,false));
            assert_eq!(tr.devices(&Settings::default())[0]["ask"]["progress"], 0.5);
            air(core, tr, json!({"event":"lost","id":"rx","reason":"cancelled"}));
            assert!(tr.finished() && tr.peers.is_empty());
        });
    }

    #[test]
    fn reverse_receive_engine_ready_drops_old_handles_only() {
        with_airdrop(|core, tr| {
            tr.peers.push(PeerDevice::new("ls:other","other","localsend"));
            air(core, tr, json!({"event":"peer","id":"fe80::1","targetId":"airdrop:old","name":"phone"}));
            air(core, tr, json!({"event":"asked","id":"rx","sender":"phone","waits":false}));
            air(core, tr, json!({"event":"ready"}));
            assert!(tr.air_targets.is_empty() && tr.finished());
            assert_eq!(tr.peers.len(), 1);
            assert_eq!(tr.peers[0].id,"ls:other");
        });
    }

    #[test]
    fn air_selection_cannot_follow_reused_address() {
        let tmp = tempfile::tempdir().unwrap();
        let core = CoreRuntime::new(
            nekodrop_core::persistence::AppPaths::new(tmp.path(), tmp.path()),
            vec![],
        );
        let mut tr = Transfers::default();
        for target in ["airdrop:first", "airdrop:second"] {
            tr.event(&core, &json!({"protocol":"airdrop","data":{
                "event":"peer", "id":"fe80::1","targetId":target,"name":"phone"
            }})).unwrap();
        }
        assert!(tr.stale.contains_key("airdrop:first"));
        assert!(!tr.stale.contains_key("airdrop:second"));
        tr.event(&core, &json!({"protocol":"airdrop","data":{
            "event":"peer_gone","id":"fe80::1"
        }})).unwrap();
        assert!(tr.stale.contains_key("airdrop:second"));
        assert!(tr.air_targets.is_empty());
    }

    #[test]
    fn reverse_receive_send_feedback_expires_without_removing_live_phone() {
        for (state, ms) in [("sent", 3500), ("cancelled", 2200)] {
            with_airdrop(|core, tr| {
                let mut p = PeerDevice::new("phone","phone","airdrop");
                p.busy = true;
                tr.peers.push(p);
                tr.outgoing.insert("tx".into(), Outgoing {
                    device:"phone".into(), items:vec!["a.txt".into()], relay_from:None,
                    progress:0., armed:None, meter:Meter::default(),
                });
                let before = Instant::now();
                air(core, tr, json!({"event":"send","id":"tx","state":state}));
                assert!(!tr.reset_completed(before + std::time::Duration::from_millis(ms-1)));
                assert_eq!(tr.peers[0].state, state);
                assert!(tr.reset_completed(Instant::now() + std::time::Duration::from_millis(ms)));
                assert_eq!(tr.peers[0].state, "");
                assert!(tr.finished());
            });
        }
    }

    #[test]
    fn rate_and_partial_completion() {
        let mut meter = Meter::default();
        let t = Instant::now();
        meter.update(0, t);
        meter.update(1024, t + std::time::Duration::from_millis(100));
        assert_eq!(meter.label("42%".into(), true), "42%");
        meter.update(262144, t + std::time::Duration::from_millis(250));
        assert_eq!(meter.label("42%".into(), true), "42% · 1.0 MB/s");
        assert_eq!(meter.label("42%".into(), false), "42%");
        let tmp = tempfile::tempdir().unwrap();
        let core = CoreRuntime::new(
            nekodrop_core::persistence::AppPaths::new(tmp.path(), tmp.path()),
            vec![],
        );
        let mut x = Transfers::default();
        let mut peer = PeerDevice::new("test", "Phone", "airdrop");
        peer.busy = true;
        x.peers.push(peer);
        x.outgoing.insert(
            "job".into(),
            Outgoing {
                device: "test".into(),
                relay_from: None,
                items: vec!["a.txt".into(), "b.txt".into()],
                progress: 0.,
                armed: None,
                meter: Meter::default(),
            },
        );
        x.event(&core,&json!({"protocol":"airdrop","data":{"event":"send","id":"job","state":"done","allFilesSent":false,"sentItems":[1]}})).unwrap();
        assert!(x.outgoing.is_empty() && !x.peers[0].busy);
        assert_eq!(x.peers[0].state, "partial");
        let history = core.history();
        assert_eq!(history.len(), 2);
        assert!(history
            .iter()
            .any(|r| r.status == "done" && r.paths == ["b.txt"]));
        assert!(history
            .iter()
            .any(|r| r.status == "failed" && r.paths == ["a.txt"]));
    }
}

#[test]
fn radio_yield_tracks_parallel_airdrop_jobs_and_mta() {
    let mut tr = Transfers::default();
    for (id, protocol) in [("a","airdrop"),("b","airdrop"),("c","mta2")] {
        tr.peers.push(PeerDevice::new(id,id,protocol));
    }
    tr.peers[0].busy = true;
    tr.peers[0].state = "asking".into();
    assert_eq!(tr.radio_activity(), (false,false));
    tr.peers[0].state = "sending".into();
    assert_eq!(tr.radio_activity(), (true,false));
    tr.peers[1].busy = true;
    tr.peers[1].state = "finishing".into();
    tr.peers[0].busy = false;
    tr.peers[2].busy = true;
    assert_eq!(tr.radio_activity(), (true,true));
    tr.peers[1].busy = false;
    assert_eq!(tr.radio_activity(), (false,true));
    tr.peers[2].busy = false;
    assert_eq!(tr.radio_activity(), (false,false));
}

#[test]
fn mtav1_unsupported_peer_projects_status_blocks_send_and_joins_yield_workers() {
    let mut tr = Transfers::default();
    let dir = tempfile::tempdir().unwrap();
    let core = CoreRuntime::new(
        nekodrop_core::persistence::AppPaths::new(dir.path(), dir.path()),
        Vec::new(),
    );
    tr.workers.insert("mtav1".into());
    assert!(tr.yield_workers().any(|w| w == "mtav1"));

    tr.event(
        &core,
        &json!({
            "protocol": "mtav1",
            "data": {
                "event": "peer",
                "id": "mtav1:80f1",
                "name": "vivo X200",
                "model": "vivo · MTA v1",
                "unsupported": true
            }
        }),
    )
    .unwrap();

    let rows = tr.devices(&Settings::default());
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["unsupported"], true);
    assert_eq!(rows[0]["status"], L::t("dev.mtaV1"));
    assert!(tr
        .send(&core, vec!["C:\\tmp\\a.txt".into()], vec!["mtav1:80f1".into()])
        .is_err());

    tr.set_service_concurrent(true);
    let rows_concurrent = tr.devices(&Settings::default());
    assert_eq!(rows_concurrent[0]["unsupported"], true);
    assert_eq!(rows_concurrent[0]["status"], L::t("mtav1.concurrentHint"));
    let send_err = tr
        .send(&core, vec!["C:\\tmp\\a.txt".into()], vec!["mtav1:80f1".into()])
        .unwrap_err();
    assert_eq!(send_err, L::t("mtav1.concurrentHint"));
    tr.set_service_concurrent(false);

    tr.event(
        &core,
        &json!({
            "protocol": "mtav1",
            "data": { "event": "radio_need", "id": "rx1", "on": true }
        }),
    )
    .unwrap();
    assert!(tr.mtav1_busy());
    tr.event(
        &core,
        &json!({
            "protocol": "mtav1",
            "data": { "event": "radio_need", "id": "rx1", "on": false }
        }),
    )
    .unwrap();
    assert!(!tr.mtav1_busy());

    let mut busy_peer = PeerDevice::new("mtav1:80f2", "Peer", "mtav1");
    busy_peer.busy = true;
    tr.peers.push(busy_peer);
    assert!(tr.mtav1_busy());
}
