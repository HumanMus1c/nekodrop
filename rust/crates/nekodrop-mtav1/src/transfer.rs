// SPDX-License-Identifier: GPL-2.0-only
// Protocol parsing and brand recognition derived from ZenShare / CatShare (MIT):
// Copyright 2025 Midori Kochiya
// Copyright 2026 HumanMus1c

//! Synchronous HTTPS/WSS server and Stored `{index}/{filename}` ZIP archive preparation for MTA v1.

use std::fs::File;
use std::io::{Read, Seek, SeekFrom, Write};
use std::net::{IpAddr, SocketAddr, TcpListener, TcpStream};
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Condvar, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use nekodrop_transfer::atomic::AtomicTempFile;
use nekodrop_transfer::names::sanitize_incoming_name;
use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::pki_types::{CertificateDer, PrivateKeyDer, ServerName, UnixTime};
use rustls::{
    ClientConfig, ClientConnection, DigitallySignedStruct, ServerConfig, ServerConnection,
    SignatureScheme, StreamOwned,
};
use tungstenite::handshake::derive_accept_key;
use tungstenite::protocol::frame::coding::CloseCode;
use tungstenite::protocol::{CloseFrame, Role};
use tungstenite::{Message, WebSocket};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

use crate::crypto::{
    generate_task_id, make_send_request, make_status, make_version_negotiation, FileSpec,
    SendRequest, TransferStatus, WsMessage, PROTOCOL_VERSION, STATUS_OK, STATUS_USER_REFUSE,
};

const CHUNK_SIZE: usize = 256 * 1024;
const PROGRESS_INTERVAL: Duration = Duration::from_millis(80);
const MAX_HTTP_HEADER_BYTES: usize = 16 * 1024;
const FINAL_STATUS_GRACE: Duration = Duration::from_secs(5);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SendOutcome {
    Done,
    Declined,
    Failed(String),
    Cancelled,
}

pub type ProgressFn = Arc<dyn Fn(u64, u64) + Send + Sync>;

#[derive(Debug, Default)]
struct ServiceRadioState {
    effective_mode: Option<String>,
    radio: Option<String>,
    mode_changing: bool,
}

/// Tracks sanitized `service_state` updates and coordinates waiting for Windows to own Wi-Fi.
#[derive(Debug, Default)]
pub struct ServiceRadioGate {
    state: Mutex<ServiceRadioState>,
    changed: Condvar,
}

impl ServiceRadioGate {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Apply a `service_state` payload. Returns `true` if `is_concurrent()` changed.
    pub fn update(&self, msg: &serde_json::Value) -> bool {
        let mut guard = self.state.lock().unwrap();
        let was_concurrent = guard.effective_mode.as_deref() == Some("concurrent");
        if let Some(mode) = msg["effectiveMode"]
            .as_str()
            .or_else(|| msg["mode"].as_str())
        {
            guard.effective_mode = Some(mode.to_owned());
        }
        if let Some(radio) = msg["radio"].as_str() {
            guard.radio = Some(radio.to_owned());
        }
        if let Some(changing) = msg["modeChanging"].as_bool() {
            guard.mode_changing = changing;
        }
        let now_concurrent = guard.effective_mode.as_deref() == Some("concurrent");
        self.changed.notify_all();
        was_concurrent != now_concurrent
    }

    #[must_use]
    pub fn is_concurrent(&self) -> bool {
        self.state
            .lock()
            .unwrap()
            .effective_mode
            .as_deref()
            == Some("concurrent")
    }

    /// Wait until Windows owns the Wi-Fi adapter (`radio == "off"` and `!mode_changing`).
    /// Returns `Ok(true)` if we actually waited for the service to hand the card back,
    /// `Ok(false)` if the card was already idle (or no service state was reported).
    pub fn wait_until_windows_owns_wifi(
        &self,
        cancel: &AtomicBool,
        timeout: Duration,
    ) -> Result<bool, String> {
        let deadline = Instant::now() + timeout;
        let mut waited = false;
        let mut guard = self.state.lock().unwrap();
        loop {
            if cancel.load(Ordering::Relaxed) {
                return Err("cancelled".into());
            }
            if guard.effective_mode.as_deref() == Some("concurrent") {
                return Err("mtav1_concurrent".into());
            }
            let ready = guard.radio.is_none()
                || (guard.radio.as_deref() == Some("off") && !guard.mode_changing);
            if ready {
                return Ok(waited);
            }
            let now = Instant::now();
            if now >= deadline {
                return Err("timed out waiting for service to release Wi-Fi adapter".into());
            }
            waited = true;
            let step = deadline
                .saturating_duration_since(now)
                .min(Duration::from_millis(200));
            let (next, _) = self
                .changed
                .wait_timeout(guard, step)
                .map_err(|_| "radio gate poisoned".to_owned())?;
            guard = next;
        }
    }
}

// Windows assigns the GO address only after association. Resolve it at accept
// time, before TLS or activity tracking. Never fall back to another NIC.
pub type LocalEndpoint = Arc<dyn Fn(IpAddr) -> bool + Send + Sync>;

#[derive(Default)]
struct ControlPeer {
    active: Mutex<Option<IpAddr>>,
}

impl ControlPeer {
    fn claim(&self, ip: IpAddr) -> bool {
        let mut active = self.active.lock().unwrap();
        if active.is_some() {
            return false;
        }
        *active = Some(ip);
        true
    }

    fn allows(&self, ip: IpAddr) -> bool {
        *self.active.lock().unwrap() == Some(ip)
    }

    fn close(&self) {
        *self.active.lock().unwrap() = None;
    }
}

struct ServerShared {
    control: ControlPeer,
    device_name: String,
    sender_id: String,
    task_id: String,
    specs: Vec<FileSpec>,
    total_size: u64,
    zip_file: Mutex<File>,
    zip_len: u64,
    cancel: Arc<AtomicBool>,
    progress: ProgressFn,
    outcome_tx: mpsc::SyncSender<SendOutcome>,
    download_finished: AtomicBool,
    last_activity: Mutex<Instant>,
}

impl ServerShared {
    fn touch_activity(&self) {
        if let Ok(mut guard) = self.last_activity.lock() {
            *guard = Instant::now();
        }
    }

    fn idle_elapsed(&self) -> Duration {
        self.last_activity
            .lock()
            .map_or(Duration::ZERO, |t| t.elapsed())
    }
}

/// Prepared Stored ZIP payload (`{index}/{filename}`) + metadata for MTA v1.
pub struct PreparedZip {
    pub file: File,
    pub zip_len: u64,
    pub specs: Vec<FileSpec>,
    pub total_size: u64,
}

pub fn prepare_zip(paths: &[PathBuf], cancel: &AtomicBool) -> Result<PreparedZip, String> {
    let mut entries = Vec::<(PathBuf, String, FileSpec)>::new();
    for root in paths {
        collect_input(root, None, &mut entries, cancel)?;
    }
    if entries.is_empty() {
        return Err("no files selected to send".into());
    }

    let tmp = tempfile::tempfile().map_err(|e| format!("create temp zip: {e}"))?;
    let mut writer = ZipWriter::new(tmp);
    let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
    let mut specs = Vec::with_capacity(entries.len());
    let mut total_size = 0u64;

    for (idx, (path, rel, spec)) in entries.into_iter().enumerate() {
        if cancel.load(Ordering::Relaxed) {
            return Err("cancelled".into());
        }
        let archive_name = format!("{idx}/{}", rel.replace('\\', "/"));
        writer
            .start_file(&archive_name, opts)
            .map_err(|e| format!("zip entry header: {e}"))?;
        let mut src =
            File::open(&path).map_err(|e| format!("open {}: {e}", path.display()))?;
        let mut buf = vec![0u8; CHUNK_SIZE];
        loop {
            if cancel.load(Ordering::Relaxed) {
                return Err("cancelled".into());
            }
            let n = src
                .read(&mut buf)
                .map_err(|e| format!("read {}: {e}", path.display()))?;
            if n == 0 {
                break;
            }
            writer
                .write_all(&buf[..n])
                .map_err(|e| format!("write zip: {e}"))?;
        }
        total_size = total_size.saturating_add(spec.size);
        specs.push(spec);
    }

    let mut file = writer
        .finish()
        .map_err(|e| format!("finish zip: {e}"))?;
    let zip_len = file
        .seek(SeekFrom::End(0))
        .map_err(|e| format!("seek zip end: {e}"))?;
    file.seek(SeekFrom::Start(0))
        .map_err(|e| format!("rewind zip: {e}"))?;

    Ok(PreparedZip {
        file,
        zip_len,
        specs,
        total_size,
    })
}

fn collect_input(
    path: &Path,
    prefix: Option<&str>,
    out: &mut Vec<(PathBuf, String, FileSpec)>,
    cancel: &AtomicBool,
) -> Result<(), String> {
    if cancel.load(Ordering::Relaxed) {
        return Err("cancelled".into());
    }
    let meta = std::fs::metadata(path)
        .map_err(|e| format!("stat {}: {e}", path.display()))?;
    let leaf = path
        .file_name()
        .and_then(|n| n.to_str())
        .filter(|s| !s.is_empty())
        .unwrap_or("file");
    let rel = match prefix {
        Some(p) => format!("{p}/{leaf}"),
        None => leaf.to_owned(),
    };
    if meta.is_file() {
        out.push((
            path.to_path_buf(),
            rel,
            FileSpec {
                name: leaf.to_owned(),
                size: meta.len(),
                mime_type: guess_mime(path).to_owned(),
                text_content: None,
            },
        ));
    } else if meta.is_dir() {
        let mut children: Vec<PathBuf> = std::fs::read_dir(path)
            .map_err(|e| format!("read dir {}: {e}", path.display()))?
            .filter_map(|e| e.ok().map(|x| x.path()))
            .collect();
        children.sort();
        for child in children {
            collect_input(&child, Some(&rel), out, cancel)?;
        }
    }
    Ok(())
}

fn guess_mime(path: &Path) -> &'static str {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase());
    match ext.as_deref() {
        Some("jpg" | "jpeg") => "image/jpeg",
        Some("png") => "image/png",
        Some("gif") => "image/gif",
        Some("webp") => "image/webp",
        Some("mp4") => "video/mp4",
        Some("mkv") => "video/x-matroska",
        Some("mp3") => "audio/mpeg",
        Some("wav") => "audio/wav",
        Some("txt" | "log") => "text/plain",
        Some("pdf") => "application/pdf",
        Some("zip") => "application/zip",
        Some("apk") => "application/vnd.android.package-archive",
        _ => "application/octet-stream",
    }
}

/// Running ephemeral HTTPS/WSS server for one outgoing MTA v1 session.
pub struct SenderServer {
    pub port: u16,
    pub task_id: String,
    stop: Arc<AtomicBool>,
    shared: Arc<ServerShared>,
    outcome_rx: mpsc::Receiver<SendOutcome>,
    accept_handle: Option<thread::JoinHandle<()>>,
}

impl SenderServer {
    pub fn start(
        device_name: String,
        sender_id: String,
        prepared: PreparedZip,
        extra_ips: &[IpAddr],
        allowed_local: LocalEndpoint,
        cancel: Arc<AtomicBool>,
        progress: ProgressFn,
    ) -> Result<Self, String> {
        let tls_cfg = build_server_tls_config(extra_ips)?;
        let listener = TcpListener::bind(("0.0.0.0", 0))
            .map_err(|e| format!("bind HTTPS/WSS server: {e}"))?;
        listener
            .set_nonblocking(true)
            .map_err(|e| format!("set_nonblocking: {e}"))?;
        let port = listener
            .local_addr()
            .map_err(|e| format!("local_addr: {e}"))?
            .port();

        let task_id = generate_task_id();
        let (outcome_tx, outcome_rx) = mpsc::sync_channel(8);
        let shared = Arc::new(ServerShared {
            control: ControlPeer::default(),
            device_name,
            sender_id,
            task_id: task_id.clone(),
            specs: prepared.specs,
            total_size: prepared.total_size,
            zip_file: Mutex::new(prepared.file),
            zip_len: prepared.zip_len,
            cancel,
            progress,
            outcome_tx,
            download_finished: AtomicBool::new(false),
            last_activity: Mutex::new(Instant::now()),
        });

        let stop = Arc::new(AtomicBool::new(false));
        let stop_loop = Arc::clone(&stop);
        let shared_loop = Arc::clone(&shared);
        let accept_handle = thread::spawn(move || {
            while !stop_loop.load(Ordering::Relaxed) && !shared_loop.cancel.load(Ordering::Relaxed)
            {
                match listener.accept() {
                    Ok((stream, peer)) => {
                        if !stream.local_addr().is_ok_and(|addr| allowed_local(addr.ip()))
                            || peer.ip().is_unspecified()
                        {
                            continue;
                        }
                        let tls = Arc::clone(&tls_cfg);
                        let sh = Arc::clone(&shared_loop);
                        let st = Arc::clone(&stop_loop);
                        thread::spawn(move || serve_tls_connection(stream, tls, sh, st));
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        thread::sleep(Duration::from_millis(25));
                    }
                    Err(e) => {
                        eprintln!("mtav1: server accept error: {e}");
                        thread::sleep(Duration::from_millis(50));
                    }
                }
            }
        });

        Ok(Self {
            port,
            task_id,
            stop,
            shared,
            outcome_rx,
            accept_handle: Some(accept_handle),
        })
    }

    pub fn wait_outcome(&self, cancel: &AtomicBool, idle_timeout: Duration) -> SendOutcome {
        self.shared.touch_activity();
        loop {
            if cancel.load(Ordering::Relaxed) {
                self.stop.store(true, Ordering::Relaxed);
                return SendOutcome::Cancelled;
            }
            match self.outcome_rx.recv_timeout(Duration::from_millis(150)) {
                Ok(out) => {
                    self.stop.store(true, Ordering::Relaxed);
                    return out;
                }
                Err(mpsc::RecvTimeoutError::Timeout) => {
                    let idle = self.shared.idle_elapsed();
                    if self.shared.download_finished.load(Ordering::Acquire)
                        && idle >= FINAL_STATUS_GRACE
                    {
                        self.stop.store(true, Ordering::Relaxed);
                        return SendOutcome::Done;
                    }
                    if idle >= idle_timeout {
                        self.stop.store(true, Ordering::Relaxed);
                        return SendOutcome::Failed("peer connection timed out".into());
                    }
                }
                Err(mpsc::RecvTimeoutError::Disconnected) => {
                    return SendOutcome::Failed("server stopped unexpectedly".into());
                }
            }
        }
    }
}

impl Drop for SenderServer {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(h) = self.accept_handle.take() {
            let _ = h.join();
        }
    }
}

#[allow(deprecated)]
fn build_server_tls_config(extra_ips: &[IpAddr]) -> Result<Arc<ServerConfig>, String> {
    let _ = rustls::crypto::ring::default_provider().install_default();
    let mut sans = vec![
        "localhost".to_owned(),
        "127.0.0.1".to_owned(),
        "192.168.137.1".to_owned(),
        "192.168.49.1".to_owned(),
    ];
    for ip in extra_ips {
        let s = ip.to_string();
        if !sans.contains(&s) {
            sans.push(s);
        }
    }
    let ck = rcgen::generate_simple_self_signed(sans)
        .map_err(|e| format!("generate TLS cert: {e}"))?;
    let cert_der = ck.cert.der().clone();
    let key_der = PrivateKeyDer::try_from(ck.key_pair.serialize_der())
        .map_err(|e| format!("encode TLS key: {e}"))?;
    let mut cfg = ServerConfig::builder()
        .with_no_client_auth()
        .with_single_cert(vec![cert_der], key_der)
        .map_err(|e| format!("ServerConfig: {e}"))?;
    cfg.alpn_protocols = vec![b"http/1.1".to_vec()];
    Ok(Arc::new(cfg))
}

fn serve_tls_connection(
    stream: TcpStream,
    tls_cfg: Arc<ServerConfig>,
    shared: Arc<ServerShared>,
    stop: Arc<AtomicBool>,
) {
    let Ok(peer) = stream.peer_addr() else { return };
    let _ = stream.set_nonblocking(false);
    let _ = stream.set_read_timeout(Some(Duration::from_secs(30)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(30)));

    let conn = match ServerConnection::new(tls_cfg) {
        Ok(c) => c,
        Err(_) => return,
    };
    let mut tls = StreamOwned::new(conn, stream);

    let head = match read_http_head(&mut tls) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("mtav1: server TLS/HTTP head error: {e}");
            return;
        }
    };
    if stop.load(Ordering::Acquire) || shared.cancel.load(Ordering::Acquire) {
        return;
    }
    let (path, query) = match head.target.split_once('?') {
        Some((p, q)) => (p, q),
        None => (head.target.as_str(), ""),
    };

    if head.method == "GET" && path == "/websocket" {
        let ws_key = head
            .headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case("sec-websocket-key"))
            .map(|(_, v)| v.as_str());
        let Some(ws_key) = ws_key else {
            let _ = tls.write_all(b"HTTP/1.1 400 Bad Request\r\nContent-Length: 0\r\n\r\n");
            let _ = tls.flush();
            return;
        };
        if !shared.control.claim(peer.ip()) {
            let _ = tls.write_all(b"HTTP/1.1 409 Conflict\r\nContent-Length: 0\r\n\r\n");
            return;
        }
        let accept = derive_accept_key(ws_key.as_bytes());
        let resp = format!(
            "HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: {accept}\r\n\r\n"
        );
        if tls.write_all(resp.as_bytes()).is_err() || tls.flush().is_err() {
            shared.control.close();
            return;
        }
        let ws = WebSocket::from_raw_socket(tls, Role::Server, None);
        run_sender_ws(ws, &shared, &stop);
        shared.control.close();
    } else if head.method == "GET" && path == "/download" {
        let req_task = query
            .split('&')
            .filter_map(|p| p.split_once('='))
            .find(|(k, _)| *k == "taskId")
            .map(|(_, v)| v);
        if !shared.control.allows(peer.ip()) || req_task != Some(shared.task_id.as_str()) {
            let _ = tls.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\n\r\n");
            let _ = tls.flush();
            return;
        }
        serve_zip_download(&mut tls, &shared, &stop);
    } else {
        let _ = tls.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\n\r\n");
        let _ = tls.flush();
    }
}

struct HttpRequestHead {
    method: String,
    target: String,
    headers: Vec<(String, String)>,
}

fn read_http_head<S: Read>(stream: &mut S) -> std::io::Result<HttpRequestHead> {
    let mut raw = Vec::with_capacity(512);
    let mut byte = [0u8; 1];
    loop {
        let n = stream.read(&mut byte)?;
        if n == 0 {
            return Err(std::io::Error::new(
                std::io::ErrorKind::UnexpectedEof,
                "EOF before end of HTTP headers",
            ));
        }
        raw.push(byte[0]);
        if raw.len() > MAX_HTTP_HEADER_BYTES {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "HTTP header too large",
            ));
        }
        if raw.ends_with(b"\r\n\r\n") {
            break;
        }
    }
    let text = std::str::from_utf8(&raw[..raw.len() - 4])
        .map_err(|_| std::io::Error::new(std::io::ErrorKind::InvalidData, "non-UTF-8 HTTP head"))?;
    let mut lines = text.split("\r\n");
    let req_line = lines
        .next()
        .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::InvalidData, "missing request line"))?;
    let mut parts = req_line.split_whitespace();
    let method = parts
        .next()
        .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::InvalidData, "missing method"))?
        .to_owned();
    let target = parts
        .next()
        .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::InvalidData, "missing target"))?
        .to_owned();

    let mut headers = Vec::new();
    for line in lines {
        if let Some((k, v)) = line.split_once(':') {
            headers.push((k.trim().to_owned(), v.trim().to_owned()));
        }
    }
    Ok(HttpRequestHead {
        method,
        target,
        headers,
    })
}

fn run_sender_ws(
    mut ws: WebSocket<StreamOwned<ServerConnection, TcpStream>>,
    shared: &ServerShared,
    stop: &AtomicBool,
) {
    shared.touch_activity();
    eprintln!("mtav1: ws connected");
    let _ = ws
        .get_mut()
        .get_mut()
        .set_read_timeout(Some(Duration::from_millis(250)));

    let mut msg_id = 0u32;
    let ver_msg = make_version_negotiation(msg_id, PROTOCOL_VERSION);
    msg_id += 1;
    if ws.send(Message::Text(ver_msg.serialize().into())).is_err() {
        let _ = shared
            .outcome_tx
            .send(SendOutcome::Failed("failed to send versionNegotiation".into()));
        return;
    }

    loop {
        if stop.load(Ordering::Relaxed) || shared.cancel.load(Ordering::Relaxed) {
            let _ = shared.outcome_tx.send(SendOutcome::Cancelled);
            return;
        }
        let msg = match ws.read() {
            Ok(Message::Text(text)) => {
                shared.touch_activity();
                text
            }
            Ok(Message::Ping(p)) => {
                shared.touch_activity();
                let _ = ws.send(Message::Pong(p));
                continue;
            }
            Ok(Message::Close(_)) => {
                let outcome = if shared.download_finished.load(Ordering::Acquire) {
                    SendOutcome::Done
                } else {
                    SendOutcome::Failed("peer closed websocket".into())
                };
                let _ = shared.outcome_tx.send(outcome);
                return;
            }
            Ok(_) => continue,
            Err(tungstenite::Error::Io(ref e))
                if matches!(
                    e.kind(),
                    std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                ) =>
            {
                continue;
            }
            Err(e) => {
                let outcome = if shared.download_finished.load(Ordering::Acquire) {
                    SendOutcome::Done
                } else {
                    SendOutcome::Failed(format!("websocket read failed: {e}"))
                };
                let _ = shared.outcome_tx.send(outcome);
                return;
            }
        };

        let Some(parsed) = WsMessage::parse(msg.as_str()) else {
            continue;
        };
        let lower = parsed.name.to_ascii_lowercase();
        match parsed.msg_type.as_str() {
            "ack" if lower == "versionnegotiation" => {
                eprintln!("mtav1: ws versionNegotiation acked; sending sendRequest");
                let req = build_send_request(shared);
                let req_msg = make_send_request(msg_id, &req);
                msg_id += 1;
                if ws.send(Message::Text(req_msg.serialize().into())).is_err() {
                    let _ = shared
                        .outcome_tx
                        .send(SendOutcome::Failed("failed to send sendRequest".into()));
                    return;
                }
            }
            "action" if lower == "status" => {
                let _ = ws.send(Message::Text(parsed.make_ack(None).serialize().into()));
                let outcome = match parsed
                    .payload
                    .as_ref()
                    .and_then(|v| serde_json::from_value::<TransferStatus>(v.clone()).ok())
                {
                    Some(st) if st.status_type == STATUS_OK => SendOutcome::Done,
                    Some(st) if st.status_type == STATUS_USER_REFUSE => SendOutcome::Declined,
                    Some(st) => SendOutcome::Failed(format!(
                        "peer reported status {}: {}",
                        st.status_type, st.reason
                    )),
                    None => SendOutcome::Failed("invalid status payload".into()),
                };
                eprintln!("mtav1: ws status outcome={outcome:?}");
                let _ = shared.outcome_tx.send(outcome);
                return;
            }
            "action" if lower == "wlanbandwidth" => {
                let _ = ws.send(Message::Text(parsed.make_ack(None).serialize().into()));
            }
            _ => {}
        }
    }
}

fn build_send_request(shared: &ServerShared) -> SendRequest {
    let count = shared.specs.len();
    let mime_type = if count == 1 {
        shared.specs[0].mime_type.clone()
    } else {
        let first = shared
            .specs
            .first()
            .map_or("application/octet-stream", |s| s.mime_type.as_str());
        if shared.specs.iter().all(|s| s.mime_type == first) {
            first.to_owned()
        } else {
            "*/*".to_owned()
        }
    };
    let file_name = shared
        .specs
        .first()
        .map_or_else(String::new, |s| s.name.clone());
    SendRequest {
        task_id: shared.task_id.clone(),
        id: shared.task_id.clone(),
        sender_id: shared.sender_id.clone(),
        sender_name: shared.device_name.clone(),
        file_name,
        mime_type,
        file_count: count,
        total_size: shared.total_size,
        thumbnail: None,
        cat_share_text: None,
    }
}

fn serve_zip_download(
    tls: &mut StreamOwned<ServerConnection, TcpStream>,
    shared: &ServerShared,
    stop: &AtomicBool,
) {
    shared.touch_activity();
    eprintln!("mtav1: download started len={}", shared.zip_len);
    let header = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: application/zip\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        shared.zip_len
    );
    if tls.write_all(header.as_bytes()).is_err() {
        return;
    }

    let mut file = match shared
        .zip_file
        .lock()
        .ok()
        .and_then(|f| f.try_clone().ok())
    {
        Some(f) => f,
        None => return,
    };
    if file.seek(SeekFrom::Start(0)).is_err() {
        return;
    }

    let mut buf = vec![0u8; CHUNK_SIZE];
    let mut sent = 0u64;
    let total = shared.zip_len.max(1);
    let mut last_emit = Instant::now() - Duration::from_secs(1);

    loop {
        if stop.load(Ordering::Relaxed) || shared.cancel.load(Ordering::Relaxed) {
            return;
        }
        let Ok(n) = file.read(&mut buf) else {
            return;
        };
        if n == 0 {
            break;
        }
        if tls.write_all(&buf[..n]).is_err() {
            return;
        }
        shared.touch_activity();
        sent = sent.saturating_add(n as u64);
        if last_emit.elapsed() >= PROGRESS_INTERVAL {
            (shared.progress)(sent.min(total), total);
            last_emit = Instant::now();
        }
    }
    if tls.flush().is_err() {
        return;
    }
    shared.download_finished.store(true, Ordering::Release);
    shared.touch_activity();
    tls.conn.send_close_notify();
    let _ = tls.flush();
    eprintln!("mtav1: download finished sent={sent}");
    (shared.progress)(total, total);
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IncomingOffer {
    pub task_id: String,
    pub sender_name: String,
    pub file_name: String,
    pub file_count: usize,
    pub total_bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReceiveOutcome {
    Stored(Vec<String>),
    Declined,
}

#[derive(Debug, Default)]
struct PinningCertVerifier {
    pinned_der: Mutex<Option<Vec<u8>>>,
}

impl ServerCertVerifier for PinningCertVerifier {
    fn verify_server_cert(
        &self,
        end_entity: &CertificateDer<'_>,
        _intermediates: &[CertificateDer<'_>],
        _server_name: &ServerName<'_>,
        _ocsp_response: &[u8],
        _now: UnixTime,
    ) -> Result<ServerCertVerified, rustls::Error> {
        let mut guard = self
            .pinned_der
            .lock()
            .map_err(|_| rustls::Error::General("cert pin mutex poisoned".into()))?;
        match guard.as_ref() {
            Some(expected) if expected.as_slice() == end_entity.as_ref() => {
                Ok(ServerCertVerified::assertion())
            }
            Some(_) => Err(rustls::Error::InvalidCertificate(
                rustls::CertificateError::BadEncoding,
            )),
            None => {
                *guard = Some(end_entity.as_ref().to_vec());
                Ok(ServerCertVerified::assertion())
            }
        }
    }

    fn verify_tls12_signature(
        &self,
        _message: &[u8],
        _cert: &CertificateDer<'_>,
        _dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        Ok(HandshakeSignatureValid::assertion())
    }

    fn verify_tls13_signature(
        &self,
        _message: &[u8],
        _cert: &CertificateDer<'_>,
        _dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        Ok(HandshakeSignatureValid::assertion())
    }

    #[allow(deprecated)]
    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        rustls::crypto::ring::default_provider()
            .signature_verification_algorithms
            .supported_schemes()
    }
}

#[allow(deprecated)]
fn build_pinning_client_config() -> Arc<ClientConfig> {
    let _ = rustls::crypto::ring::default_provider().install_default();
    Arc::new(
        ClientConfig::builder()
            .dangerous()
            .with_custom_certificate_verifier(Arc::new(PinningCertVerifier::default()))
            .with_no_client_auth(),
    )
}

const TCP_CONNECT_ATTEMPTS: usize = 15;
const TCP_RETRY_INTERVAL: Duration = Duration::from_millis(800);
const TCP_CONNECT_TIMEOUT: Duration = Duration::from_secs(3);

fn connect_tls_with_retry(
    tls_cfg: &Arc<ClientConfig>,
    host: &str,
    port: u16,
    cancel: &AtomicBool,
) -> Result<StreamOwned<ClientConnection, TcpStream>, String> {
    let server_name = ServerName::try_from(host.to_owned())
        .map_err(|e| format!("invalid server name '{host}': {e}"))?;
    let mut last_err = String::new();
    for attempt in 1..=TCP_CONNECT_ATTEMPTS {
        if cancel.load(Ordering::Relaxed) {
            return Err("cancelled".into());
        }
        let tcp_res = match host.parse::<IpAddr>() {
            Ok(ip) => TcpStream::connect_timeout(&SocketAddr::new(ip, port), TCP_CONNECT_TIMEOUT),
            Err(_) => TcpStream::connect((host, port)),
        };
        match tcp_res {
            Ok(stream) => {
                let _ = stream.set_read_timeout(Some(Duration::from_secs(30)));
                let _ = stream.set_write_timeout(Some(Duration::from_secs(30)));
                match ClientConnection::new(Arc::clone(tls_cfg), server_name.clone()) {
                    Ok(mut conn) => {
                        let mut sock = stream;
                        match conn.complete_io(&mut sock) {
                            Ok(_) => {
                                eprintln!(
                                    "mtav1: rx TLS established host={host} port={port} attempt={attempt}"
                                );
                                return Ok(StreamOwned::new(conn, sock));
                            }
                            Err(e) => {
                                last_err = format!("TLS handshake failed: {e}");
                                eprintln!(
                                    "mtav1: rx TLS handshake retry host={host} port={port} attempt={attempt}: {e}"
                                );
                            }
                        }
                    }
                    Err(e) => {
                        return Err(format!("ClientConnection: {e}"));
                    }
                }
            }
            Err(e) => {
                last_err = format!("TCP connect failed: {e}");
                eprintln!(
                    "mtav1: rx TCP connect retry host={host} port={port} attempt={attempt}: {e}"
                );
            }
        }
        if attempt < TCP_CONNECT_ATTEMPTS {
            let deadline = Instant::now() + TCP_RETRY_INTERVAL;
            while Instant::now() < deadline {
                if cancel.load(Ordering::Relaxed) {
                    return Err("cancelled".into());
                }
                thread::sleep(Duration::from_millis(80));
            }
        }
    }
    Err(format!("connect {host}:{port} failed: {last_err}"))
}

fn compact_status_frame(msg_id: u32, task_id: &str, status_type: i32) -> String {
    format!(
        "action:{msg_id}:status?{}",
        serde_json::json!({
            "taskId": task_id,
            "type": status_type,
        })
    )
}

pub fn receive_from_peer<F, P>(
    host: &str,
    port: u16,
    save_folder: &Path,
    cancel: &AtomicBool,
    on_offer: F,
    mut on_progress: P,
) -> Result<ReceiveOutcome, String>
where
    F: FnOnce(&IncomingOffer) -> bool,
    P: FnMut(u64, u64),
{
    let tls_cfg = build_pinning_client_config();
    let tls_ws = connect_tls_with_retry(&tls_cfg, host, port, cancel)?;
    let ws_url = format!("wss://{host}:{port}/websocket");
    let (mut ws, _) =
        tungstenite::client(&ws_url, tls_ws).map_err(|e| format!("WSS connect {ws_url}: {e}"))?;
    eprintln!("mtav1: rx WS connected {ws_url}");

    let offer = loop {
        if cancel.load(Ordering::Relaxed) {
            return Err("cancelled".into());
        }
        let msg = ws.read().map_err(|e| format!("WS read failed: {e}"))?;
        let Ok(text) = msg.into_text() else {
            continue;
        };
        let Some(parsed) = WsMessage::parse(text.as_str()) else {
            continue;
        };
        let lower = parsed.name.to_ascii_lowercase();
        if parsed.msg_type == "action" && lower == "versionnegotiation" {
            let ack = parsed.make_ack(Some(serde_json::json!({
                "version": PROTOCOL_VERSION,
                "threadLimit": 5,
            })));
            ws.send(Message::Text(ack.serialize().into()))
                .map_err(|e| format!("send versionNegotiation ack: {e}"))?;
        } else if parsed.msg_type == "action" && lower == "wlanbandwidth" {
            let ack = parsed.make_ack(Some(serde_json::json!({"speed": "10.00"})));
            ws.send(Message::Text(ack.serialize().into()))
                .map_err(|e| format!("send wlanBandwidth ack: {e}"))?;
        } else if parsed.msg_type == "action" && lower == "sendrequest" {
            let payload = parsed
                .payload
                .as_ref()
                .ok_or_else(|| "sendRequest missing payload".to_owned())?;
            let req: SendRequest = serde_json::from_value(payload.clone())
                .map_err(|e| format!("invalid sendRequest: {e}"))?;
            // Ack sendRequest immediately before prompting the user so Android senders
            // do not time out waiting for the ack while the popup is shown.
            ws.send(Message::Text(parsed.make_ack(None).serialize().into()))
                .map_err(|e| format!("send sendRequest ack: {e}"))?;
            let offer = IncomingOffer {
                task_id: req.task_id,
                sender_name: req.sender_name,
                file_name: req.file_name,
                file_count: req.file_count.max(1),
                total_bytes: req.total_size,
            };
            break offer;
        } else if parsed.msg_type == "action" && lower == "status" {
            let _ = ws.send(Message::Text(parsed.make_ack(None).serialize().into()));
            return Err("sender cancelled".into());
        } else if parsed.msg_type == "action" {
            let _ = ws.send(Message::Text(parsed.make_ack(None).serialize().into()));
        }
    };

    eprintln!(
        "mtav1: rx offer sender={} file={} count={} bytes={} task_id={}",
        offer.sender_name, offer.file_name, offer.file_count, offer.total_bytes, offer.task_id
    );

    if !on_offer(&offer) {
        let reject_msg = make_status(
            99,
            &TransferStatus {
                task_id: offer.task_id.clone(),
                id: offer.task_id.clone(),
                status_type: STATUS_USER_REFUSE,
                reason: "user refuse".to_owned(),
            },
        );
        let _ = ws.send(Message::Text(reject_msg.serialize().into()));
        let _ = ws
            .get_mut()
            .get_mut()
            .set_read_timeout(Some(Duration::from_millis(300)));
        let _ = ws.read();
        let _ = ws.close(None);
        return Ok(ReceiveOutcome::Declined);
    }

    // Download ZIP over a certificate-pinned TLS HTTP/1.1 keep-alive connection and
    // keep the socket open until after the WS status exchange finishes (MIUI 127 fix).
    let mut tls_dl = connect_tls_with_retry(&tls_cfg, host, port, cancel)?;
    let http_req = format!(
        "GET /download?taskId={} HTTP/1.1\r\nHost: {host}:{port}\r\n\r\n",
        offer.task_id
    );
    tls_dl
        .write_all(http_req.as_bytes())
        .and_then(|()| tls_dl.flush())
        .map_err(|e| format!("write GET /download: {e}"))?;

    let mut tmp_zip = tempfile::tempfile().map_err(|e| format!("create temp zip: {e}"))?;
    let downloaded_bytes = download_http_body_to_file(
        &mut tls_dl,
        &mut tmp_zip,
        offer.total_bytes,
        cancel,
        &mut on_progress,
    )?;
    eprintln!("mtav1: rx downloaded zip bytes={downloaded_bytes}");

    // Send completion status BEFORE unpacking: MIUI cancels with error 127 if `status`
    // does not arrive within ~100ms of its own `onFinish`, and ZIP extraction can exceed that.
    let status_wire = compact_status_frame(0, &offer.task_id, STATUS_OK);
    ws.send(Message::Text(status_wire.into()))
        .map_err(|e| format!("send completion status: {e}"))?;

    let names = extract_zip_to_folder(&mut tmp_zip, save_folder, cancel)?;
    let final_total = offer.total_bytes.max(downloaded_bytes).max(1);
    on_progress(final_total, final_total);

    // Briefly drain trailing frames from MIUI senders and ack any post-transfer action.
    let _ = ws
        .get_mut()
        .get_mut()
        .set_read_timeout(Some(Duration::from_millis(250)));
    let drain_deadline = Instant::now() + Duration::from_secs(3);
    let mut peer_closed = false;
    while Instant::now() < drain_deadline {
        match ws.read() {
            Ok(Message::Text(t)) => {
                if let Some(m) = WsMessage::parse(t.as_str()) {
                    if m.msg_type == "action" {
                        let _ = ws.send(Message::Text(m.make_ack(None).serialize().into()));
                    } else if m.msg_type == "ack" && m.name.eq_ignore_ascii_case("status") {
                        break;
                    }
                }
            }
            Ok(Message::Close(_)) | Err(_) => {
                peer_closed = true;
                break;
            }
            Ok(_) => {}
        }
    }
    if !peer_closed {
        let _ = ws.close(Some(CloseFrame {
            code: CloseCode::Normal,
            reason: "ok".into(),
        }));
        let _ = ws.read();
    }
    drop(tls_dl);
    Ok(ReceiveOutcome::Stored(names))
}

fn read_crlf_line<S: Read>(stream: &mut S, max_len: usize) -> Result<String, String> {
    let mut buf = Vec::with_capacity(64);
    let mut byte = [0u8; 1];
    loop {
        let n = stream
            .read(&mut byte)
            .map_err(|e| format!("read HTTP chunk line: {e}"))?;
        if n == 0 {
            return Err("unexpected EOF while reading chunked header".into());
        }
        buf.push(byte[0]);
        if buf.len() > max_len {
            return Err("HTTP chunk header line too large".into());
        }
        if buf.ends_with(b"\r\n") {
            buf.truncate(buf.len() - 2);
            return String::from_utf8(buf)
                .map_err(|_| "non-UTF-8 HTTP chunk header line".to_owned());
        }
    }
}

fn download_http_body_to_file<S: Read>(
    stream: &mut S,
    dest: &mut File,
    expected_total: u64,
    cancel: &AtomicBool,
    on_progress: &mut impl FnMut(u64, u64),
) -> Result<u64, String> {
    let mut header_buf = Vec::with_capacity(1024);
    let mut byte = [0u8; 1];
    while !header_buf.ends_with(b"\r\n\r\n") {
        if cancel.load(Ordering::Relaxed) {
            return Err("cancelled".into());
        }
        let n = stream
            .read(&mut byte)
            .map_err(|e| format!("read HTTP status/headers: {e}"))?;
        if n == 0 {
            return Err("unexpected EOF while reading /download headers".into());
        }
        header_buf.push(byte[0]);
        if header_buf.len() > MAX_HTTP_HEADER_BYTES {
            return Err("HTTP response headers too large".into());
        }
    }
    let header_str = String::from_utf8_lossy(&header_buf);
    let status_line = header_str.lines().next().unwrap_or_default();
    if !status_line.contains(" 200 ") {
        return Err(format!("sender HTTP /download failed: {status_line}"));
    }
    let mut content_length = None;
    let mut is_chunked = false;
    for line in header_str.lines() {
        if let Some((k, v)) = line.split_once(':') {
            if k.trim().eq_ignore_ascii_case("content-length") {
                content_length = v.trim().parse::<u64>().ok();
            } else if k.trim().eq_ignore_ascii_case("transfer-encoding")
                && v.to_ascii_lowercase().contains("chunked")
            {
                is_chunked = true;
            }
        }
    }

    let total = content_length.unwrap_or(expected_total).max(1);
    let mut buf = vec![0u8; CHUNK_SIZE];
    let mut received = 0u64;
    let mut last_emit = Instant::now() - Duration::from_secs(1);

    if is_chunked {
        loop {
            if cancel.load(Ordering::Relaxed) {
                return Err("cancelled".into());
            }
            let size_line = read_crlf_line(stream, 256)?;
            let hex_part = size_line.split(';').next().unwrap_or("").trim();
            let mut chunk_rem = usize::from_str_radix(hex_part, 16)
                .map_err(|_| format!("invalid HTTP chunk size: {size_line}"))?;
            if chunk_rem == 0 {
                // Consume optional trailer lines until the terminating blank line.
                loop {
                    let trailer = read_crlf_line(stream, MAX_HTTP_HEADER_BYTES)?;
                    if trailer.is_empty() {
                        break;
                    }
                }
                break;
            }
            while chunk_rem > 0 {
                if cancel.load(Ordering::Relaxed) {
                    return Err("cancelled".into());
                }
                let to_read = chunk_rem.min(buf.len());
                let n = stream
                    .read(&mut buf[..to_read])
                    .map_err(|e| format!("read chunked ZIP body: {e}"))?;
                if n == 0 {
                    return Err("unexpected EOF inside HTTP chunk".into());
                }
                dest.write_all(&buf[..n])
                    .map_err(|e| format!("write temp ZIP: {e}"))?;
                chunk_rem -= n;
                received = received.saturating_add(n as u64);
                if last_emit.elapsed() >= PROGRESS_INTERVAL {
                    on_progress(received.min(total), total);
                    last_emit = Instant::now();
                }
            }
            let sep = read_crlf_line(stream, 16)?;
            if !sep.is_empty() {
                return Err("missing CRLF after HTTP chunk".into());
            }
        }
    } else {
        loop {
            if cancel.load(Ordering::Relaxed) {
                return Err("cancelled".into());
            }
            let remaining = content_length.map_or(buf.len(), |cl| {
                usize::try_from(cl.saturating_sub(received))
                    .unwrap_or(buf.len())
                    .min(buf.len())
            });
            if remaining == 0 {
                break;
            }
            let n = match stream.read(&mut buf[..remaining]) {
                Ok(0) => break,
                Ok(n) => n,
                Err(e) => return Err(format!("read ZIP body: {e}")),
            };
            dest.write_all(&buf[..n])
                .map_err(|e| format!("write temp ZIP: {e}"))?;
            received = received.saturating_add(n as u64);
            if last_emit.elapsed() >= PROGRESS_INTERVAL {
                on_progress(received.min(total), total);
                last_emit = Instant::now();
            }
        }
    }

    dest.flush().map_err(|e| format!("flush temp ZIP: {e}"))?;
    dest.seek(SeekFrom::Start(0))
        .map_err(|e| format!("rewind temp ZIP: {e}"))?;
    on_progress(received, total.max(received));
    Ok(received)
}

fn strip_mtav1_index_prefix(raw_name: &str) -> Result<String, String> {
    let normalized = raw_name.replace('\\', "/");
    let trimmed = normalized.trim_start_matches('/');
    let mut parts = trimmed.splitn(2, '/');
    let leaf = match (parts.next(), parts.next()) {
        (Some(prefix), Some(rest))
            if !prefix.is_empty() && prefix.bytes().all(|b| b.is_ascii_digit()) =>
        {
            rest
        }
        _ => trimmed,
    };
    let leaf_path = Path::new(leaf);
    if leaf_path.components().any(|c| {
        matches!(
            c,
            Component::ParentDir | Component::RootDir | Component::Prefix(_)
        )
    }) {
        return Err(format!("unsafe archive entry path: {raw_name}"));
    }
    let clean = leaf_path
        .file_name()
        .and_then(|s| s.to_str())
        .map(sanitize_incoming_name)
        .unwrap_or_else(|| sanitize_incoming_name(leaf));
    Ok(clean)
}

fn extract_zip_to_folder(
    tmp_zip: &mut File,
    save_folder: &Path,
    cancel: &AtomicBool,
) -> Result<Vec<String>, String> {
    std::fs::create_dir_all(save_folder)
        .map_err(|e| format!("create save folder {}: {e}", save_folder.display()))?;
    let mut archive =
        ZipArchive::new(tmp_zip).map_err(|e| format!("open downloaded ZIP: {e}"))?;
    let mut saved_names = Vec::new();
    let mut buf = vec![0u8; CHUNK_SIZE];

    for idx in 0..archive.len() {
        if cancel.load(Ordering::Relaxed) {
            return Err("cancelled".into());
        }
        let mut entry = archive
            .by_index(idx)
            .map_err(|e| format!("read ZIP entry {idx}: {e}"))?;
        if entry.is_dir() {
            continue;
        }
        let clean_name = strip_mtav1_index_prefix(entry.name())?;
        let mut atomic = AtomicTempFile::new(save_folder, entry.size(), false)
            .map_err(|e| format!("stage {}: {e}", clean_name))?;
        loop {
            if cancel.load(Ordering::Relaxed) {
                return Err("cancelled".into());
            }
            let n = entry
                .read(&mut buf)
                .map_err(|e| format!("decompress {}: {e}", clean_name))?;
            if n == 0 {
                break;
            }
            atomic
                .write_all(&buf[..n])
                .map_err(|e| format!("write {}: {e}", clean_name))?;
        }
        let final_path = atomic
            .commit(&clean_name)
            .map_err(|e| format!("commit {}: {e}", clean_name))?;
        if let Some(file_name) = final_path.file_name().and_then(|s| s.to_str()) {
            saved_names.push(file_name.to_owned());
        }
    }
    Ok(saved_names)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};

    #[test]
    fn download_requires_the_active_control_peer() {
        let peer = ControlPeer::default();
        let phone = "192.168.49.2".parse().unwrap();
        let other = "192.168.49.3".parse().unwrap();
        assert!(!peer.allows(phone));
        assert!(peer.claim(phone));
        assert!(!peer.claim(other));
        assert!(!peer.claim(phone));
        assert!(peer.allows(phone));
        assert!(!peer.allows(other));
        peer.close();
        assert!(!peer.allows(phone));
    }

    #[test]
    fn service_radio_gate_waits_for_release_and_blocks_concurrent() {
        let gate = Arc::new(ServiceRadioGate::new());
        let cancel = AtomicBool::new(false);
        assert!(!gate
            .wait_until_windows_owns_wifi(&cancel, Duration::from_secs(1))
            .unwrap());

        assert!(gate.update(&serde_json::json!({
            "effectiveMode": "concurrent",
            "radio": "on"
        })));
        assert_eq!(
            gate.wait_until_windows_owns_wifi(&cancel, Duration::from_secs(1))
                .unwrap_err(),
            "mtav1_concurrent"
        );

        assert!(gate.update(&serde_json::json!({
            "effectiveMode": "ondemand",
            "radio": "on",
            "modeChanging": true
        })));
        let gate_bg = Arc::clone(&gate);
        thread::spawn(move || {
            thread::sleep(Duration::from_millis(80));
            gate_bg.update(&serde_json::json!({
                "effectiveMode": "ondemand",
                "radio": "off",
                "modeChanging": false
            }));
        });
        assert!(gate
            .wait_until_windows_owns_wifi(&cancel, Duration::from_secs(2))
            .unwrap());

        // Cancel interrupts a pending wait immediately.
        gate.update(&serde_json::json!({
            "effectiveMode": "ondemand",
            "radio": "on"
        }));
        cancel.store(true, Ordering::Relaxed);
        assert_eq!(
            gate.wait_until_windows_owns_wifi(&cancel, Duration::from_secs(2))
                .unwrap_err(),
            "cancelled"
        );
    }
    use rustls::pki_types::{CertificateDer, ServerName, UnixTime};
    use rustls::{ClientConfig, ClientConnection, DigitallySignedStruct, SignatureScheme};

    #[derive(Debug)]
    struct AcceptAnyCert;
    impl ServerCertVerifier for AcceptAnyCert {
        fn verify_server_cert(
            &self,
            _end_entity: &CertificateDer<'_>,
            _intermediates: &[CertificateDer<'_>],
            _server_name: &ServerName<'_>,
            _ocsp_response: &[u8],
            _now: UnixTime,
        ) -> Result<ServerCertVerified, rustls::Error> {
            Ok(ServerCertVerified::assertion())
        }
        fn verify_tls12_signature(
            &self,
            _message: &[u8],
            _cert: &CertificateDer<'_>,
            _dss: &DigitallySignedStruct,
        ) -> Result<HandshakeSignatureValid, rustls::Error> {
            Ok(HandshakeSignatureValid::assertion())
        }
        fn verify_tls13_signature(
            &self,
            _message: &[u8],
            _cert: &CertificateDer<'_>,
            _dss: &DigitallySignedStruct,
        ) -> Result<HandshakeSignatureValid, rustls::Error> {
            Ok(HandshakeSignatureValid::assertion())
        }
        #[allow(deprecated)]
        fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
            rustls::crypto::ring::default_provider()
                .signature_verification_algorithms
                .supported_schemes()
        }
    }

    #[test]
    fn prepared_zip_uses_indexed_stored_entries_without_data_descriptor() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("hello.txt");
        std::fs::write(&file, b"hello mta v1").unwrap();

        let cancel = AtomicBool::new(false);
        let mut prep = prepare_zip(&[file], &cancel).unwrap();
        assert_eq!(prep.specs.len(), 1);
        assert_eq!(prep.total_size, 12);

        let mut hdr = [0u8; 30];
        prep.file.read_exact(&mut hdr).unwrap();
        assert_eq!(&hdr[0..4], b"PK\x03\x04");
        let flags = u16::from_le_bytes([hdr[6], hdr[7]]);
        assert_eq!(flags & 0x0008, 0, "Stored entry must not set bit 3");
        let method = u16::from_le_bytes([hdr[8], hdr[9]]);
        assert_eq!(method, 0);

        prep.file.seek(SeekFrom::Start(0)).unwrap();
        let mut archive = zip::ZipArchive::new(prep.file).unwrap();
        assert_eq!(archive.by_index(0).unwrap().name(), "0/hello.txt");
    }

    #[test]
    #[allow(deprecated)]
    fn localhost_sender_server_completes_ws_and_download() {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("sample.bin");
        let payload = vec![0x5Au8; 64 * 1024];
        std::fs::write(&src, &payload).unwrap();

        let cancel = Arc::new(AtomicBool::new(false));
        let prep = prepare_zip(&[src], &cancel).unwrap();
        let seen_progress = Arc::new(Mutex::new(Vec::<(u64, u64)>::new()));
        let seen_clone = Arc::clone(&seen_progress);
        let server = SenderServer::start(
            "TestPC".into(),
            "80f1".into(),
            prep,
            &[],
            Arc::new(|ip| ip.is_loopback()),
            Arc::clone(&cancel),
            Arc::new(move |done, total| {
                seen_clone.lock().unwrap().push((done, total));
            }),
        )
        .unwrap();

        let _ = rustls::crypto::ring::default_provider().install_default();
        let client_cfg = Arc::new(
            ClientConfig::builder()
                .dangerous()
                .with_custom_certificate_verifier(Arc::new(AcceptAnyCert))
                .with_no_client_auth(),
        );
        let port = server.port;
        let task_id = server.task_id.clone();

        let client_handle = thread::spawn(move || {
            let tcp = TcpStream::connect(("127.0.0.1", port)).unwrap();
            let sname = ServerName::try_from("localhost").unwrap();
            let tls = StreamOwned::new(
                ClientConnection::new(Arc::clone(&client_cfg), sname.clone()).unwrap(),
                tcp,
            );
            let url = format!("wss://127.0.0.1:{port}/websocket");
            let (mut ws, _) = tungstenite::client(url, tls).unwrap();

            let ver = WsMessage::parse(ws.read().unwrap().to_text().unwrap()).unwrap();
            assert_eq!(ver.name, "versionNegotiation");
            ws.send(Message::Text(
                ver.make_ack(Some(serde_json::json!({"version": 1})))
                    .serialize()
                    .into(),
            ))
            .unwrap();

            let req = WsMessage::parse(ws.read().unwrap().to_text().unwrap()).unwrap();
            assert_eq!(req.name, "sendRequest");
            assert_eq!(req.payload.as_ref().unwrap()["taskId"], task_id);
            ws.send(Message::Text(req.make_ack(None).serialize().into()))
                .unwrap();

            // Fetch ZIP payload
            let tcp_dl = TcpStream::connect(("127.0.0.1", port)).unwrap();
            let mut tls_dl = StreamOwned::new(
                ClientConnection::new(client_cfg, sname).unwrap(),
                tcp_dl,
            );
            write!(
                tls_dl,
                "GET /download?taskId={task_id} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n"
            )
            .unwrap();
            tls_dl.flush().unwrap();
            let mut resp = Vec::new();
            tls_dl.read_to_end(&mut resp).unwrap();
            let split = resp.windows(4).position(|w| w == b"\r\n\r\n").unwrap();
            let body = &resp[split + 4..];
            let mut archive = zip::ZipArchive::new(std::io::Cursor::new(body)).unwrap();
            let mut unzipped = Vec::new();
            archive.by_index(0).unwrap().read_to_end(&mut unzipped).unwrap();
            assert_eq!(unzipped.len(), 64 * 1024);

            let status = make_status(
                0,
                &TransferStatus {
                    task_id,
                    id: String::new(),
                    status_type: STATUS_OK,
                    reason: String::new(),
                },
            );
            ws.send(Message::Text(status.serialize().into())).unwrap();
            let ack = WsMessage::parse(ws.read().unwrap().to_text().unwrap()).unwrap();
            assert_eq!(ack.msg_type, "ack");
            assert_eq!(ack.name, "status");
        });

        let out = server.wait_outcome(&cancel, Duration::from_secs(10));
        client_handle.join().unwrap();
        assert_eq!(out, SendOutcome::Done);
        assert!(!seen_progress.lock().unwrap().is_empty());
    }

    #[test]
    fn read_http_head_preserves_trailing_bytes() {
        let mut cursor =
            std::io::Cursor::new(b"GET /websocket HTTP/1.1\r\nHost: localhost\r\n\r\nTRAILING");
        let head = read_http_head(&mut cursor).unwrap();
        assert_eq!(head.method, "GET");
        assert_eq!(head.target, "/websocket");
        assert_eq!(head.headers, vec![("Host".to_owned(), "localhost".to_owned())]);
        let mut rest = Vec::new();
        cursor.read_to_end(&mut rest).unwrap();
        assert_eq!(rest, b"TRAILING");
    }

    #[test]
    #[allow(deprecated)]
    fn sender_server_completes_when_ws_closes_after_download_finishes() {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("close_after_dl.bin");
        std::fs::write(&src, vec![0xA5u8; 4096]).unwrap();

        let cancel = Arc::new(AtomicBool::new(false));
        let prep = prepare_zip(&[src], &cancel).unwrap();
        let server = SenderServer::start(
            "TestPC".into(),
            "12ab".into(),
            prep,
            &[],
            Arc::new(|ip| ip.is_loopback()),
            Arc::clone(&cancel),
            Arc::new(|_, _| {}),
        )
        .unwrap();

        let _ = rustls::crypto::ring::default_provider().install_default();
        let client_cfg = Arc::new(
            ClientConfig::builder()
                .dangerous()
                .with_custom_certificate_verifier(Arc::new(AcceptAnyCert))
                .with_no_client_auth(),
        );
        let port = server.port;
        let task_id = server.task_id.clone();

        let client_handle = thread::spawn(move || {
            let tcp = TcpStream::connect(("127.0.0.1", port)).unwrap();
            let sname = ServerName::try_from("localhost").unwrap();
            let tls = StreamOwned::new(
                ClientConnection::new(Arc::clone(&client_cfg), sname.clone()).unwrap(),
                tcp,
            );
            let url = format!("wss://127.0.0.1:{port}/websocket");
            let (mut ws, _) = tungstenite::client(url, tls).unwrap();

            let ver = WsMessage::parse(ws.read().unwrap().to_text().unwrap()).unwrap();
            ws.send(Message::Text(
                ver.make_ack(Some(serde_json::json!({"version": 1})))
                    .serialize()
                    .into(),
            ))
            .unwrap();
            let req = WsMessage::parse(ws.read().unwrap().to_text().unwrap()).unwrap();
            ws.send(Message::Text(req.make_ack(None).serialize().into()))
                .unwrap();

            let tcp_dl = TcpStream::connect(("127.0.0.1", port)).unwrap();
            let mut tls_dl = StreamOwned::new(
                ClientConnection::new(client_cfg, sname).unwrap(),
                tcp_dl,
            );
            write!(
                tls_dl,
                "GET /download?taskId={task_id} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n"
            )
            .unwrap();
            tls_dl.flush().unwrap();
            let mut resp = Vec::new();
            tls_dl.read_to_end(&mut resp).unwrap();
            assert!(resp.starts_with(b"HTTP/1.1 200 OK"));

            let _ = ws.close(None);
        });

        let out = server.wait_outcome(&cancel, Duration::from_secs(10));
        client_handle.join().unwrap();
        assert_eq!(out, SendOutcome::Done);
    }

    #[test]
    fn receive_from_peer_accept_and_decline_roundtrip_via_sender_server() {
        // Accept path
        let src_dir = tempfile::tempdir().unwrap();
        let save_dir = tempfile::tempdir().unwrap();
        let src_file = src_dir.path().join("photo.jpg");
        let payload = vec![0xABu8; 48 * 1024];
        std::fs::write(&src_file, &payload).unwrap();

        let cancel = Arc::new(AtomicBool::new(false));
        let prep = prepare_zip(&[src_file], &cancel).unwrap();
        let server = SenderServer::start(
            "Phone".into(),
            "80f1".into(),
            prep,
            &[],
            Arc::new(|ip| ip.is_loopback()),
            Arc::clone(&cancel),
            Arc::new(|_, _| {}),
        )
        .unwrap();
        let port = server.port;
        let save_path = save_dir.path().to_path_buf();
        let cancel_rx = Arc::clone(&cancel);

        let rx_thread = thread::spawn(move || {
            let mut progress = Vec::new();
            let outcome = receive_from_peer(
                "127.0.0.1",
                port,
                &save_path,
                &cancel_rx,
                |offer| offer.file_name == "photo.jpg" && offer.file_count == 1,
                |done, total| progress.push((done, total)),
            )
            .unwrap();
            (outcome, progress)
        });

        assert_eq!(
            server.wait_outcome(&cancel, Duration::from_secs(10)),
            SendOutcome::Done
        );
        let (rx_outcome, progress) = rx_thread.join().unwrap();
        assert_eq!(rx_outcome, ReceiveOutcome::Stored(vec!["photo.jpg".into()]));
        assert!(!progress.is_empty());
        assert_eq!(
            std::fs::read(save_dir.path().join("photo.jpg")).unwrap(),
            payload
        );

        // Decline path
        let src2 = src_dir.path().join("note.txt");
        std::fs::write(&src2, b"decline me").unwrap();
        let prep2 = prepare_zip(&[src2], &cancel).unwrap();
        let server2 = SenderServer::start(
            "Phone".into(),
            "80f2".into(),
            prep2,
            &[],
            Arc::new(|ip| ip.is_loopback()),
            Arc::clone(&cancel),
            Arc::new(|_, _| {}),
        )
        .unwrap();
        let port2 = server2.port;
        let save_path2 = save_dir.path().to_path_buf();
        let cancel_rx2 = Arc::clone(&cancel);
        let rx_decline = thread::spawn(move || {
            receive_from_peer(
                "127.0.0.1",
                port2,
                &save_path2,
                &cancel_rx2,
                |_| false,
                |_, _| {},
            )
            .unwrap()
        });
        assert_eq!(
            server2.wait_outcome(&cancel, Duration::from_secs(10)),
            SendOutcome::Declined
        );
        assert_eq!(rx_decline.join().unwrap(), ReceiveOutcome::Declined);
        assert!(!save_dir.path().join("note.txt").exists());
    }

    #[test]
    fn download_http_body_decodes_chunked_encoding_without_eof() {
        let raw = b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n5\r\nhello\r\n6;ext=1\r\n world\r\n0\r\n\r\nKEEPALIVE";
        let mut cursor = std::io::Cursor::new(&raw[..]);
        let mut dest = tempfile::tempfile().unwrap();
        let cancel = AtomicBool::new(false);
        let got = download_http_body_to_file(&mut cursor, &mut dest, 11, &cancel, &mut |_, _| {})
            .unwrap();
        assert_eq!(got, 11);
        let mut body = Vec::new();
        dest.read_to_end(&mut body).unwrap();
        assert_eq!(body, b"hello world");
        let mut rest = Vec::new();
        cursor.read_to_end(&mut rest).unwrap();
        assert_eq!(rest, b"KEEPALIVE");
    }
}
