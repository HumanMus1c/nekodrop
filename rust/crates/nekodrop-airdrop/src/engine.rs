// SPDX-License-Identifier: GPL-2.0-only
//! The engine's shared state: events to the driving program, the settings the
//! receiver reads on every request, and the incoming transfers it holds.
use crate::extract::{live_photos, Stored};
use serde_json::{json, Map, Value};
use std::collections::{HashMap, HashSet};
use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tokio::sync::{oneshot, Notify};

pub const PROTOCOL: u32 = 1;
pub const PROGRESS_GAP: Duration = Duration::from_millis(100);
pub const ASK_LONGEST: Duration = Duration::from_secs(300);
/// Large media can take iOS well over 30 s to prepare before /Upload (#444).
pub const UPLOAD_DUE: Duration = Duration::from_secs(120);

/// One JSON event a line on standard output.
pub struct Events {
    out: Mutex<Box<dyn Write + Send>>,
    pub closed: AtomicBool,
}

impl Events {
    pub fn stdout() -> Arc<Events> {
        Arc::new(Events { out: Mutex::new(Box::new(std::io::stdout())), closed: AtomicBool::new(false) })
    }

    pub fn say(&self, event: &str, fields: Value) {
        let mut m = Map::new();
        m.insert("event".into(), Value::String(event.into()));
        if let Value::Object(f) = fields {
            m.extend(f);
        }
        let mut line = serde_json::to_vec(&Value::Object(m)).unwrap_or_default();
        line.push(b'\n');
        let mut out = self.out.lock().unwrap_or_else(|e| e.into_inner());
        if out.write_all(&line).and_then(|_| out.flush()).is_err() {
            self.closed.store(true, Ordering::Relaxed);
        }
    }
}

/// What the receiver reads on every request, so a change applies to the next one.
#[derive(Clone)]
pub struct SettingsData {
    pub name: String,
    pub model: String,
    pub dest: PathBuf,
    pub ask: bool,
    pub port: u16,
    pub flags: u32,
    pub max_receive_percent: u64,
    pub interface_index: u32,
    pub preserve_timestamps: bool,
    pub original_media: bool,
}

pub type Settings = Arc<Mutex<SettingsData>>;

pub fn public(s: &SettingsData) -> Value {
    json!({"name": s.name, "folder": s.dest.to_string_lossy(), "ask": s.ask})
}

/// One incoming transfer from its ask to its last file.
pub struct Accepted {
    pub key: String,
    pub total: Mutex<Option<u64>>,
    pub address: Mutex<Option<String>>,
    pub folder: Mutex<Option<PathBuf>>,
    pub uploading: AtomicBool,
    pub cancelled: AtomicBool,
    pub links_stored: AtomicBool,
    pub abort: Notify,
    said: Mutex<Option<Instant>>,
}

impl Accepted {
    fn new(key: String, total: Option<u64>, address: Option<String>) -> Arc<Self> {
        Arc::new(Accepted {
            key,
            total: Mutex::new(total),
            address: Mutex::new(address),
            folder: Mutex::new(None),
            uploading: AtomicBool::new(false),
            cancelled: AtomicBool::new(false),
            links_stored: AtomicBool::new(false),
            abort: Notify::new(),
            said: Mutex::new(None),
        })
    }
    fn addr(&self) -> Value {
        self.address.lock().unwrap_or_else(|e| e.into_inner()).clone().map(Value::String).unwrap_or(Value::Null)
    }
}

/// A file as the ask announces it.
pub struct Announced {
    pub name: String,
    pub size: Option<u64>,
    pub kind: String,
}

/// Turns what the receiver sees into events, and holds a sender's ask until
/// the driving program answers it.
pub struct Incoming {
    pub events: Arc<Events>,
    pub settings: Settings,
    // The channel is already in use during /Ask and while iOS prepares the
    // upload. Keep this separate from the elapsed upload timer for BLE yield.
    pending: Mutex<HashSet<String>>,
    waiting: Mutex<HashMap<String, oneshot::Sender<bool>>>,
    active: Mutex<HashMap<String, Arc<Accepted>>>,
    receiving_since: Mutex<Option<Instant>>,
    next: AtomicU64,
}

impl Incoming {
    pub fn new(events: Arc<Events>, settings: Settings) -> Arc<Self> {
        Arc::new(Incoming {
            events,
            settings,
            pending: Mutex::new(HashSet::new()),
            waiting: Mutex::new(HashMap::new()),
            active: Mutex::new(HashMap::new()),
            receiving_since: Mutex::new(None),
            next: AtomicU64::new(1),
        })
    }

    /// Say a request; with `waits` the answer arrives on the receiver.
    #[allow(clippy::too_many_arguments)]
    pub fn open(
        &self,
        sender: Value,
        model: Value,
        files: &[Announced],
        urls: &[String],
        waits: bool,
        contact: bool,
        icon: String,
        address: Option<String>,
    ) -> (Arc<Accepted>, Option<oneshot::Receiver<bool>>) {
        let key = format!("r{}", self.next.fetch_add(1, Ordering::Relaxed));
        self.pending.lock().unwrap().insert(key.clone());
        let rx = waits.then(|| {
            let (tx, rx) = oneshot::channel();
            self.waiting.lock().unwrap_or_else(|e| e.into_inner()).insert(key.clone(), tx);
            rx
        });
        let sizes: Vec<Option<u64>> = files.iter().map(|f| f.size).collect();
        let total = (!sizes.is_empty() && sizes.iter().all(|s| s.is_some())).then(|| sizes.iter().map(|s| s.unwrap()).sum::<u64>());
        let fl: Vec<Value> = files.iter().map(|f| json!({"name": f.name, "size": f.size, "type": f.kind})).collect();
        self.events.say(
            "asked",
            json!({"id": key, "sender": sender, "model": model, "files": fl, "links": urls.len(), "urls": urls,
                   "contact": contact, "icon": icon, "total": total, "waits": waits, "peer": address, "address": address}),
        );
        (Accepted::new(key, total, address), rx)
    }

    pub fn forget(&self, key: &str) {
        self.waiting.lock().unwrap_or_else(|e| e.into_inner()).remove(key);
    }

    pub fn busy(&self) -> bool {
        !self.pending.lock().unwrap().is_empty() || self.receiving_for().is_some()
    }

    fn end_offer(&self, acc: &Accepted) {
        self.pending.lock().unwrap().remove(&acc.key);
    }

    pub fn answered(&self, acc: &Accepted, how: &str) {
        if how != "accepted" { self.end_offer(acc); }
        self.events.say("answered", json!({"id": acc.key, "how": how, "peer": acc.addr(), "address": acc.addr()}));
    }

    pub fn answer(&self, key: &str, accept: bool) -> bool {
        match self.waiting.lock().unwrap_or_else(|e| e.into_inner()).remove(key) {
            Some(tx) => {
                let _ = tx.send(accept);
                true
            }
            None => false,
        }
    }

    /// Give up on an accepted sender that uploads nothing.
    pub fn watch_overdue(self: &Arc<Self>, acc: Arc<Accepted>) {
        let me = self.clone();
        tokio::spawn(async move {
            tokio::time::sleep(UPLOAD_DUE).await;
            if !acc.uploading.swap(true, Ordering::AcqRel) {
                me.end_offer(&acc);
                me.events.say("lost", json!({"id": acc.key, "reason": "nothing arrived", "peer": acc.addr(), "address": acc.addr()}));
            }
        });
    }

    /// The sender went away between /Ask and /Upload: say so now rather than
    /// after UPLOAD_DUE.
    pub fn ask_abandoned(&self, acc: &Accepted) {
        if acc.cancelled.load(Ordering::Acquire) || acc.uploading.swap(true, Ordering::AcqRel) {
            return;
        }
        self.end_offer(acc);
        self.events.say("lost", json!({"id": acc.key, "reason": "connection lost before upload", "peer": acc.addr(), "address": acc.addr()}));
    }

    pub fn upload_started(&self, accepted: Option<Arc<Accepted>>, total: Option<u64>, address: Option<String>) -> Option<Arc<Accepted>> {
        let acc = match accepted {
            None => {
                // Asking first means nothing comes in that was not asked about.
                if self.settings.lock().unwrap_or_else(|e| e.into_inner()).ask {
                    return None;
                }
                let (a, _) = self.open(Value::Null, Value::Null, &[], &[], false, false, String::new(), address.clone());
                self.answered(&a, "accepted");
                a
            }
            Some(a) => {
                if a.uploading.load(Ordering::Acquire) {
                    return None;
                }
                a
            }
        };
        {
            let mut active = self.active.lock().unwrap_or_else(|e| e.into_inner());
            if acc.cancelled.load(Ordering::Acquire) {
                return None;
            }
            acc.uploading.store(true, Ordering::Release);
            if active.is_empty() {
                *self.receiving_since.lock().unwrap_or_else(|e| e.into_inner()) = Some(Instant::now());
            }
            active.insert(acc.key.clone(), acc.clone());
        }
        self.end_offer(&acc);
        if total.is_some() {
            *acc.total.lock().unwrap_or_else(|e| e.into_inner()) = total;
        }
        *acc.folder.lock().unwrap_or_else(|e| e.into_inner()) = Some(self.settings.lock().unwrap_or_else(|e| e.into_inner()).dest.clone());
        {
            let mut a = acc.address.lock().unwrap_or_else(|e| e.into_inner());
            if a.is_none() {
                *a = address;
            }
        }
        if acc.links_stored.load(Ordering::Acquire) {
            return Some(acc);
        }
        let t = *acc.total.lock().unwrap_or_else(|e| e.into_inner());
        self.events.say("incoming", json!({"id": acc.key, "done": 0, "total": t, "peer": acc.addr(), "address": acc.addr()}));
        Some(acc)
    }

    pub fn progress(&self, acc: &Accepted, done: u64) {
        if acc.links_stored.load(Ordering::Acquire) { return; }
        let now = Instant::now();
        {
            let mut said = acc.said.lock().unwrap_or_else(|e| e.into_inner());
            if said.is_some_and(|t| now.duration_since(t) < PROGRESS_GAP) {
                return;
            }
            *said = Some(now);
        }
        let total = *acc.total.lock().unwrap_or_else(|e| e.into_inner());
        // A peer may advertise a smaller estimate than the extracted payload.
        let shown = total.map_or(done, |t| done.min(t));
        self.events.say("incoming", json!({"id": acc.key, "done": shown, "total": total, "peer": acc.addr(), "address": acc.addr()}));
    }

    pub fn receiving_for(&self) -> Option<Duration> {
        if self.active.lock().unwrap_or_else(|e| e.into_inner()).is_empty() {
            return None;
        }
        self.receiving_since.lock().unwrap_or_else(|e| e.into_inner()).map(|t| t.elapsed())
    }

    pub fn cancel(&self, key: &str) -> bool {
        if self.answer(key, false) {
            return true;
        }
        let acc = self.active.lock().unwrap_or_else(|e| e.into_inner()).get(key).cloned();
        match acc {
            Some(a) => {
                a.cancelled.store(true, Ordering::Release);
                a.abort.notify_one();
                true
            }
            None => false,
        }
    }

    // A mixed link offer was reported stored during /Ask. Its optional
    // sidecar still owns a radio slot but must not start a second UI job.
    fn finish_upload(&self, acc: &Accepted) -> bool {
        self.end_offer(acc);
        self.active.lock().unwrap_or_else(|e| e.into_inner()).remove(&acc.key);
        !acc.links_stored.load(Ordering::Acquire)
    }

    pub fn stored(&self, acc: &Accepted, names: &[Stored]) {
        if !self.finish_upload(acc) { return; }
        let preserve = self.settings.lock().unwrap_or_else(|e| e.into_inner()).preserve_timestamps;
        let mut times = Map::new();
        if preserve {
            for s in names {
                if s.mtime.is_some() || s.ctime.is_some() || s.atime.is_some() {
                    let mut r = Map::new();
                    if let Some(v) = s.mtime { r.insert("mtime".into(), json!(v)); }
                    if let Some(v) = s.ctime { r.insert("ctime".into(), json!(v)); }
                    if let Some(v) = s.atime { r.insert("atime".into(), json!(v)); }
                    times.insert(s.name.clone(), Value::Object(r));
                }
            }
        }
        let folder = acc.folder.lock().unwrap_or_else(|e| e.into_inner()).clone().unwrap_or_else(|| self.settings.lock().unwrap_or_else(|e| e.into_inner()).dest.clone());
        let list: Vec<&str> = names.iter().map(|s| s.name.as_str()).collect();
        let mut fields = json!({"id": acc.key, "folder": folder.to_string_lossy(), "names": list, "live": live_photos(names),
                                "peer": acc.addr(), "address": acc.addr()});
        if !times.is_empty() {
            fields["times"] = Value::Object(times);
        }
        self.events.say("stored", fields);
    }

    pub fn failed(&self, acc: &Accepted, reason: &str) {
        if !self.finish_upload(acc) { return; }
        self.events.say("lost", json!({"id": acc.key, "reason": reason, "peer": acc.addr(), "address": acc.addr()}));
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    struct Shared(Arc<Mutex<Vec<u8>>>);
    impl Write for Shared {
        fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
            self.0.lock().unwrap_or_else(|e| e.into_inner()).extend_from_slice(b);
            Ok(b.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    pub(crate) fn incoming() -> (Arc<Incoming>, Arc<Mutex<Vec<u8>>>) {
        let buf = Arc::new(Mutex::new(Vec::new()));
        let events = Arc::new(Events { out: Mutex::new(Box::new(Shared(buf.clone()))), closed: AtomicBool::new(false) });
        let settings = Arc::new(Mutex::new(SettingsData {
            name: "t".into(),
            model: "m".into(),
            dest: PathBuf::from("."),
            ask: false,
            port: 0,
            flags: 0,
            max_receive_percent: 30,
            interface_index: 0,
            preserve_timestamps: true,
            original_media: false,
        }));
        (Incoming::new(events, settings), buf)
    }

    pub(crate) fn lost_reasons(buf: &Arc<Mutex<Vec<u8>>>) -> Vec<String> {
        String::from_utf8_lossy(&buf.lock().unwrap_or_else(|e| e.into_inner()))
            .lines()
            .filter_map(|l| serde_json::from_str::<Value>(l).ok())
            .filter(|v| v["event"] == "lost")
            .map(|v| v["reason"].as_str().unwrap_or_default().to_string())
            .collect()
    }

    #[test]
    fn incoming_has_priority_from_offer_until_last_transfer_ends() {
        let (inc, _) = incoming();
        let offer = || inc.open(Value::Null, Value::Null, &[], &[], false, false, String::new(), None).0;
        assert!(!inc.busy());
        let first = offer();
        assert!(inc.busy());
        inc.answered(&first, "accepted");
        assert!(inc.busy() && inc.receiving_for().is_none());
        let second = offer();
        inc.answered(&second, "declined");
        assert!(inc.busy());
        inc.upload_started(Some(first.clone()), None, None).unwrap();
        assert!(inc.busy() && inc.receiving_for().is_some());
        inc.failed(&first, "cancelled");
        assert!(!inc.busy());
        let links = offer();
        inc.stored(&links, &[]);
        assert!(!inc.busy());
    }

    #[test]
    fn link_sidecar_does_not_reopen_a_completed_receive() {
        let (inc, buf) = incoming();
        let (acc, _) = inc.open(Value::Null, Value::Null, &[], &[], false, false, String::new(), None);
        inc.stored(&acc, &[]);
        acc.links_stored.store(true, Ordering::Release);
        let len = buf.lock().unwrap().len();
        inc.upload_started(Some(acc.clone()), None, None).unwrap();
        inc.progress(&acc, 12);
        inc.stored(&acc, &[]);
        assert!(!inc.busy());
        assert_eq!(buf.lock().unwrap().len(), len);
    }

    #[test]
    fn upload_grace_is_two_minutes() {
        assert_eq!(UPLOAD_DUE, Duration::from_secs(120));
    }

    #[test]
    fn abandoned_ask_is_lost_once_and_not_after_upload() {
        let (inc, buf) = incoming();
        let (acc, _) = inc.open(Value::Null, Value::Null, &[], &[], false, false, String::new(), None);
        inc.ask_abandoned(&acc);
        inc.ask_abandoned(&acc);
        assert_eq!(lost_reasons(&buf), vec!["connection lost before upload".to_string()]);
        // The overdue timer finds it handled.
        assert!(acc.uploading.load(Ordering::Acquire));

        let (inc, buf) = incoming();
        let (acc, _) = inc.open(Value::Null, Value::Null, &[], &[], false, false, String::new(), None);
        assert!(inc.upload_started(Some(acc.clone()), None, None).is_some());
        inc.ask_abandoned(&acc);
        assert!(lost_reasons(&buf).is_empty());
    }
}
