use crate::{HostError, UserEvent};
use jet_bridge_protocol::{AuthenticatedRequest, NativeSession, Response, VERSION};
use std::{
    fs::OpenOptions,
    io::{Read, Write},
    net::{TcpListener, TcpStream},
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc, Arc,
    },
    thread::JoinHandle,
    time::{Duration, Instant},
};
use winit::event_loop::EventLoopProxy;

pub(crate) struct Bridge {
    path: PathBuf,
    token: String,
    stop: Arc<AtomicBool>,
    worker: Option<JoinHandle<()>>,
}
impl Bridge {
    pub(crate) fn install(
        proxy: EventLoopProxy<UserEvent>,
        application: &str,
    ) -> Result<Option<Self>, HostError> {
        let Some(path) = std::env::var_os("SURFACE_BRIDGE_SESSION").map(PathBuf::from) else {
            return Ok(None);
        };
        Self::start(path, proxy, application)
            .map(Some)
            .map_err(|error| HostError(format!("native bridge: {error}")))
    }
    fn start(
        path: PathBuf,
        proxy: EventLoopProxy<UserEvent>,
        application: &str,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        Self::start_with(path, application, move |request| {
            let id = request.id;
            let (sender, receiver) = mpsc::sync_channel(1);
            if proxy
                .send_event(UserEvent::Bridge {
                    request,
                    reply: super::Reply::Native(sender),
                })
                .is_err()
            {
                return Response::error(id, "host_closed", "the application event loop closed");
            }
            receiver
                .recv_timeout(Duration::from_secs(5))
                .unwrap_or_else(|_| {
                    Response::error(
                        id,
                        "host_timeout",
                        "the application did not reply; a submitted action may already have run",
                    )
                })
        })
    }

    fn start_with<D>(
        path: PathBuf,
        application: &str,
        dispatch: D,
    ) -> Result<Self, Box<dyn std::error::Error>>
    where
        D: Fn(jet_bridge_protocol::Request) -> Response + Send + 'static,
    {
        let listener = TcpListener::bind("127.0.0.1:0")?;
        listener.set_nonblocking(true)?;
        let mut random = [0u8; 32];
        getrandom::fill(&mut random).map_err(|error| format!("session token: {error}"))?;
        let token: String = random.iter().map(|byte| format!("{byte:02x}")).collect();
        let session = NativeSession {
            version: VERSION,
            endpoint: listener.local_addr()?.to_string(),
            token: token.clone(),
            pid: std::process::id(),
            application: application.into(),
        };
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let mut file = options.open(&path)?;
        let stop = Arc::new(AtomicBool::new(false));
        let mut bridge = Self {
            path,
            token: token.clone(),
            stop: stop.clone(),
            worker: None,
        };
        serde_json::to_writer(&mut file, &session)?;
        file.flush()?;
        bridge.worker = Some(
            std::thread::Builder::new()
                .name("surface-bridge".into())
                .spawn(move || {
                    while !stop.load(Ordering::Acquire) {
                        match listener.accept() {
                            Ok((mut stream, _)) => {
                                // Accepted sockets can inherit O_NONBLOCK on macOS.
                                // Only the listener polls. A snapshot can span many
                                // socket buffers, so allow bounded waits for the reader.
                                if stream.set_nonblocking(false).is_err()
                                    || stream
                                        .set_write_timeout(Some(Duration::from_millis(500)))
                                        .is_err()
                                {
                                    continue;
                                }
                                let response = receive(&mut stream, &stop)
                                    .and_then(|bytes| {
                                        let request: AuthenticatedRequest =
                                            serde_json::from_slice(&bytes)
                                                .map_err(|_| "invalid request")?;
                                        let id = request.request.id;
                                        if request.token != token {
                                            return Ok(Response::error(
                                                id,
                                                "unauthorized",
                                                "invalid application session",
                                            ));
                                        }
                                        Ok(dispatch(request.request))
                                    })
                                    .unwrap_or_else(|message| {
                                        Response::error(0, "invalid_request", message)
                                    });
                                if let Ok(mut bytes) = serde_json::to_vec(&response) {
                                    bytes.push(b'\n');
                                    if let Err(error) = stream.write_all(&bytes) {
                                        log::debug!("native bridge reply failed: {error}");
                                    }
                                }
                            }
                            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                                std::thread::sleep(Duration::from_millis(20))
                            }
                            Err(_) => break,
                        }
                    }
                })?,
        );
        Ok(bridge)
    }
}
fn receive(stream: &mut TcpStream, stop: &AtomicBool) -> Result<Vec<u8>, &'static str> {
    stream
        .set_read_timeout(Some(Duration::from_millis(200)))
        .map_err(|_| "cannot read application request")?;
    let deadline = Instant::now() + Duration::from_secs(3);
    let mut bytes = Vec::new();
    let mut chunk = [0u8; 4096];
    while Instant::now() < deadline && !stop.load(Ordering::Acquire) {
        match stream.read(&mut chunk) {
            Ok(0) => return Err("incomplete request"),
            Ok(count) => {
                bytes.extend_from_slice(&chunk[..count]);
                if bytes.len() > 1024 * 1024 {
                    return Err("request exceeds 1 MiB");
                }
                if let Some(end) = bytes.iter().position(|byte| *byte == b'\n') {
                    bytes.truncate(end);
                    return Ok(bytes);
                }
            }
            Err(error)
                if matches!(
                    error.kind(),
                    std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                ) => {}
            Err(_) => return Err("cannot read application request"),
        }
    }
    Err("request timed out")
}
impl Drop for Bridge {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
        let owned = std::fs::read(&self.path)
            .ok()
            .and_then(|bytes| serde_json::from_slice::<NativeSession>(&bytes).ok())
            .is_some_and(|session| {
                session.token == self.token && session.pid == std::process::id()
            });
        if owned {
            let _ = std::fs::remove_file(&self.path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader};

    fn roundtrip(endpoint: &str, payload: &[u8]) -> serde_json::Value {
        let mut stream = TcpStream::connect(endpoint).unwrap();
        stream.write_all(payload).unwrap();
        stream.flush().unwrap();
        let mut reader = BufReader::new(stream);
        let mut line = String::new();
        reader.read_line(&mut line).unwrap();
        serde_json::from_str(&line).unwrap()
    }

    #[test]
    fn large_snapshot_reaches_a_slow_reader_as_one_complete_line() {
        // Larger than a typical socket buffer, below the client's 8 MiB limit.
        const SIZE: usize = 3 * 1024 * 1024;
        let path = std::env::temp_dir().join(format!(
            "surface-bridge-large-{}-{}.json",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let (ready, dispatched) = mpsc::channel();
        let bridge = Bridge::start_with(path.clone(), "LargeSnapshot", move |request| {
            let response = Response::ok(request.id, serde_json::Value::String("x".repeat(SIZE)));
            ready.send(()).unwrap();
            response
        })
        .unwrap();
        let session: NativeSession =
            serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        let mut stream = TcpStream::connect(&session.endpoint).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(5)))
            .unwrap();
        let request = AuthenticatedRequest {
            token: session.token,
            request: jet_bridge_protocol::Request {
                version: VERSION,
                id: 9,
                command: jet_bridge_protocol::Command::Snapshot,
            },
        };
        writeln!(stream, "{}", serde_json::to_string(&request).unwrap()).unwrap();
        // Let the sender fill its buffer before draining the reply.
        dispatched.recv_timeout(Duration::from_secs(5)).unwrap();
        std::thread::sleep(Duration::from_millis(100));
        let mut line = Vec::new();
        BufReader::new(stream).read_until(b'\n', &mut line).unwrap();
        drop(bridge);
        assert_eq!(line.last(), Some(&b'\n'), "received {} bytes", line.len());
        let reply: serde_json::Value = serde_json::from_slice(&line).unwrap();
        assert_eq!(reply["id"], 9);
        assert_eq!(reply["result"].as_str().unwrap().len(), SIZE);
    }

    #[test]
    fn bridge_authenticates_dispatches_rejects_bad_input_and_cleans_up_session_file() {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("surface-bridge-cov-{nanos}"));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("bridge.json");

        let bridge = Bridge::start_with(path.clone(), "BridgeTest", |req| {
            Response::ok(req.id, serde_json::json!({"echo": req.id}))
        })
        .unwrap();

        let session: NativeSession =
            serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        assert_eq!(session.application, "BridgeTest");
        assert_eq!(session.pid, std::process::id());

        // 1. Authorized request succeeds.
        let ok_req = serde_json::to_string(&AuthenticatedRequest {
            token: session.token.clone(),
            request: jet_bridge_protocol::Request {
                version: VERSION,
                id: 7,
                command: jet_bridge_protocol::Command::Snapshot,
            },
        })
        .unwrap();
        let resp = roundtrip(&session.endpoint, format!("{ok_req}\n").as_bytes());
        assert_eq!(resp["id"], 7);
        assert_eq!(resp["result"]["echo"], 7);
        assert!(resp.get("error").is_none() || resp["error"].is_null());

        // 2. Unauthorized token rejected.
        let bad_tok = serde_json::to_string(&AuthenticatedRequest {
            token: "wrong".into(),
            request: jet_bridge_protocol::Request {
                version: VERSION,
                id: 8,
                command: jet_bridge_protocol::Command::Snapshot,
            },
        })
        .unwrap();
        let resp = roundtrip(&session.endpoint, format!("{bad_tok}\n").as_bytes());
        assert_eq!(
            resp,
            serde_json::to_value(Response::error(
                8,
                "unauthorized",
                "invalid application session"
            ))
            .unwrap()
        );

        // 3. Invalid JSON rejected.
        let resp = roundtrip(&session.endpoint, b"{not json}\n");
        assert_eq!(
            resp,
            serde_json::to_value(Response::error(0, "invalid_request", "invalid request")).unwrap()
        );

        // 4. Incomplete request (EOF without newline).
        {
            let mut stream = TcpStream::connect(&session.endpoint).unwrap();
            stream.write_all(b"partial").unwrap();
            let _ = stream.shutdown(std::net::Shutdown::Write);
            let mut reader = BufReader::new(stream);
            let mut line = String::new();
            reader.read_line(&mut line).unwrap();
            let resp: serde_json::Value = serde_json::from_str(&line).unwrap();
            assert_eq!(
                resp,
                serde_json::to_value(Response::error(0, "invalid_request", "incomplete request"))
                    .unwrap()
            );
        }

        // 5. Over 1 MiB request cap rejected.
        let big = vec![b'x'; 1024 * 1024 + 16];
        let resp = roundtrip(&session.endpoint, &big);
        assert_eq!(
            resp,
            serde_json::to_value(Response::error(
                0,
                "invalid_request",
                "request exceeds 1 MiB"
            ))
            .unwrap()
        );

        // 6. Drop removes owned session file.
        drop(bridge);
        assert!(!path.exists());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
