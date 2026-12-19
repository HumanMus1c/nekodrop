// SPDX-License-Identifier: GPL-2.0-only
//! AirDrop HTTPS sender: probes receivers on `/Discover`, sends `/Ask` for
//! files or native web URLs, and streams `cpio` -> `DVZip` -> chunked HTTP
//! over TLS on `/Upload`. Like Apple's sender it streams a ZIP instead when a
//! file is 8 GiB or larger (#476).

use crate::cpio::{self, DIRECTORY_MODE, FILE_MODE};
use crate::dvzip::Encoder;
use crate::engine::{Events, PROGRESS_GAP};
use crate::http::{self, Conn, Framing};
use crate::identity;
use crate::receiver::{is_web_link, tune_socket, DEFAULT_MODEL};
use crate::zip;
use crate::common::names::casefold;
use crate::common::time::now_secs;
use plist::Value as PlistValue;
use std::collections::HashSet;
use std::io;
use std::net::{Ipv6Addr, SocketAddr, SocketAddrV6};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, UNIX_EPOCH};
use tokio::io::AsyncReadExt;
use tokio::net::TcpStream;
use tokio::sync::Notify;
use tokio_rustls::client::TlsStream;
use tokio_rustls::rustls::pki_types::{CertificateDer, ServerName};
use tokio_rustls::rustls::{AlertDescription, ClientConfig};
use tokio_rustls::TlsConnector;

pub const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
pub const ASK_TIMEOUT: Duration = Duration::from_secs(90);
pub const UPLOAD_IDLE_TIMEOUT: Duration = Duration::from_secs(30);
/// How long the receiver may take to put a file of 8 GiB or more in its place before it answers.
const LARGE_ANSWER_TIMEOUT: Duration = Duration::from_secs(120);

const MAX_RESPONSE_BYTES: u64 = 1024 * 1024;

#[derive(Clone, Debug)]
pub struct OutgoingFile {
    pub path: PathBuf,
    pub name: String,
    pub size: u64,
    pub mtime: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Sent,
    Declined,
    Refused,
}

impl Outcome {
    pub fn as_str(self) -> &'static str {
        match self {
            Outcome::Sent => "sent",
            Outcome::Declined => "declined",
            Outcome::Refused => "refused",
        }
    }
}

#[derive(Debug)]
pub enum ProbeError {
    Unwilling(String),
    Unreachable { phase: &'static str, port: u16, detail: String },
}

impl std::fmt::Display for ProbeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ProbeError::Unwilling(s) => f.write_str(s),
            ProbeError::Unreachable { phase, port, detail } => write!(f, "{phase}:{port} {detail}"),
        }
    }
}

#[derive(Debug)]
pub enum DeliverError {
    ReceiverChanged,
    Cancelled,
    Timeout { was_accepted: bool },
    Retryable { ask_drop: bool, refused: bool, reached: bool, detail: String },
    Failed { reached: bool, detail: String },
}

pub fn outgoing(paths: &[String]) -> Result<Vec<OutgoingFile>, (&'static str, String)> {
    let mut files = Vec::with_capacity(paths.len());
    let mut seen = HashSet::new();
    for raw in paths {
        let p = PathBuf::from(raw);
        let meta = match std::fs::metadata(&p) {
            Ok(m) => m,
            Err(e) if e.kind() == io::ErrorKind::PermissionDenied => {
                return Err(("unreadable", format!("{raw}: {e}")));
            }
            Err(_) => return Err(("not_a_file", format!("{raw} is not a file"))),
        };
        if !meta.is_file() {
            return Err(("not_a_file", format!("{raw} is not a file")));
        }
        let name = p
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .filter(|n| !n.is_empty())
            .ok_or_else(|| ("not_a_file", format!("{raw} is not a file")))?;
        if !seen.insert(casefold(&name)) {
            return Err(("same_name", "two of the files have the same name".into()));
        }
        let mtime = meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map(|d| d.as_secs())
            .unwrap_or(0);
        files.push(OutgoingFile {
            path: p,
            name,
            size: meta.len(),
            mtime,
        });
    }
    Ok(files)
}

pub fn outgoing_urls(urls: &[String]) -> Result<Vec<String>, (&'static str, String)> {
    let cleaned: Vec<String> = urls.iter().map(|u| u.trim().to_string()).filter(|u| !u.is_empty()).collect();
    if cleaned.is_empty() {
        return Err(("not_a_link", "no URL to send".into()));
    }
    for u in &cleaned {
        if !is_web_link(u) {
            return Err(("not_a_link", format!("{u} is not a web URL")));
        }
    }
    Ok(cleaned)
}

/// A file that a cpio archive cannot hold, so the transfer goes as a ZIP.
fn needs_zip(files: &[OutgoingFile]) -> bool {
    files.iter().any(|f| f.size > cpio::MAX_PORTABLE_BYTES)
}

/// The archive as it is written: plain bytes in, what goes on the wire out.
enum Packer {
    Cpio(cpio::Writer, Encoder, Vec<u8>),
    Zip(zip::Writer),
}

impl Packer {
    fn new(files: &[OutgoingFile]) -> Self {
        if needs_zip(files) {
            Packer::Zip(zip::Writer::new())
        } else {
            Packer::Cpio(cpio::Writer::new(), Encoder::new(), Vec::with_capacity(256))
        }
    }

    fn content_type(&self) -> &'static str {
        match self {
            Packer::Cpio(..) => "application/x-dvzip",
            Packer::Zip(_) => zip::CONTENT_TYPE,
        }
    }

    /// Run one step of the cpio writer and compress what it wrote.
    fn cpio(
        step: impl FnOnce(&mut Vec<u8>) -> Result<(), cpio::CpioError>,
        enc: &mut Encoder,
        buf: &mut Vec<u8>,
        wire: &mut Vec<u8>,
    ) -> Result<u64, cpio::CpioError> {
        buf.clear();
        step(buf)?;
        enc.push(buf, wire);
        Ok(buf.len() as u64)
    }

    // Each step returns how many bytes of the archive it made, for progress.

    fn start(&mut self, wire: &mut Vec<u8>) -> Result<u64, cpio::CpioError> {
        match self {
            Packer::Cpio(w, enc, buf) => Self::cpio(|b| w.member(b, ".", DIRECTORY_MODE, 0, now_secs() as u64), enc, buf, wire),
            Packer::Zip(_) => Ok(0),
        }
    }

    fn file(&mut self, file: &OutgoingFile, wire: &mut Vec<u8>) -> Result<u64, cpio::CpioError> {
        match self {
            Packer::Cpio(w, enc, buf) => {
                let name = format!("./{}", file.name);
                Self::cpio(|b| w.member(b, &name, FILE_MODE, file.size, file.mtime), enc, buf, wire)
            }
            Packer::Zip(w) => {
                let before = wire.len();
                w.member(wire, &file.name, file.size, file.mtime)?;
                Ok((wire.len() - before) as u64)
            }
        }
    }

    fn data(&mut self, bytes: &[u8], wire: &mut Vec<u8>) -> u64 {
        match self {
            Packer::Cpio(_, enc, _) => {
                enc.push(bytes, wire);
                bytes.len() as u64
            }
            Packer::Zip(w) => {
                let before = wire.len();
                w.data(bytes, wire);
                (wire.len() - before) as u64
            }
        }
    }

    fn finish(&mut self, wire: &mut Vec<u8>) -> Result<u64, cpio::CpioError> {
        match self {
            Packer::Cpio(w, enc, buf) => {
                let made = Self::cpio(|b| w.finish(b), enc, buf, wire)?;
                enc.finish(wire);
                Ok(made)
            }
            Packer::Zip(w) => {
                let before = wire.len();
                w.finish(wire);
                Ok((wire.len() - before) as u64)
            }
        }
    }
}

/// Progress and TotalBytes describe file data, not CPIO/ZIP framing.
pub fn payload_bytes(files: &[OutgoingFile]) -> u64 {
    files.iter().map(|f| f.size).sum()
}

pub fn archive_bytes(files: &[OutgoingFile]) -> u64 {
    if needs_zip(files) {
        return zip::archive_length(files.iter().map(|f| (f.name.as_str(), f.size)));
    }
    let names: Vec<String> = files.iter().map(|f| format!("./{}", f.name)).collect();
    let iter = std::iter::once((".", 0u64)).chain(names.iter().zip(files.iter()).map(|(n, f)| (n.as_str(), f.size)));
    cpio::archive_length(iter)
}

pub fn uniform_type(name: &str) -> &'static str {
    let ext = PathBuf::from(name)
        .extension()
        .map(|e| format!(".{}", e.to_string_lossy().to_ascii_lowercase()))
        .unwrap_or_default();
    match ext.as_str() {
        ".jpg" | ".jpeg" => "public.jpeg",
        ".png" => "public.png",
        ".heic" => "public.heic",
        ".gif" => "com.compuserve.gif",
        ".mov" => "com.apple.quicktime-movie",
        ".mp4" => "public.mpeg-4",
        ".m4v" => "com.apple.m4v-video",
        ".mp3" => "public.mp3",
        ".pdf" => "com.adobe.pdf",
        ".txt" => "public.plain-text",
        ".zip" => "public.zip-archive",
        _ => "public.data",
    }
}

fn is_cert_refusal(err: &io::Error) -> bool {
    let mut cur: Option<&(dyn std::error::Error + 'static)> = err.get_ref().map(|e| e as &(dyn std::error::Error + 'static));
    while let Some(e) = cur {
        if let Some(tokio_rustls::rustls::Error::AlertReceived(alert)) =
            e.downcast_ref::<tokio_rustls::rustls::Error>()
        {
            return matches!(
                alert,
                AlertDescription::BadCertificate
                    | AlertDescription::CertificateUnknown
                    | AlertDescription::UnknownCA
                    | AlertDescription::AccessDenied
            );
        }
        cur = e.source();
    }
    false
}

/// Starts the detail of a probe the receiver hung up on.
pub(crate) const DROPPED: &str = "remote disconnected";

/// A hang-up reads differently every time: a clean end, an end without TLS
/// close_notify, or a reset in the language of Windows. Go by the kind.
fn probe_detail(e: &io::Error) -> String {
    use io::ErrorKind::{BrokenPipe, ConnectionAborted, ConnectionReset, UnexpectedEof};
    let text = e.to_string();
    if matches!(e.kind(), UnexpectedEof | ConnectionReset | ConnectionAborted | BrokenPipe) && !text.starts_with(DROPPED) {
        format!("{DROPPED}: {text}")
    } else {
        text
    }
}

fn format_host(address: Ipv6Addr, scope: u32) -> String {
    if scope != 0 {
        format!("[{address}%{scope}]")
    } else {
        format!("[{address}]")
    }
}

async fn connect_tls(
    address: Ipv6Addr,
    port: u16,
    scope: u32,
    tls: &Arc<ClientConfig>,
    timeout: Duration,
) -> Result<TlsStream<TcpStream>, ProbeError> {
    let target = SocketAddr::V6(SocketAddrV6::new(address, port, 0, scope));
    let tcp = match tokio::time::timeout(timeout, TcpStream::connect(target)).await {
        Ok(Ok(s)) => s,
        Ok(Err(e)) => {
            return Err(ProbeError::Unreachable {
                phase: "tcp",
                port,
                detail: e.to_string(),
            });
        }
        Err(_) => {
            return Err(ProbeError::Unreachable {
                phase: "tcp",
                port,
                detail: "timed out".into(),
            });
        }
    };
    tune_socket(&tcp);
    let connector = TlsConnector::from(tls.clone());
    let server_name = ServerName::try_from("airdrop.local").unwrap();
    match tokio::time::timeout(timeout, connector.connect(server_name, tcp)).await {
        Ok(Ok(s)) => Ok(s),
        Ok(Err(e)) => {
            if is_cert_refusal(&e) {
                return Err(ProbeError::Unwilling(e.to_string()));
            }
            Err(ProbeError::Unreachable {
                phase: "tls",
                port,
                detail: probe_detail(&e),
            })
        }
        Err(_) => Err(ProbeError::Unreachable {
            phase: "tls",
            port,
            detail: "timed out".into(),
        }),
    }
}

async fn post_plist<S: tokio::io::AsyncRead + tokio::io::AsyncWrite + Unpin>(
    conn: &mut Conn<S>,
    host_hdr: &str,
    path: &str,
    dict: &plist::Dictionary,
    timeout: Duration,
) -> Result<(u16, Vec<u8>), io::Error> {
    let mut body = Vec::with_capacity(512);
    plist::to_writer_binary(&mut body, &PlistValue::Dictionary(dict.clone()))
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
    let head = format!(
        "POST {path} HTTP/1.1\r\nHost: {host_hdr}\r\nUser-Agent: AirDrop/1.0\r\nConnection: keep-alive\r\nContent-Type: application/octet-stream\r\nContent-Length: {}\r\n\r\n",
        body.len()
    );
    tokio::time::timeout(timeout, async {
        conn.write_all(head.as_bytes()).await?;
        conn.write_all(&body).await?;
        conn.flush().await
    })
    .await
    .map_err(|_| io::Error::new(io::ErrorKind::TimedOut, "write timed out"))??;

    let resp_head = conn
        .read_head(timeout)
        .await?
        .ok_or_else(|| io::Error::new(io::ErrorKind::UnexpectedEof, DROPPED))?;
    let status = resp_head.status();
    let resp_body = match http::framing(&resp_head, MAX_RESPONSE_BYTES) {
        Ok(Framing::Length(0)) => Vec::new(),
        Ok(_) => conn
            .read_small_body(&resp_head, MAX_RESPONSE_BYTES, timeout)
            .await
            .map_err(|e| {
                let kind = if e.status == 408 { io::ErrorKind::TimedOut } else { io::ErrorKind::InvalidData };
                io::Error::new(kind, e.message)
            })?,
        Err(_) => Vec::new(),
    };
    Ok((status, resp_body))
}

pub struct ReceiverIdentity {
    pub name: String,
    pub model: Option<String>,
    pub certificate: CertificateDer<'static>,
}

fn leaf(stream: &TlsStream<TcpStream>) -> Option<&CertificateDer<'static>> {
    stream.get_ref().1.peer_certificates()?.first()
}

pub async fn receiver_identity(
    address: Ipv6Addr,
    port: u16,
    scope: u32,
    tls: Arc<ClientConfig>,
) -> Result<Option<ReceiverIdentity>, ProbeError> {
    let stream = connect_tls(address, port, scope, &tls, CONNECT_TIMEOUT).await?;
    let certificate = leaf(&stream).cloned().ok_or_else(|| ProbeError::Unwilling("missing receiver certificate".into()))?;
    let mut conn = Conn::new(stream);
    let mut dict = plist::Dictionary::new();
    if let Some(rec) = identity::record() {
        dict.insert("SenderRecordData".into(), PlistValue::Data(rec));
    }
    let host_hdr = format_host(address, scope);
    let (status, body) = post_plist(&mut conn, &host_hdr, "/Discover", &dict, CONNECT_TIMEOUT)
        .await
        .map_err(|e| ProbeError::Unreachable {
            phase: "http",
            port,
            detail: probe_detail(&e),
        })?;
    if status != 200 {
        return Ok(None);
    }
    let Ok(PlistValue::Dictionary(ans)) = plist::from_bytes::<PlistValue>(&body) else {
        return Ok(None);
    };
    let Some(name) = ans.get("ReceiverComputerName").and_then(|v| v.as_string()).filter(|s| !s.is_empty()) else {
        return Ok(None);
    };
    let model = ans.get("ReceiverModelName").and_then(|v| v.as_string()).map(str::to_string);
    Ok(Some(ReceiverIdentity { name: name.to_string(), model, certificate }))
}

pub struct SendWatch {
    pub(crate) receiver: CertificateDer<'static>,
    events: Arc<Events>,
    pub key: String,
    pub total: u64,
    pub cancelled: AtomicBool,
    pub reached: AtomicBool,
    pub was_accepted: AtomicBool,
    pub abort: Notify,
    said: Mutex<Option<Instant>>,
    on_progress: Mutex<Option<Box<dyn Fn() + Send + Sync>>>,
}

impl SendWatch {
    pub fn new(
        events: Arc<Events>,
        key: String,
        total: u64,
        receiver: CertificateDer<'static>,
        on_progress: Box<dyn Fn() + Send + Sync>,
    ) -> Arc<Self> {
        Arc::new(SendWatch {
            receiver,
            events,
            key,
            total,
            cancelled: AtomicBool::new(false),
            reached: AtomicBool::new(false),
            was_accepted: AtomicBool::new(false),
            abort: Notify::new(),
            said: Mutex::new(None),
            on_progress: Mutex::new(Some(on_progress)),
        })
    }

    pub fn state(&self, state: &str, done: Option<u64>, reason: Option<&str>, detail: Option<&str>) {
        let mut obj = serde_json::json!({
            "id": self.key,
            "state": state,
            "total": self.total,
        });
        if let Some(d) = done {
            obj["done"] = serde_json::json!(d);
        }
        if let Some(r) = reason {
            obj["reason"] = serde_json::json!(r);
        }
        if let Some(det) = detail {
            obj["detail"] = serde_json::json!(det);
        }
        self.events.say("send", obj);
    }

    // Check every new connection, including retries, before /Ask can disclose
    // filenames, a preview or a URL. /Upload uses this same TLS stream.
    fn connected(&self, stream: &TlsStream<TcpStream>) -> Result<(), DeliverError> {
        if leaf(stream) != Some(&self.receiver) {
            return Err(DeliverError::ReceiverChanged);
        }
        self.reached.store(true, Ordering::Release);
        Ok(())
    }

    pub fn accepted(&self) {
        self.was_accepted.store(true, Ordering::Release);
        self.state("sending", Some(0), None, None);
    }

    pub fn progress(&self, done: u64) {
        let now = Instant::now();
        {
            let mut s = self.said.lock().unwrap_or_else(|e| e.into_inner());
            if s.is_some_and(|t| now.duration_since(t) < PROGRESS_GAP) {
                return;
            }
            *s = Some(now);
        }
        if let Some(cb) = self.on_progress.lock().unwrap_or_else(|e| e.into_inner()).as_ref() {
            cb();
        }
        self.state("sending", Some(done.min(self.total)), None, None);
    }

    pub fn uploaded(&self) {
        self.state("finishing", Some(self.total), None, None);
    }

    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::Release);
        self.abort.notify_waiters();
    }
}

/// The largest FileIcon preview /Ask carries, as the client and engine.py cap it.
pub const FILE_ICON_MAX_BYTES: usize = 98_304;

/// The FileIcon a `send` command carries: base64 of a JP2/JPEG thumbnail the
/// client made. Anything malformed or out of range is dropped, as engine.py does.
pub fn file_icon(raw: Option<&str>) -> Option<Vec<u8>> {
    use base64::Engine;
    let raw = raw.filter(|s| (16..=140_000).contains(&s.len()))?;
    let icon = base64::engine::general_purpose::STANDARD.decode(raw).ok()?;
    (16..=FILE_ICON_MAX_BYTES).contains(&icon.len()).then_some(icon)
}

fn ask_body(sender_name: &str, files: &[OutgoingFile], transfer_id: &str, file_icon: Option<&[u8]>) -> plist::Dictionary {
    let mut tid = plist::Dictionary::new();
    tid.insert("id".into(), PlistValue::String(transfer_id.into()));
    let mut ttype = plist::Dictionary::new();
    ttype.insert("files".into(), PlistValue::Dictionary(plist::Dictionary::new()));

    let mut plist_files = Vec::with_capacity(files.len());
    for f in files {
        let mut fd = plist::Dictionary::new();
        fd.insert("FileName".into(), PlistValue::String(f.name.clone()));
        fd.insert("FileType".into(), PlistValue::String(uniform_type(&f.name).into()));
        fd.insert("FileSize".into(), PlistValue::Integer((f.size as i64).into()));
        fd.insert("FileBomPath".into(), PlistValue::String(format!("./{}", f.name)));
        fd.insert("FileIsDirectory".into(), PlistValue::Boolean(false));
        fd.insert("ShouldConvertMediaFormats".into(), PlistValue::Boolean(false));
        plist_files.push(PlistValue::Dictionary(fd));
    }

    let mut dict = plist::Dictionary::new();
    dict.insert("TransferID".into(), PlistValue::Dictionary(tid));
    dict.insert("TransferType".into(), PlistValue::Dictionary(ttype));
    dict.insert("SenderID".into(), PlistValue::String(hex::encode(rand::random::<[u8; 6]>())));
    dict.insert("BundleID".into(), PlistValue::String("com.apple.finder".into()));
    dict.insert("SenderComputerName".into(), PlistValue::String(sender_name.into()));
    dict.insert("SenderModelName".into(), PlistValue::String(DEFAULT_MODEL.into()));
    if let Some(rec) = identity::record() {
        dict.insert("SenderRecordData".into(), PlistValue::Data(rec));
    }
    dict.insert("Items".into(), PlistValue::Array(Vec::new()));
    dict.insert("Files".into(), PlistValue::Array(plist_files));
    dict.insert("ConvertMediaFormats".into(), PlistValue::Boolean(false));
    if let Some(icon) = file_icon.filter(|i| (16..=FILE_ICON_MAX_BYTES).contains(&i.len())) {
        dict.insert("FileIcon".into(), PlistValue::Data(icon.to_vec()));
    }
    dict
}

fn link_ask_body(sender_name: &str, urls: &[String], transfer_id: &str) -> plist::Dictionary {
    let mut tid = plist::Dictionary::new();
    tid.insert("id".into(), PlistValue::String(transfer_id.into()));
    let mut ttype = plist::Dictionary::new();
    ttype.insert("links".into(), PlistValue::Dictionary(plist::Dictionary::new()));

    let mut dict = plist::Dictionary::new();
    dict.insert("TransferID".into(), PlistValue::Dictionary(tid));
    dict.insert("TransferType".into(), PlistValue::Dictionary(ttype));
    dict.insert("SenderID".into(), PlistValue::String(hex::encode(rand::random::<[u8; 6]>())));
    dict.insert("BundleID".into(), PlistValue::String("com.apple.mobilesafari".into()));
    dict.insert("SenderComputerName".into(), PlistValue::String(sender_name.into()));
    dict.insert("SenderModelName".into(), PlistValue::String(DEFAULT_MODEL.into()));
    if let Some(rec) = identity::record() {
        dict.insert("SenderRecordData".into(), PlistValue::Data(rec));
    }
    dict.insert(
        "Items".into(),
        PlistValue::Array(urls.iter().map(|u| PlistValue::String(u.clone())).collect()),
    );
    dict.insert("Files".into(), PlistValue::Array(Vec::new()));
    dict.insert("ConvertMediaFormats".into(), PlistValue::Boolean(false));
    dict
}

// Pack the length and CRLF into the existing upload allocation. Separate
// writes of these few bytes create tiny TLS records with TCP_NODELAY.
const HEADROOM: usize = 2 * std::mem::size_of::<usize>() + 2;

fn frame_chunk(buf: &mut Vec<u8>) -> &[u8] {
    let len = buf.len() - HEADROOM;
    debug_assert!(len > 0);
    let header = format!("{len:x}\r\n");
    let start = HEADROOM - header.len();
    buf[start..HEADROOM].copy_from_slice(header.as_bytes());
    buf.extend_from_slice(b"\r\n");
    &buf[start..]
}

async fn write_chunk<S: tokio::io::AsyncRead + tokio::io::AsyncWrite + Unpin>(
    conn: &mut Conn<S>,
    buf: &mut Vec<u8>,
    watch: &SendWatch,
) -> Result<(), DeliverError> {
    let fut = tokio::time::timeout(UPLOAD_IDLE_TIMEOUT, conn.write_all(frame_chunk(buf)));
    tokio::select! {
        r = fut => match r {
            Ok(Ok(())) => Ok(()),
            Ok(Err(e)) => Err(DeliverError::Failed { reached: true, detail: e.to_string() }),
            Err(_) => Err(DeliverError::Timeout { was_accepted: true }),
        },
        _ = watch.abort.notified() => Err(DeliverError::Cancelled),
    }
}

#[allow(clippy::too_many_arguments)]
pub async fn deliver(
    address: Ipv6Addr,
    port: u16,
    scope: u32,
    tls: Arc<ClientConfig>,
    sender_name: &str,
    files: &[OutgoingFile],
    file_icon: Option<&[u8]>,
    watch: &Arc<SendWatch>,
) -> Result<Outcome, DeliverError> {
    if watch.cancelled.load(Ordering::Acquire) {
        return Err(DeliverError::Cancelled);
    }
    let stream = tokio::select! {
        r = connect_tls(address, port, scope, &tls, ASK_TIMEOUT) => match r {
            Ok(s) => s,
            Err(ProbeError::Unreachable { detail, .. }) => {
                let refused = detail.to_ascii_lowercase().contains("refused") || detail.contains("10061");
                let timed = detail.contains("timed out");
                if timed {
                    return Err(DeliverError::Timeout { was_accepted: false });
                }
                return Err(DeliverError::Retryable {
                    ask_drop: false,
                    refused,
                    reached: false,
                    detail,
                });
            }
            Err(ProbeError::Unwilling(detail)) => {
                return Err(DeliverError::Failed { reached: false, detail });
            }
        },
        _ = watch.abort.notified() => return Err(DeliverError::Cancelled),
    };
    watch.connected(&stream)?;

    let mut conn = Conn::new(stream);
    let transfer_id = uuid::Uuid::new_v4().to_string().to_uppercase();
    let host_hdr = format_host(address, scope);
    let ask_dict = ask_body(sender_name, files, &transfer_id, file_icon);

    let (status, _ans) = tokio::select! {
        r = post_plist(&mut conn, &host_hdr, "/Ask", &ask_dict, ASK_TIMEOUT) => match r {
            Ok(x) => x,
            Err(e) => {
                if e.kind() == io::ErrorKind::TimedOut {
                    return Err(DeliverError::Timeout { was_accepted: false });
                }
                let drop = matches!(e.kind(), io::ErrorKind::UnexpectedEof | io::ErrorKind::ConnectionReset | io::ErrorKind::BrokenPipe);
                if drop {
                    return Err(DeliverError::Retryable {
                        ask_drop: true,
                        refused: false,
                        reached: true,
                        detail: e.to_string(),
                    });
                }
                return Err(DeliverError::Failed { reached: true, detail: e.to_string() });
            }
        },
        _ = watch.abort.notified() => return Err(DeliverError::Cancelled),
    };

    if status != 200 {
        log::warn!("declined (status {status})");
        return Ok(Outcome::Declined);
    }

    let total = payload_bytes(files);
    log::info!(
        "accepted; sending {} file(s), {:.1} MB",
        files.len(),
        total as f64 / (1024.0 * 1024.0)
    );
    watch.accepted();

    let mut packer = Packer::new(files);
    let content_type = packer.content_type();
    let upload_head = format!(
        "POST /Upload HTTP/1.1\r\nHost: {host_hdr}\r\nUser-Agent: AirDrop/1.0\r\nConnection: keep-alive\r\nTotalBytes: {total}\r\nContent-Type: {content_type}\r\nTransferID: {transfer_id}\r\nTransfer-Encoding: chunked\r\n\r\n"
    );
    tokio::select! {
        r = tokio::time::timeout(UPLOAD_IDLE_TIMEOUT, conn.write_all(upload_head.as_bytes())) => match r {
            Ok(Ok(())) => {}
            Ok(Err(e)) => return Err(DeliverError::Failed { reached: true, detail: e.to_string() }),
            Err(_) => return Err(DeliverError::Timeout { was_accepted: true }),
        },
        _ = watch.abort.notified() => return Err(DeliverError::Cancelled),
    }

    let started = Instant::now();
    let broken = |e: cpio::CpioError| DeliverError::Failed { reached: true, detail: e.0 };
    let block=nekodrop_transfer::tuning::size("airdrop","fileRead");
    let flush=nekodrop_transfer::tuning::size("airdrop","flushThreshold");
    let mut wire_buf = Vec::with_capacity(block + flush + 1024);
    wire_buf.resize(HEADROOM, 0);
    let mut read_buf = vec![0u8; block];
    packer.start(&mut wire_buf).map_err(broken)?;
    let mut payload = 0u64;

    for file in files {
        packer.file(file, &mut wire_buf).map_err(broken)?;

        let mut f = tokio::fs::File::open(&file.path)
            .await
            .map_err(|e| DeliverError::Failed { reached: true, detail: e.to_string() })?;
        let mut remaining = file.size;
        while remaining > 0 {
            if watch.cancelled.load(Ordering::Acquire) {
                return Err(DeliverError::Cancelled);
            }
            let want = (remaining as usize).min(read_buf.len());
            let n = tokio::select! {
                r = f.read(&mut read_buf[..want]) => r.map_err(|e| DeliverError::Failed { reached: true, detail: e.to_string() })?,
                _ = watch.abort.notified() => return Err(DeliverError::Cancelled),
            };
            if n == 0 {
                return Err(DeliverError::Failed {
                    reached: true,
                    detail: format!("file {} truncated while reading", file.name),
                });
            }
            remaining -= n as u64;
            packer.data(&read_buf[..n], &mut wire_buf);
            payload += n as u64;
            watch.progress(payload);
            if wire_buf.len() >= HEADROOM + flush {
                write_chunk(&mut conn, &mut wire_buf, watch).await?;
                wire_buf.truncate(HEADROOM);
            }
        }
    }

    packer.finish(&mut wire_buf).map_err(broken)?;
    if wire_buf.len() > HEADROOM {
        write_chunk(&mut conn, &mut wire_buf, watch).await?;
    }

    tokio::select! {
        r = tokio::time::timeout(UPLOAD_IDLE_TIMEOUT, async {
            conn.write_all(b"0\r\n\r\n").await?;
            conn.flush().await
        }) => match r {
            Ok(Ok(())) => {}
            Ok(Err(e)) => return Err(DeliverError::Failed { reached: true, detail: e.to_string() }),
            Err(_) => return Err(DeliverError::Timeout { was_accepted: true }),
        },
        _ = watch.abort.notified() => return Err(DeliverError::Cancelled),
    }

    let upload_elapsed = started.elapsed();
    watch.uploaded();

    let patience = if needs_zip(files) { LARGE_ANSWER_TIMEOUT } else { UPLOAD_IDLE_TIMEOUT };
    let resp = tokio::select! {
        r = conn.read_head(patience) => match r {
            Ok(Some(h)) => h,
            Ok(None) => return Err(DeliverError::Failed { reached: true, detail: "remote disconnected".into() }),
            Err(e) if e.kind() == io::ErrorKind::TimedOut => return Err(DeliverError::Timeout { was_accepted: true }),
            Err(e) => return Err(DeliverError::Failed { reached: true, detail: e.to_string() }),
        },
        _ = watch.abort.notified() => return Err(DeliverError::Cancelled),
    };
    if http::framing(&resp, MAX_RESPONSE_BYTES).is_ok_and(|f| f != Framing::Length(0)) {
        let _ = conn.read_small_body(&resp, MAX_RESPONSE_BYTES, UPLOAD_IDLE_TIMEOUT).await;
    }

    let status = resp.status();
    if status != 200 {
        log::warn!("the receiver refused the upload (status {status})");
        return Ok(Outcome::Refused);
    }
    let secs = started.elapsed().as_secs_f64().max(0.001);
    let mbs = payload as f64 / (1024.0 * 1024.0) / secs;
    log::info!("AirDrop TX bytes={} upload_ms={} ack_ms={} upload_MiB_s={:.1} total_MiB_s={:.1}",
        total, upload_elapsed.as_millis(), started.elapsed().saturating_sub(upload_elapsed).as_millis(),
        total as f64 / 1048576. / upload_elapsed.as_secs_f64().max(0.001), mbs);
    log::info!("sent, at {mbs:.1} MB/s");
    Ok(Outcome::Sent)
}

pub async fn deliver_urls(
    address: Ipv6Addr,
    port: u16,
    scope: u32,
    tls: Arc<ClientConfig>,
    sender_name: &str,
    urls: &[String],
    watch: &Arc<SendWatch>,
) -> Result<Outcome, DeliverError> {
    if watch.cancelled.load(Ordering::Acquire) {
        return Err(DeliverError::Cancelled);
    }
    let stream = tokio::select! {
        r = connect_tls(address, port, scope, &tls, ASK_TIMEOUT) => match r {
            Ok(s) => s,
            Err(ProbeError::Unreachable { detail, .. }) => {
                let refused = detail.to_ascii_lowercase().contains("refused") || detail.contains("10061");
                let timed = detail.contains("timed out");
                if timed {
                    return Err(DeliverError::Timeout { was_accepted: false });
                }
                return Err(DeliverError::Retryable {
                    ask_drop: false,
                    refused,
                    reached: false,
                    detail,
                });
            }
            Err(ProbeError::Unwilling(detail)) => {
                return Err(DeliverError::Failed { reached: false, detail });
            }
        },
        _ = watch.abort.notified() => return Err(DeliverError::Cancelled),
    };
    watch.connected(&stream)?;

    let mut conn = Conn::new(stream);
    let transfer_id = uuid::Uuid::new_v4().to_string().to_uppercase();
    let host_hdr = format_host(address, scope);
    let ask_dict = link_ask_body(sender_name, urls, &transfer_id);

    let (status, _) = tokio::select! {
        r = post_plist(&mut conn, &host_hdr, "/Ask", &ask_dict, ASK_TIMEOUT) => match r {
            Ok(x) => x,
            Err(e) => {
                if e.kind() == io::ErrorKind::TimedOut {
                    return Err(DeliverError::Timeout { was_accepted: false });
                }
                let drop = matches!(e.kind(), io::ErrorKind::UnexpectedEof | io::ErrorKind::ConnectionReset | io::ErrorKind::BrokenPipe);
                if drop {
                    return Err(DeliverError::Retryable {
                        ask_drop: true,
                        refused: false,
                        reached: true,
                        detail: e.to_string(),
                    });
                }
                return Err(DeliverError::Failed { reached: true, detail: e.to_string() });
            }
        },
        _ = watch.abort.notified() => return Err(DeliverError::Cancelled),
    };

    if status != 200 {
        log::warn!("link declined (status {status})");
        return Ok(Outcome::Declined);
    }
    log::info!("link accepted ({} url(s))", urls.len());
    watch.accepted();
    Ok(Outcome::Sent)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn upload_reuses_one_frame_without_stale_prefix_or_trailer() {
        let mut buf = vec![0; HEADROOM];
        for n in [15, 16, 512 * 1024 + 32, 1, 0xffff, 0x10000] {
            buf.resize(HEADROOM + n, 0xa5);
            let frame = frame_chunk(&mut buf);
            let prefix = format!("{n:x}\r\n");
            assert!(frame.starts_with(prefix.as_bytes()));
            assert_eq!(frame.len(), prefix.len() + n + 2);
            assert!(frame[prefix.len()..prefix.len() + n].iter().all(|b| *b == 0xa5));
            assert!(frame.ends_with(b"\r\n"));
            buf.truncate(HEADROOM);
        }
    }
    use base64::Engine;

    #[test]
    fn a_hang_up_is_recognised_in_every_wording() {
        use io::ErrorKind::*;
        let detail = |kind, text: &str| probe_detail(&io::Error::new(kind, text));
        assert_eq!(detail(UnexpectedEof, DROPPED), DROPPED);
        assert!(detail(UnexpectedEof, "peer closed connection without sending TLS close_notify").starts_with(DROPPED));
        assert!(probe_detail(&io::Error::from_raw_os_error(if cfg!(windows) { 10054 } else { libc::ECONNRESET })).starts_with(DROPPED));
        assert!(!detail(TimedOut, "write timed out").starts_with(DROPPED));
        assert!(!detail(InvalidData, "received fatal alert").starts_with(DROPPED));
    }

    #[test]
    fn file_icon_limits() {
        let b64 = |n: usize| base64::engine::general_purpose::STANDARD.encode(vec![7u8; n]);
        assert_eq!(file_icon(Some(&b64(16))).map(|i| i.len()), Some(16));
        assert_eq!(file_icon(Some(&b64(FILE_ICON_MAX_BYTES))).map(|i| i.len()), Some(FILE_ICON_MAX_BYTES));
        assert!(file_icon(Some(&b64(FILE_ICON_MAX_BYTES + 1))).is_none());
        assert!(file_icon(Some(&b64(8))).is_none());
        assert!(file_icon(Some("not base64 at all, really not!!")).is_none());
        assert!(file_icon(None).is_none());
    }

    #[test]
    fn race_counts_file_bytes_without_cpio_records() {
        let files = [OutgoingFile {
            path: PathBuf::new(),
            name: "nekorace-0123456789abcdef01234567.bin".into(),
            size: nekodrop_transfer::sample::BYTES,
            mtime: 1,
        }];
        assert_eq!(payload_bytes(&files), 1_000_000_000);
        assert_eq!(archive_bytes(&files), 1_000_000_512);
    }

    /// One file of 8 GiB turns the whole transfer into a ZIP, as Apple's sender does (#476).
    #[test]
    fn large_files_go_as_a_zip() {
        let file = |name: &str, size| OutgoingFile { path: PathBuf::new(), name: name.into(), size, mtime: 1 };
        let small = [file("a", 3), file("b", cpio::MAX_PORTABLE_BYTES)];
        assert_eq!(cpio::MAX_PORTABLE_BYTES, (1 << 33) - 1);
        assert_eq!(Packer::new(&small).content_type(), "application/x-dvzip");
        let large = [file("a", 3), file("b", 1 << 33)];
        let mut packer = Packer::new(&large);
        assert_eq!(packer.content_type(), "application/zip");
        assert_eq!(payload_bytes(&large), (1 << 33) + 3);
        assert!(archive_bytes(&large) > payload_bytes(&large));
        let mut wire = Vec::new();
        let mut made = packer.start(&mut wire).unwrap();
        made += packer.file(&large[0], &mut wire).unwrap();
        made += packer.data(b"abc", &mut wire);
        made += packer.finish(&mut wire).unwrap();
        assert!(wire.starts_with(b"PK\x03\x04"));
        assert_eq!(made, wire.len() as u64);
        assert_eq!(made, zip::archive_length([("a", 3)]));
    }

    #[test]
    fn ask_carries_icon() {
        let with = ask_body("Neko", &[], "t", Some(&[1u8; 32]));
        assert!(matches!(with.get("FileIcon"), Some(PlistValue::Data(d)) if d.len() == 32));
        assert!(ask_body("Neko", &[], "t", None).get("FileIcon").is_none());
    }
}
