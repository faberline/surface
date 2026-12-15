//! The Surface devtools protocol over loopback TCP. Native only.
//! See `docs/devtools-protocol.md`, section "Native transport".
//!
//! One listener on `127.0.0.1:0`, a 32-byte random token and a session file
//! created once with mode 0600. A connection carries many requests, one
//! newline-delimited JSON line each. Every request line carries the token; a
//! wrong or missing token gets `unauthorized` and the connection closes.
use crate::{HostError, UserEvent};
use serde_json::{json, Value};
use std::{
    collections::HashMap,
    fs::OpenOptions,
    io::{Read, Write},
    net::{TcpListener, TcpStream},
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering},
        mpsc, Arc, Mutex,
    },
    thread::JoinHandle,
    time::{Duration, Instant},
};
use surface_devtools_protocol::{
    ErrorCode, Reply, Request, REQUEST_CAP_BYTES, RESPONSE_CAP_BYTES, TRACE_MAX_SUBSCRIBERS,
    TRACE_SUBSCRIBER_QUEUE_CAP, VERSION,
};
use winit::event_loop::EventLoopProxy;

/// The session file path. Separate from the jet bridge's `SURFACE_BRIDGE_SESSION`.
pub(crate) const ENV: &str = "SURFACE_DEVTOOLS_SESSION";
/// The `protocol` field of the session file.
const PROTOCOL: &str = "surface-devtools";
/// How long a connection thread waits for the runtime host.
const HOST_TIMEOUT: Duration = Duration::from_secs(5);
/// A connection with no complete request line for this long is closed.
const IDLE_TIMEOUT: Duration = Duration::from_secs(60);
/// How long a write of one reply may take.
const WRITE_TIMEOUT: Duration = Duration::from_secs(5);
/// Read poll interval, so a connection sees `stop` soon.
const POLL: Duration = Duration::from_millis(200);
/// Open connections at one time. More are refused.
const MAX_CONNECTIONS: usize = 8;

/// Outbound event frame queued for one subscribed connection.
#[derive(Debug)]
pub(crate) enum OutboundEvent {
    Line(String),
    CloseWith(String),
}

struct SubscriberEntry {
    conn_id: u64,
    cursor: Option<u64>,
    kinds: Option<Vec<String>>,
    tx: mpsc::SyncSender<OutboundEvent>,
    slow: Arc<AtomicBool>,
    dropped_notified: bool,
}

/// Host-side registry of live `Trace.subscribe` connections (O17).
///
/// Never blocks on a slow consumer: uses `try_send` on bounded per-subscriber
/// channels and drops overflowing subscribers with `slow_consumer`.
pub(crate) struct SubscriberHub {
    entries: Vec<SubscriberEntry>,
    pending_channels: HashMap<u64, (mpsc::SyncSender<OutboundEvent>, Arc<AtomicBool>)>,
}

impl SubscriberHub {
    pub(crate) fn new() -> Self {
        Self {
            entries: Vec::new(),
            pending_channels: HashMap::new(),
        }
    }

    #[cfg(test)]
    pub(crate) fn len(&self) -> usize {
        self.entries.len()
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub(crate) fn register_pending(
        &mut self,
        conn_id: u64,
        tx: mpsc::SyncSender<OutboundEvent>,
        slow: Arc<AtomicBool>,
    ) {
        self.pending_channels.insert(conn_id, (tx, slow));
    }

    pub(crate) fn take_pending(
        &mut self,
        conn_id: u64,
    ) -> Option<(mpsc::SyncSender<OutboundEvent>, Arc<AtomicBool>)> {
        self.pending_channels.remove(&conn_id)
    }

    #[cfg(test)]
    pub(crate) fn subscribe(
        &mut self,
        conn_id: u64,
        after_seq: Option<u64>,
        kinds: Option<Vec<String>>,
        tx: mpsc::SyncSender<OutboundEvent>,
    ) -> Result<Arc<AtomicBool>, &'static str> {
        let slow = Arc::new(AtomicBool::new(false));
        self.subscribe_with_flag(conn_id, after_seq, kinds, tx, Arc::clone(&slow))?;
        Ok(slow)
    }

    pub(crate) fn subscribe_with_flag(
        &mut self,
        conn_id: u64,
        after_seq: Option<u64>,
        kinds: Option<Vec<String>>,
        tx: mpsc::SyncSender<OutboundEvent>,
        slow: Arc<AtomicBool>,
    ) -> Result<(), &'static str> {
        self.entries.retain(|e| e.conn_id != conn_id);
        if self.entries.len() >= TRACE_MAX_SUBSCRIBERS {
            return Err("busy: subscriber limit reached (max 4)");
        }
        self.entries.push(SubscriberEntry {
            conn_id,
            cursor: after_seq,
            kinds,
            tx,
            slow,
            dropped_notified: false,
        });
        Ok(())
    }

    pub(crate) fn unsubscribe(&mut self, conn_id: u64) -> bool {
        let before = self.entries.len();
        self.entries.retain(|e| e.conn_id != conn_id);
        self.pending_channels.remove(&conn_id);
        self.entries.len() < before
    }

    #[cfg(test)]
    pub(crate) fn broadcast_record(&mut self, seq: u64, kind: &str, record_json: &str) {
        let mut i = 0;
        while i < self.entries.len() {
            let matches = self.entries[i]
                .kinds
                .as_ref()
                .is_none_or(|allowed| allowed.iter().any(|k| k == kind));
            if !matches {
                self.entries[i].cursor = Some(seq);
                i += 1;
                continue;
            }
            let line =
                format!("{{\"event\":\"Trace.record\",\"seq\":{seq},\"params\":{record_json}}}\n");
            match self.entries[i].tx.try_send(OutboundEvent::Line(line)) {
                Ok(()) => {
                    self.entries[i].cursor = Some(seq);
                    i += 1;
                }
                Err(mpsc::TrySendError::Full(_)) => {
                    self.entries[i].slow.store(true, Ordering::Release);
                    self.entries.swap_remove(i);
                }
                Err(mpsc::TrySendError::Disconnected(_)) => {
                    self.entries.swap_remove(i);
                }
            }
        }
    }

    pub(crate) fn publish_from_recorder(&mut self, recorder: &surface_app::trace::Recorder) {
        if self.entries.is_empty() {
            return;
        }
        let earliest = recorder.earliest_seq().unwrap_or(recorder.next_seq());
        let mut json_buf = String::new();
        let mut i = 0;
        while i < self.entries.len() {
            let mut drop_entry = false;
            if !self.entries[i].dropped_notified {
                self.entries[i].dropped_notified = true;
                if let Some(after) = self.entries[i].cursor {
                    let expected = after.saturating_add(1);
                    if expected < earliest {
                        let count = earliest - expected;
                        let line = format!(
                            "{{\"event\":\"Trace.dropped\",\"seq\":{earliest},\"params\":{{\"count\":{count}}}}}\n"
                        );
                        match self.entries[i].tx.try_send(OutboundEvent::Line(line)) {
                            Ok(()) => {}
                            Err(mpsc::TrySendError::Full(_)) => {
                                self.entries[i].slow.store(true, Ordering::Release);
                                drop_entry = true;
                            }
                            Err(mpsc::TrySendError::Disconnected(_)) => {
                                drop_entry = true;
                            }
                        }
                    }
                }
            }
            if drop_entry {
                self.entries.swap_remove(i);
                continue;
            }
            let cursor = self.entries[i].cursor;
            for record in recorder.records_after(cursor) {
                let kind = record.kind().as_str();
                let matches = self.entries[i]
                    .kinds
                    .as_ref()
                    .is_none_or(|allowed| allowed.iter().any(|k| k == kind));
                self.entries[i].cursor = Some(record.seq());
                if !matches {
                    continue;
                }
                json_buf.clear();
                record.write_json(&mut json_buf);
                let line = format!(
                    "{{\"event\":\"Trace.record\",\"seq\":{},\"params\":{json_buf}}}\n",
                    record.seq()
                );
                match self.entries[i].tx.try_send(OutboundEvent::Line(line)) {
                    Ok(()) => {}
                    Err(mpsc::TrySendError::Full(_)) => {
                        self.entries[i].slow.store(true, Ordering::Release);
                        drop_entry = true;
                        break;
                    }
                    Err(mpsc::TrySendError::Disconnected(_)) => {
                        drop_entry = true;
                        break;
                    }
                }
            }
            if drop_entry {
                self.entries.swap_remove(i);
            } else {
                i += 1;
            }
        }
    }

    pub(crate) fn notify_stopped(&mut self, next_seq: u64) {
        let line = format!("{{\"event\":\"Trace.stopped\",\"seq\":{next_seq},\"params\":{{}}}}\n");
        for entry in self.entries.drain(..) {
            let _ = entry.tx.try_send(OutboundEvent::Line(line.clone()));
        }
    }

    pub(crate) fn notify_closed(&mut self, next_seq: u64) {
        let line = format!("{{\"event\":\"Trace.closed\",\"seq\":{next_seq},\"params\":{{}}}}\n");
        for entry in self.entries.drain(..) {
            let _ = entry.tx.try_send(OutboundEvent::CloseWith(line.clone()));
        }
    }
}

static NEXT_CONN_ID: AtomicU64 = AtomicU64::new(1);

/// The reply channel for one native DevTools request.
pub(crate) struct DevtoolsReply(mpsc::SyncSender<Reply>);
impl DevtoolsReply {
    pub(crate) fn send(self, reply: Reply) {
        let _ = self.0.send(reply);
    }
}

/// What one read of the frame reader returns.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Frame {
    /// One request line, without its newline (and without a trailing `\r`).
    Line(Vec<u8>),
    /// The peer closed the connection.
    Closed,
    /// The line is longer than the request cap.
    TooLarge,
    /// No complete line within the idle timeout.
    Idle,
    /// The server is stopping.
    Stopped,
    /// A read failed.
    Failed,
}

/// Splits a byte stream into newline-delimited request lines. Bytes after a
/// newline stay in the buffer for the next call.
pub(crate) struct FrameReader {
    buffer: Vec<u8>,
    cap: usize,
}
impl FrameReader {
    pub(crate) fn new(cap: usize) -> Self {
        Self {
            buffer: Vec::new(),
            cap,
        }
    }
    /// The stream should have a short read timeout, so `stop` is seen.
    pub(crate) fn next(
        &mut self,
        stream: &mut impl Read,
        stop: &AtomicBool,
        idle: Duration,
    ) -> Frame {
        let deadline = Instant::now() + idle;
        let mut chunk = [0u8; 64 * 1024];
        loop {
            if stop.load(Ordering::Acquire) {
                return Frame::Stopped;
            }
            if let Some(end) = self.buffer.iter().position(|byte| *byte == b'\n') {
                if end > self.cap {
                    return Frame::TooLarge;
                }
                let mut line: Vec<u8> = self.buffer.drain(..=end).collect();
                line.pop();
                if line.last() == Some(&b'\r') {
                    line.pop();
                }
                return Frame::Line(line);
            }
            if self.buffer.len() > self.cap {
                return Frame::TooLarge;
            }
            if Instant::now() >= deadline {
                return Frame::Idle;
            }
            match stream.read(&mut chunk) {
                Ok(0) => return Frame::Closed,
                Ok(count) => self.buffer.extend_from_slice(&chunk[..count]),
                Err(error)
                    if matches!(
                        error.kind(),
                        std::io::ErrorKind::WouldBlock
                            | std::io::ErrorKind::TimedOut
                            | std::io::ErrorKind::Interrupted
                    ) => {}
                Err(_) => return Frame::Failed,
            }
        }
    }
}

/// One reply line with its newline. A reply over `cap` bytes becomes
/// `too_large` with the same id.
pub(crate) fn encode(reply: &Reply, cap: usize) -> Vec<u8> {
    let mut bytes = match serde_json::to_vec(reply) {
        Ok(bytes) if bytes.len() <= cap => bytes,
        Ok(bytes) => serde_json::to_vec(&Reply::error(
            reply.id,
            ErrorCode::TooLarge,
            format!(
                "the reply has {} bytes; the response cap is {cap} bytes",
                bytes.len()
            ),
        ))
        .unwrap_or_default(),
        Err(error) => serde_json::to_vec(&Reply::error(
            reply.id,
            ErrorCode::ActionFailed,
            format!("serialization_failed: {error}"),
        ))
        .unwrap_or_default(),
    };
    bytes.push(b'\n');
    bytes
}

/// Compare without an early exit on the first differing byte.
fn same_token(given: &str, token: &str) -> bool {
    let (given, token) = (given.as_bytes(), token.as_bytes());
    given.len() == token.len()
        && given
            .iter()
            .zip(token)
            .fold(0u8, |acc, (a, b)| acc | (a ^ b))
            == 0
}

/// What to do after one request line.
enum Next {
    Reply(Reply),
    /// Send the reply, then close the connection.
    Close(Reply),
}

/// Check one request line and run it. The token is checked before anything
/// is dispatched.
fn handle_line(line: &[u8], token: &str, dispatch: &mut impl FnMut(Request) -> Reply) -> Next {
    let value: Value = match serde_json::from_slice(line) {
        Ok(value) => value,
        Err(error) => {
            return Next::Reply(Reply::error(
                0,
                ErrorCode::InvalidParams,
                format!("invalid JSON: {error}"),
            ))
        }
    };
    let id = value.get("id").and_then(Value::as_u64);
    let given = value.get("token").and_then(Value::as_str).unwrap_or("");
    if !same_token(given, token) {
        return Next::Close(Reply::error(
            id.unwrap_or(0),
            ErrorCode::Unauthorized,
            "invalid devtools session token",
        ));
    }
    let Some(id) = id else {
        return Next::Reply(Reply::error(
            0,
            ErrorCode::InvalidParams,
            "request needs an integer id",
        ));
    };
    match serde_json::from_value::<Request>(value) {
        Ok(request) => Next::Reply(dispatch(request)),
        Err(error) => Next::Reply(Reply::error(
            id,
            ErrorCode::InvalidParams,
            error.to_string(),
        )),
    }
}

fn write_reply(stream: &mut TcpStream, reply: &Reply) -> bool {
    let bytes = encode(reply, RESPONSE_CAP_BYTES as usize);
    stream
        .write_all(&bytes)
        .and_then(|_| stream.flush())
        .is_ok()
}

fn drain_events(
    stream: &mut TcpStream,
    sub_rx: &mut Option<mpsc::Receiver<OutboundEvent>>,
    slow_flag: &Option<Arc<AtomicBool>>,
) -> bool {
    if slow_flag
        .as_ref()
        .is_some_and(|flag| flag.load(Ordering::Acquire))
    {
        let msg = "{\"event\":\"Trace.dropped\",\"seq\":0,\"params\":{\"count\":1,\"reason\":\"slow_consumer\"}}\n";
        let _ = stream
            .write_all(msg.as_bytes())
            .and_then(|_| stream.flush());
        let _ = stream.shutdown(std::net::Shutdown::Both);
        return false;
    }
    let Some(rx) = sub_rx.as_ref() else {
        return true;
    };
    loop {
        match rx.try_recv() {
            Ok(OutboundEvent::Line(line)) => {
                if stream
                    .write_all(line.as_bytes())
                    .and_then(|_| stream.flush())
                    .is_err()
                {
                    return false;
                }
            }
            Ok(OutboundEvent::CloseWith(line)) => {
                let _ = stream
                    .write_all(line.as_bytes())
                    .and_then(|_| stream.flush());
                let _ = stream.shutdown(std::net::Shutdown::Both);
                return false;
            }
            Err(mpsc::TryRecvError::Empty) => return true,
            Err(mpsc::TryRecvError::Disconnected) => {
                *sub_rx = None;
                return true;
            }
        }
    }
}

/// Serve one connection until it closes, idles, fails or the server stops.
fn serve(
    mut stream: TcpStream,
    token: &str,
    dispatch: &impl Fn(Request) -> Reply,
    stop: &AtomicBool,
    hub: &Arc<Mutex<SubscriberHub>>,
) {
    if stream.set_nonblocking(false).is_err()
        || stream.set_read_timeout(Some(POLL)).is_err()
        || stream.set_write_timeout(Some(WRITE_TIMEOUT)).is_err()
    {
        return;
    }
    let conn_id = NEXT_CONN_ID.fetch_add(1, Ordering::Relaxed);
    let mut sub_rx: Option<mpsc::Receiver<OutboundEvent>> = None;
    let mut slow_flag: Option<Arc<AtomicBool>> = None;
    let mut reader = FrameReader::new(REQUEST_CAP_BYTES as usize);
    let mut last_activity = Instant::now();
    loop {
        if !drain_events(&mut stream, &mut sub_rx, &slow_flag) {
            break;
        }
        let poll_window = if sub_rx.is_some() { POLL } else { IDLE_TIMEOUT };
        match reader.next(&mut stream, stop, poll_window) {
            Frame::Idle => {
                if sub_rx.is_none() && last_activity.elapsed() >= IDLE_TIMEOUT {
                    break;
                }
            }
            Frame::Line(line) if line.iter().all(u8::is_ascii_whitespace) => {}
            Frame::Line(line) => {
                last_activity = Instant::now();
                let mut pending_rx: Option<(mpsc::Receiver<OutboundEvent>, Arc<AtomicBool>)> = None;
                let mut is_unsubscribe = false;
                let mut wrapped = |mut req: Request| -> Reply {
                    if req.method == "Trace.subscribe" {
                        let (tx, rx) = mpsc::sync_channel(TRACE_SUBSCRIBER_QUEUE_CAP);
                        let slow = Arc::new(AtomicBool::new(false));
                        if let Ok(mut guard) = hub.lock() {
                            guard.register_pending(conn_id, tx, Arc::clone(&slow));
                        }
                        if let Some(obj) = req.params.as_object_mut() {
                            obj.insert("_conn_id".into(), json!(conn_id));
                        } else {
                            req.params = json!({ "_conn_id": conn_id });
                        }
                        pending_rx = Some((rx, slow));
                    } else if req.method == "Trace.unsubscribe" {
                        is_unsubscribe = true;
                        if let Some(obj) = req.params.as_object_mut() {
                            obj.insert("_conn_id".into(), json!(conn_id));
                        } else {
                            req.params = json!({ "_conn_id": conn_id });
                        }
                    }
                    dispatch(req)
                };
                match handle_line(&line, token, &mut wrapped) {
                    Next::Reply(reply) => {
                        if reply.ok {
                            if let Some((rx, slow)) = pending_rx.take() {
                                sub_rx = Some(rx);
                                slow_flag = Some(slow);
                            } else if is_unsubscribe {
                                sub_rx = None;
                                slow_flag = None;
                            }
                        } else if pending_rx.is_some() {
                            if let Ok(mut guard) = hub.lock() {
                                guard.take_pending(conn_id);
                            }
                        }
                        if !write_reply(&mut stream, &reply) {
                            break;
                        }
                    }
                    Next::Close(reply) => {
                        write_reply(&mut stream, &reply);
                        let _ = stream.shutdown(std::net::Shutdown::Both);
                        break;
                    }
                }
            }
            Frame::TooLarge => {
                log::warn!(
                    target: "surface_platform",
                    "devtools request line exceeded cap ({REQUEST_CAP_BYTES} bytes)"
                );
                let reply = Reply::error(
                    0,
                    ErrorCode::TooLarge,
                    format!("a request line is over the cap of {REQUEST_CAP_BYTES} bytes"),
                );
                write_reply(&mut stream, &reply);
                let _ = stream.shutdown(std::net::Shutdown::Write);
                drain(&mut stream, stop);
                break;
            }
            Frame::Closed | Frame::Stopped | Frame::Failed => break,
        }
    }
    if let Ok(mut guard) = hub.lock() {
        guard.unsubscribe(conn_id);
    }
}

fn drain(stream: &mut TcpStream, stop: &AtomicBool) {
    let deadline = Instant::now() + Duration::from_secs(2);
    let mut chunk = [0u8; 64 * 1024];
    while Instant::now() < deadline && !stop.load(Ordering::Acquire) {
        match stream.read(&mut chunk) {
            Ok(0) => return,
            Ok(_) => {}
            Err(error)
                if matches!(
                    error.kind(),
                    std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                ) => {}
            Err(_) => return,
        }
    }
}

/// Counts one open connection while alive.
struct Slot(Arc<AtomicUsize>);
impl Drop for Slot {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::AcqRel);
    }
}

pub(crate) struct Server {
    path: PathBuf,
    token: String,
    stop: Arc<AtomicBool>,
    hub: Arc<Mutex<SubscriberHub>>,
    worker: Option<JoinHandle<()>>,
}

type PendingRequest = (Request, DevtoolsReply);

fn host_timeout_for(request: &Request) -> Duration {
    surface_devtools_protocol::wait_host_timeout_ms(request)
        .map(|ms| Duration::from_millis(ms) + Duration::from_secs(2))
        .unwrap_or(HOST_TIMEOUT)
}

fn forward_to_host(
    request: Request,
    submit: impl FnOnce(Request, DevtoolsReply) -> Result<(), (ErrorCode, &'static str)>,
) -> Reply {
    let id = request.id;
    let timeout = host_timeout_for(&request);
    let (sender, receiver) = mpsc::sync_channel(1);
    if let Err((code, message)) = submit(request, DevtoolsReply(sender)) {
        return Reply::error(id, code, message);
    }
    receiver.recv_timeout(timeout).unwrap_or_else(|_| {
        Reply::error(
            id,
            ErrorCode::HostTimeout,
            "the application did not reply; a submitted action may already have run",
        )
    })
}

impl Server {
    pub(crate) fn hub(&self) -> &Arc<Mutex<SubscriberHub>> {
        &self.hub
    }

    pub(crate) fn session_path() -> Option<PathBuf> {
        std::env::var_os(ENV).map(PathBuf::from)
    }

    /// Queue authenticated requests for a host that owns its runtime on the current thread.
    pub(crate) fn start_queued(
        path: PathBuf,
        application: &str,
    ) -> Result<(Self, mpsc::Receiver<PendingRequest>), Box<dyn std::error::Error>> {
        let (sender, receiver) = mpsc::sync_channel(MAX_CONNECTIONS);
        let server = Self::start(path, application, move |request| {
            forward_to_host(request, |request, reply| {
                sender
                    .try_send((request, reply))
                    .map_err(|error| match error {
                        mpsc::TrySendError::Full(_) => {
                            (ErrorCode::NotReady, "the application is busy")
                        }
                        mpsc::TrySendError::Disconnected(_) => {
                            (ErrorCode::HostClosed, "the application host closed")
                        }
                    })
            })
        })?;
        Ok((server, receiver))
    }

    /// Start when `SURFACE_DEVTOOLS_SESSION` is set. Requests go to the event
    /// loop as `UserEvent::Devtools`.
    pub(crate) fn install(
        proxy: EventLoopProxy<UserEvent>,
        application: &str,
    ) -> Result<Option<Self>, HostError> {
        let Some(path) = Self::session_path() else {
            return Ok(None);
        };
        let dispatch = move |request: Request| {
            forward_to_host(request, |request, reply| {
                proxy
                    .send_event(UserEvent::Devtools {
                        request: Box::new(request),
                        reply,
                    })
                    .map_err(|_| (ErrorCode::HostClosed, "the application event loop closed"))
            })
        };
        Self::start(path, application, dispatch)
            .map(Some)
            .map_err(|error| HostError(format!("native devtools: {error}")))
    }

    /// Bind, write the session file once, then serve on worker threads.
    pub(crate) fn start<D>(
        path: PathBuf,
        application: &str,
        dispatch: D,
    ) -> Result<Self, Box<dyn std::error::Error>>
    where
        D: Fn(Request) -> Reply + Clone + Send + 'static,
    {
        let listener = TcpListener::bind("127.0.0.1:0")?;
        listener.set_nonblocking(true)?;
        let mut random = [0u8; 32];
        getrandom::fill(&mut random).map_err(|error| format!("session token: {error}"))?;
        let token: String = random.iter().map(|byte| format!("{byte:02x}")).collect();
        let session = json!({
            "protocol": PROTOCOL,
            "version": VERSION,
            "endpoint": listener.local_addr()?.to_string(),
            "token": token,
            "pid": std::process::id(),
            "application": application,
        });
        let mut options = OpenOptions::new();
        // Never overwrite: an existing file is an error.
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let mut file = options
            .open(&path)
            .map_err(|error| format!("session file {}: {error}", path.display()))?;
        let stop = Arc::new(AtomicBool::new(false));
        let hub = Arc::new(Mutex::new(SubscriberHub::new()));
        // From here on, `Drop` removes the file we created.
        let mut server = Self {
            path,
            token: token.clone(),
            stop: stop.clone(),
            hub: Arc::clone(&hub),
            worker: None,
        };
        serde_json::to_writer(&mut file, &session)?;
        file.flush()?;
        drop(file);
        let open = Arc::new(AtomicUsize::new(0));
        server.worker = Some(
            std::thread::Builder::new()
                .name("surface-devtools".into())
                .spawn(move || {
                    while !stop.load(Ordering::Acquire) {
                        match listener.accept() {
                            Ok((mut stream, _)) => {
                                if open.fetch_add(1, Ordering::AcqRel) >= MAX_CONNECTIONS {
                                    open.fetch_sub(1, Ordering::AcqRel);
                                    let _ = stream.set_nonblocking(false);
                                    let _ = stream.set_write_timeout(Some(WRITE_TIMEOUT));
                                    write_reply(
                                        &mut stream,
                                        &Reply::error(
                                            0,
                                            ErrorCode::NotReady,
                                            "too many devtools connections",
                                        ),
                                    );
                                    continue;
                                }
                                let slot = Slot(open.clone());
                                let (token, dispatch, stop, hub) = (
                                    token.clone(),
                                    dispatch.clone(),
                                    stop.clone(),
                                    Arc::clone(&hub),
                                );
                                let spawned = std::thread::Builder::new()
                                    .name("surface-devtools-conn".into())
                                    .spawn(move || {
                                        let _slot = slot;
                                        serve(stream, &token, &dispatch, &stop, &hub);
                                    });
                                // On a spawn error the closure, and its slot, drop here.
                                drop(spawned);
                            }
                            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                                std::thread::sleep(Duration::from_millis(20))
                            }
                            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => {}
                            Err(_) => break,
                        }
                    }
                })?,
        );
        Ok(server)
    }
}
impl Drop for Server {
    /// Stop accepting, then remove the session file if it is still ours.
    /// Connection threads see `stop` within one poll interval; they are not
    /// joined, so a request waiting on a closed event loop cannot hold up exit.
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
        let owned = std::fs::read(&self.path)
            .ok()
            .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
            .is_some_and(|session| {
                session["token"].as_str() == Some(self.token.as_str())
                    && session["pid"].as_u64() == Some(u64::from(std::process::id()))
            });
        if owned {
            let _ = std::fs::remove_file(&self.path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Value};
    use std::io::{BufRead, BufReader, Cursor, Write};
    use std::net::TcpStream;
    use surface_devtools_protocol::{ErrorCode, REQUEST_CAP_BYTES, RESPONSE_CAP_BYTES};

    const IDLE: Duration = Duration::from_secs(1);

    fn frames(input: &[u8], cap: usize) -> Vec<Frame> {
        let mut reader = FrameReader::new(cap);
        let mut stream = Cursor::new(input.to_vec());
        let stop = AtomicBool::new(false);
        let mut out = Vec::new();
        loop {
            let frame = reader.next(&mut stream, &stop, IDLE);
            let done = !matches!(frame, Frame::Line(_));
            out.push(frame);
            if done {
                return out;
            }
        }
    }

    #[test]
    fn frame_reader_splits_lines_and_keeps_the_rest() {
        assert_eq!(
            frames(b"{\"a\":1}\n{\"b\":2}\r\n\nrest", 64),
            vec![
                Frame::Line(b"{\"a\":1}".to_vec()),
                Frame::Line(b"{\"b\":2}".to_vec()),
                Frame::Line(Vec::new()),
                Frame::Closed,
            ]
        );
    }

    #[test]
    fn frame_reader_rejects_a_line_over_the_request_cap() {
        assert_eq!(
            frames(b"12345678\n", 8),
            vec![Frame::Line(b"12345678".to_vec()), Frame::Closed]
        );
        assert_eq!(frames(b"123456789\n", 8), vec![Frame::TooLarge]);
        // No newline at all: the reader stops at the cap, not at the end.
        let cap = REQUEST_CAP_BYTES as usize;
        let long = vec![b'x'; cap + 1];
        assert_eq!(frames(&long, cap), vec![Frame::TooLarge]);
    }

    #[test]
    fn frame_reader_stops_when_asked() {
        let mut reader = FrameReader::new(64);
        let stop = AtomicBool::new(true);
        assert_eq!(
            reader.next(&mut Cursor::new(b"x".to_vec()), &stop, IDLE),
            Frame::Stopped
        );
    }

    #[test]
    fn encode_keeps_a_reply_at_the_cap_and_replaces_one_over_it() {
        let small = Reply::ok(7, json!({"a": 1}));
        let line = encode(&small, 1024);
        assert_eq!(line.last(), Some(&b'\n'));
        let back: Reply = serde_json::from_slice(&line[..line.len() - 1]).unwrap();
        assert_eq!(back, small);
        let exact = line.len() - 1;
        assert_eq!(encode(&small, exact), line);

        let line = encode(&small, exact - 1);
        let back: Reply = serde_json::from_slice(&line[..line.len() - 1]).unwrap();
        assert_eq!(back.id, 7);
        assert_eq!(back.error.unwrap().code, ErrorCode::TooLarge);
    }

    /// A temporary folder for one session file.
    fn folder(name: &str) -> PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!(
            "surface-devtools-{name}-{}-{nanos}",
            std::process::id()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// Echoes the method. `Big` returns a result over the response cap.
    fn fake(request: Request) -> Reply {
        if request.method == "Big" {
            let size = RESPONSE_CAP_BYTES as usize + 1;
            return Reply::ok(request.id, Value::String("x".repeat(size)));
        }
        Reply::ok(request.id, json!({"method": request.method}))
    }

    fn session(path: &std::path::Path) -> Value {
        serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap()
    }

    fn connect(session: &Value) -> TcpStream {
        let stream = TcpStream::connect(session["endpoint"].as_str().unwrap()).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(10)))
            .unwrap();
        stream
    }

    fn call(stream: &mut TcpStream, reader: &mut BufReader<TcpStream>, line: &str) -> Value {
        stream.write_all(line.as_bytes()).unwrap();
        stream.write_all(b"\n").unwrap();
        let mut text = String::new();
        reader.read_line(&mut text).unwrap();
        serde_json::from_str(&text).unwrap_or_else(|e| panic!("reply {text:?}: {e}"))
    }

    #[test]
    fn server_writes_a_private_loopback_session_file_and_removes_it() {
        let dir = folder("session");
        let path = dir.join("session.json");
        let server = Server::start(path.clone(), "Test app", fake).unwrap();
        let session = session(&path);
        assert_eq!(session["protocol"], "surface-devtools");
        assert_eq!(session["version"], 1);
        assert_eq!(session["application"], "Test app");
        assert_eq!(session["pid"], std::process::id());
        assert!(session["endpoint"]
            .as_str()
            .unwrap()
            .starts_with("127.0.0.1:"));
        assert_eq!(session["token"].as_str().unwrap().len(), 64);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(&path).unwrap().permissions().mode() & 0o777;
            assert_eq!(mode, 0o600);
        }
        drop(server);
        assert!(!path.exists());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn server_never_overwrites_an_existing_session_file() {
        let dir = folder("existing");
        let path = dir.join("session.json");
        std::fs::write(&path, "keep me").unwrap();
        assert!(Server::start(path.clone(), "Test app", fake).is_err());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "keep me");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn server_rejects_a_wrong_or_missing_token_and_closes() {
        let dir = folder("token");
        let path = dir.join("session.json");
        let _server = Server::start(path.clone(), "Test app", fake).unwrap();
        let session = session(&path);
        for line in [
            r#"{"v":1,"id":5,"method":"DOM.snapshot","token":"wrong"}"#,
            r#"{"v":1,"id":5,"method":"DOM.snapshot"}"#,
        ] {
            let mut stream = connect(&session);
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            let reply = call(&mut stream, &mut reader, line);
            assert_eq!(reply["id"], 5);
            assert_eq!(reply["ok"], false);
            assert_eq!(reply["error"]["code"], "unauthorized");
            let mut rest = String::new();
            assert_eq!(reader.read_line(&mut rest).unwrap(), 0, "closed");
        }
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn queued_host_only_receives_authenticated_requests() {
        let dir = folder("queued");
        let path = dir.join("session.json");
        let (server, pending) = Server::start_queued(path.clone(), "Headless").unwrap();
        let info = session(&path);
        let mut untrusted = connect(&info);
        let mut reader = BufReader::new(untrusted.try_clone().unwrap());
        let rejected = call(
            &mut untrusted,
            &mut reader,
            r#"{"v":1,"id":1,"method":"DOM.snapshot","token":"wrong"}"#,
        );
        assert_eq!(rejected["error"]["code"], "unauthorized");
        assert!(matches!(pending.try_recv(), Err(mpsc::TryRecvError::Empty)));

        let mut trusted = connect(&info);
        let mut reader = BufReader::new(trusted.try_clone().unwrap());
        let line = json!({"v":1,"id":2,"method":"DOM.snapshot","token":info["token"]}).to_string();
        std::thread::scope(|scope| {
            scope.spawn(move || {
                let (request, reply) = pending.recv_timeout(HOST_TIMEOUT).unwrap();
                reply.send(fake(request));
            });
            let result = call(&mut trusted, &mut reader, &line);
            assert_eq!(
                result,
                json!({"id":2,"ok":true,"result":{"method":"DOM.snapshot"}})
            );
        });
        let closed = call(&mut trusted, &mut reader, &line);
        assert_eq!(closed["error"]["code"], "host_closed");
        drop(server);
        assert!(!path.exists());
        std::fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn server_answers_several_requests_on_one_connection() {
        let dir = folder("connection");
        let path = dir.join("session.json");
        let _server = Server::start(path.clone(), "Test app", fake).unwrap();
        let session = session(&path);
        let token = session["token"].as_str().unwrap().to_string();
        let mut stream = connect(&session);
        let mut reader = BufReader::new(stream.try_clone().unwrap());
        for (id, method) in [(1, "Devtools.capabilities"), (2, "DOM.snapshot")] {
            let line = json!({"v":1,"id":id,"method":method,"token":token}).to_string();
            let reply = call(&mut stream, &mut reader, &line);
            assert_eq!(reply, json!({"id":id,"ok":true,"result":{"method":method}}));
        }
        // Not JSON, then no id: invalid_params, the connection stays open.
        let reply = call(&mut stream, &mut reader, "not json");
        assert_eq!(reply["error"]["code"], "invalid_params");
        let reply = call(
            &mut stream,
            &mut reader,
            &json!({"v":1,"method":"DOM.snapshot","token":token}).to_string(),
        );
        assert_eq!(reply["id"], 0);
        assert_eq!(reply["error"]["code"], "invalid_params");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn server_turns_an_over_cap_reply_into_too_large_and_keeps_the_connection() {
        let dir = folder("response-cap");
        let path = dir.join("session.json");
        let _server = Server::start(path.clone(), "Test app", fake).unwrap();
        let session = session(&path);
        let token = session["token"].as_str().unwrap().to_string();
        let mut stream = connect(&session);
        let mut reader = BufReader::new(stream.try_clone().unwrap());
        let line = json!({"v":1,"id":3,"method":"Big","token":token}).to_string();
        let reply = call(&mut stream, &mut reader, &line);
        assert_eq!(reply["id"], 3);
        assert_eq!(reply["error"]["code"], "too_large");
        let line = json!({"v":1,"id":4,"method":"DOM.snapshot","token":token}).to_string();
        let reply = call(&mut stream, &mut reader, &line);
        assert_eq!(reply["id"], 4);
        assert_eq!(reply["ok"], true);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn server_rejects_a_request_over_the_request_cap() {
        let dir = folder("request-cap");
        let path = dir.join("session.json");
        let _server = Server::start(path.clone(), "Test app", fake).unwrap();
        let session = session(&path);
        let mut stream = connect(&session);
        let mut reader = BufReader::new(stream.try_clone().unwrap());
        let padding = "x".repeat(REQUEST_CAP_BYTES as usize);
        let line = json!({"v":1,"id":9,"method":"DOM.snapshot","pad":padding}).to_string();
        let reply = call(&mut stream, &mut reader, &line);
        assert_eq!(reply["error"]["code"], "too_large");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn non_wait_requests_keep_five_second_host_timeout() {
        let non_wait = Request {
            v: VERSION,
            id: 1,
            method: "DOM.snapshot".into(),
            params: json!({}),
        };
        assert_eq!(host_timeout_for(&non_wait), Duration::from_secs(5));

        let wait_default = Request {
            v: VERSION,
            id: 2,
            method: "Wait.idle".into(),
            params: json!({}),
        };
        assert_eq!(host_timeout_for(&wait_default), Duration::from_secs(7));

        let wait_long = Request {
            v: VERSION,
            id: 3,
            method: "Wait.node".into(),
            params: json!({"id": "x", "state": "present", "timeout_ms": 12_000}),
        };
        assert_eq!(host_timeout_for(&wait_long), Duration::from_secs(14));
    }

    #[test]
    fn subscriber_hub_enforces_limit_of_four_and_drops_slow_consumer_without_blocking() {
        let mut hub = SubscriberHub::new();
        let mut rxs = Vec::new();
        for conn_id in 1..=4 {
            let (tx, rx) = std::sync::mpsc::sync_channel(TRACE_SUBSCRIBER_QUEUE_CAP);
            hub.subscribe(conn_id, None, None, tx).unwrap();
            rxs.push(rx);
        }
        let (tx5, _rx5) = std::sync::mpsc::sync_channel(TRACE_SUBSCRIBER_QUEUE_CAP);
        assert!(hub.subscribe(5, None, None, tx5).is_err());

        // Push 2000 events into 1024-cap queues without reading: producer must not block
        // and slow subscribers must be dropped.
        let start = Instant::now();
        for seq in 0..2000u64 {
            hub.broadcast_record(seq, "Input", &format!("{{\"seq\":{seq}}}"));
        }
        assert!(
            start.elapsed() < Duration::from_millis(500),
            "broadcast blocked on slow consumer"
        );
        assert_eq!(
            hub.len(),
            0,
            "all 4 slow consumers should have been dropped"
        );
    }

    #[test]
    fn subscriber_hub_publish_from_recorder_filters_kinds_notifies_dropped_stopped_and_closed() {
        let mut recorder = surface_app::trace::Recorder::with_capacity(2, Box::new(|| 10.0));
        recorder.record_present(1.0, 0.5);
        recorder.record_present(2.0, 0.5);
        recorder.record_present(3.0, 0.5);
        recorder.record_present(4.0, 0.5);

        let mut hub = SubscriberHub::new();
        assert!(hub.is_empty());

        // Subscribe with stale cursor 0 and filter `kinds: ["Present"]`.
        let (tx, rx) = mpsc::sync_channel(16);
        let _slow = hub
            .subscribe(10, Some(0), Some(vec!["Present".into()]), tx)
            .unwrap();
        hub.publish_from_recorder(&recorder);

        // First event must be Trace.dropped (seq 0..1 overwritten), followed by kept Present records.
        let mut lines = Vec::new();
        while let Ok(OutboundEvent::Line(l)) = rx.try_recv() {
            lines.push(l);
        }
        assert!(
            lines
                .iter()
                .any(|l| l.contains("\"event\":\"Trace.dropped\"")),
            "expected Trace.dropped, got {lines:?}"
        );
        assert!(lines
            .iter()
            .any(|l| l.contains("\"event\":\"Trace.record\"")));

        // Filter mismatch advances cursor without sending; disconnected receiver is pruned.
        let (tx_drop, rx_drop) = mpsc::sync_channel(4);
        hub.subscribe(12, None, Some(vec!["Input".into()]), tx_drop)
            .unwrap();
        hub.broadcast_record(99, "Present", "{\"seq\":99}");
        let rec99 = rx.try_recv().unwrap();
        assert!(matches!(rec99, OutboundEvent::Line(ref s) if s.contains("\"seq\":99")));
        drop(rx_drop);
        hub.broadcast_record(100, "Input", "{\"seq\":100}");

        // notify_stopped sends Trace.stopped and clears hub.
        hub.notify_stopped(recorder.next_seq());
        let stopped = rx.try_recv().unwrap();
        assert!(matches!(stopped, OutboundEvent::Line(ref s) if s.contains("Trace.stopped")));
        assert!(hub.is_empty());

        // notify_closed sends CloseWith(Trace.closed) and clears hub.
        let (tx2, rx2) = mpsc::sync_channel(4);
        hub.subscribe(11, None, None, tx2).unwrap();
        hub.notify_closed(recorder.next_seq());
        let closed = rx2.try_recv().unwrap();
        assert!(matches!(closed, OutboundEvent::CloseWith(ref s) if s.contains("Trace.closed")));
        assert!(hub.is_empty());
    }

    #[test]
    fn server_multiplexes_subscribe_events_unsubscribe_and_enforces_max_connections() {
        let dir = folder("sub-live");
        let path = dir.join("session.json");
        let server = Server::start(path.clone(), "SubApp", |req| {
            if req.method == "Trace.subscribe" {
                Reply::ok(req.id, json!({"subscribed": true, "next_seq": 1}))
            } else if req.method == "Trace.unsubscribe" {
                Reply::ok(req.id, json!({"unsubscribed": true}))
            } else {
                Reply::ok(req.id, json!({}))
            }
        })
        .unwrap();
        let session = session(&path);
        let token = session["token"].as_str().unwrap().to_string();

        // Connect and subscribe; verify reply, then unsubscribe.
        let mut stream = connect(&session);
        let mut reader = BufReader::new(stream.try_clone().unwrap());
        let sub_req = json!({"v":1,"id":1,"method":"Trace.subscribe","token":token}).to_string();
        let rep = call(&mut stream, &mut reader, &sub_req);
        assert_eq!(rep["ok"], true);
        assert_eq!(rep["result"]["subscribed"], true);

        let unsub_req =
            json!({"v":1,"id":2,"method":"Trace.unsubscribe","token":token}).to_string();
        let rep2 = call(&mut stream, &mut reader, &unsub_req);
        assert_eq!(rep2["ok"], true);
        assert_eq!(rep2["result"]["unsubscribed"], true);

        // Also test `drain_events` directly over a loopback pair for Line, CloseWith, and slow_consumer.
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let mut client = TcpStream::connect(addr).unwrap();
        let (mut srv_sock, _) = listener.accept().unwrap();
        let (tx, rx) = mpsc::sync_channel(4);
        tx.send(OutboundEvent::Line("{\"event\":\"Trace.record\"}\n".into()))
            .unwrap();
        tx.send(OutboundEvent::CloseWith(
            "{\"event\":\"Trace.closed\"}\n".into(),
        ))
        .unwrap();
        let mut rx_opt = Some(rx);
        assert!(!drain_events(&mut srv_sock, &mut rx_opt, &None));
        let mut buf = String::new();
        let _ = client.read_to_string(&mut buf);
        assert!(buf.contains("Trace.record") && buf.contains("Trace.closed"));

        let listener2 = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr2 = listener2.local_addr().unwrap();
        let mut client2 = TcpStream::connect(addr2).unwrap();
        let (mut srv_sock2, _) = listener2.accept().unwrap();
        let slow = Some(Arc::new(AtomicBool::new(true)));
        let mut none_rx = None;
        assert!(!drain_events(&mut srv_sock2, &mut none_rx, &slow));
        let mut buf2 = String::new();
        let _ = client2.read_to_string(&mut buf2);
        assert!(buf2.contains("slow_consumer"));

        // Hold MAX_CONNECTIONS open and verify the next connection is refused with NotReady.
        let mut held = vec![stream];
        while held.len() < MAX_CONNECTIONS {
            held.push(connect(&session));
        }
        let extra = connect(&session);
        let mut extra_reader = BufReader::new(extra.try_clone().unwrap());
        let mut line = String::new();
        extra_reader.read_line(&mut line).unwrap();
        let refused: Value = serde_json::from_str(&line).unwrap();
        assert_eq!(refused["error"]["code"], "not_ready");

        drop(held);
        drop(server);
        let _ = std::fs::remove_dir_all(dir);
    }
}
