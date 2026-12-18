//! Additional behavioral coverage tests for `surface-devtools` (Refs #435).
use std::io::{BufRead, BufReader, Cursor, Write};
use std::net::TcpListener;
use std::process::Command as ProcessCommand;
use std::time::Duration;

use serde_json::json;
use surface_devtools::cli::{parse_args, Command};
use surface_devtools::connection::{ClientError, Connection, NativeTcp};
use surface_devtools::mcp::McpServer;
use surface_devtools::session::{Session, SessionError};
use surface_devtools::{run, run_with, EXIT_CLIENT, EXIT_PROTOCOL, EXIT_USAGE};
use surface_devtools_protocol::{ErrorCode, Reply, Request, VERSION};

fn strings(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| (*s).to_string()).collect()
}

struct FakeConn {
    replies: Vec<Result<Reply, ClientError>>,
    events: Vec<Result<Option<String>, ClientError>>,
}

impl FakeConn {
    fn new(replies: Vec<Result<Reply, ClientError>>) -> Self {
        Self {
            replies,
            events: Vec::new(),
        }
    }

    fn with_events(
        replies: Vec<Result<Reply, ClientError>>,
        events: Vec<Result<Option<String>, ClientError>>,
    ) -> Self {
        Self { replies, events }
    }
}

impl Connection for FakeConn {
    fn call(&mut self, _request: &Request) -> Result<Reply, ClientError> {
        if self.replies.is_empty() {
            Ok(Reply::ok(1, json!({})))
        } else {
            self.replies.remove(0)
        }
    }

    fn read_event_line(&mut self, _timeout: Duration) -> Result<Option<String>, ClientError> {
        if self.events.is_empty() {
            Ok(None)
        } else {
            self.events.remove(0)
        }
    }
}

struct DefaultEventConn;
impl Connection for DefaultEventConn {
    fn call(&mut self, request: &Request) -> Result<Reply, ClientError> {
        Ok(Reply::ok(request.id, json!({})))
    }
}

fn write_session_file(endpoint: &str, token: &str) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("session.json");
    let body = json!({
        "protocol": "surface-devtools",
        "version": 1,
        "endpoint": endpoint,
        "token": token,
        "pid": std::process::id(),
        "application": "CovTest"
    });
    std::fs::write(&path, body.to_string()).unwrap();
    dir
}

#[test]
fn cli_parses_ime_events_file_trace_kinds_wait_and_error_branches() {
    // `--` literal separator.
    let parsed = parse_args(&strings(&["--", "capabilities"])).unwrap();
    assert_eq!(
        parsed.command,
        Command::Call {
            method: "Devtools.capabilities".into(),
            params: json!({}),
        }
    );

    // IME preedit and cancel.
    let preedit = parse_args(&strings(&["input", "ime", "preedit", "nihao"])).unwrap();
    assert_eq!(
        preedit.command,
        Command::Call {
            method: "Input.dispatch".into(),
            params: json!({"events": [{"type": "ime", "event": {"type": "preedit", "text": "nihao", "selection": null}}]}),
        }
    );
    let cancel = parse_args(&strings(&["input", "ime", "cancel"])).unwrap();
    assert_eq!(
        cancel.command,
        Command::Call {
            method: "Input.dispatch".into(),
            params: json!({"events": [{"type": "ime", "event": {"type": "cancel"}}]}),
        }
    );

    // `input events <path>`: valid array, non-array, invalid JSON, missing file.
    let dir = tempfile::tempdir().unwrap();
    let valid_path = dir.path().join("events.json");
    std::fs::write(&valid_path, r#"[{"type":"blur"}]"#).unwrap();
    let ev = parse_args(&strings(&["input", "events", valid_path.to_str().unwrap()])).unwrap();
    assert_eq!(
        ev.command,
        Command::Call {
            method: "Input.dispatch".into(),
            params: json!({"events": [{"type": "blur"}]}),
        }
    );

    let obj_path = dir.path().join("obj.json");
    std::fs::write(&obj_path, "{}").unwrap();
    assert!(parse_args(&strings(&["input", "events", obj_path.to_str().unwrap()])).is_err());

    let bad_json = dir.path().join("bad.json");
    std::fs::write(&bad_json, "not-json").unwrap();
    assert!(parse_args(&strings(&["input", "events", bad_json.to_str().unwrap()])).is_err());

    assert!(parse_args(&strings(&["input", "events", "/no/such/file.json"])).is_err());

    // Unused switch (`--extend` on capabilities).
    assert!(parse_args(&strings(&["capabilities", "--extend"])).is_err());

    // `trace read --kind` repeatable flag.
    let read = parse_args(&strings(&[
        "trace", "read", "--limit", "10", "--kind", "Input", "--kind", "Log",
    ]))
    .unwrap();
    assert_eq!(
        read.command,
        Command::Call {
            method: "Trace.read".into(),
            params: json!({"limit": 10, "kinds": ["Input", "Log"]}),
        }
    );

    // `trace follow` with defaults (all None) and with extra flag.
    let follow = parse_args(&strings(&["trace", "follow"])).unwrap();
    assert_eq!(
        follow.command,
        Command::Follow {
            after_seq: None,
            kinds: vec![],
            count: None,
            timeout_ms: None,
        }
    );
    assert!(parse_args(&strings(&["trace", "follow", "--id", "x"])).is_err());

    // `input drag` default steps (8) and bad point.
    let drag = parse_args(&strings(&[
        "input", "drag", "--from", "1,2", "--to", "9,10",
    ]))
    .unwrap();
    if let Command::Call { method, params } = drag.command {
        assert_eq!(method, "Input.dispatch");
        let events = params["events"].as_array().unwrap();
        // PointerDown + 8 moves + PointerUp = 10.
        assert_eq!(events.len(), 10);
    } else {
        panic!("expected Call");
    }
    assert!(parse_args(&strings(&["input", "drag", "--from", "bad", "--to", "1,2"])).is_err());

    // `wait node` unknown state, `wait text --equals --timeout-ms`, duplicate flag.
    assert!(parse_args(&strings(&["wait", "node", "ok", "bogus"])).is_err());
    let wt = parse_args(&strings(&[
        "wait",
        "text",
        "--equals",
        "Done",
        "--timeout-ms",
        "500",
    ]))
    .unwrap();
    assert_eq!(
        wt.command,
        Command::Call {
            method: "Wait.text".into(),
            params: json!({"equals": "Done", "timeout_ms": 500}),
        }
    );
    assert!(parse_args(&strings(&["dom", "query", "--id", "a", "--id", "b"])).is_err());
}

#[test]
fn execute_follow_handles_events_stop_timeout_protocol_error_and_client_error() {
    let dir = write_session_file("127.0.0.1:1", "tok");
    let session_path = dir.path().join("session.json").display().to_string();

    // 1. Receives 2 events + stops on count=2.
    let mut out = Vec::new();
    let mut err = Vec::new();
    let code = run_with(
        &strings(&[
            "--session",
            &session_path,
            "trace",
            "follow",
            "--after-seq",
            "1",
            "--kind",
            "Input",
            "--count",
            "2",
            "--timeout-ms",
            "500",
        ]),
        None,
        &mut Cursor::new(Vec::<u8>::new()),
        &mut out,
        &mut err,
        &mut |_| {
            Ok(Box::new(FakeConn::with_events(
                vec![
                    Ok(Reply::ok(1, json!({"subscribed": true, "next_seq": 2}))),
                    Ok(Reply::ok(2, json!({"unsubscribed": true}))),
                ],
                vec![
                    Ok(Some(String::new())), // empty line skipped
                    Ok(Some(
                        r#"{"event":"Trace.record","seq":2,"params":{}}"#.into(),
                    )),
                    Ok(Some(
                        r#"{"event":"Trace.stopped","seq":3,"params":{}}"#.into(),
                    )),
                ],
            )))
        },
    );
    assert_eq!(code, 0, "stderr: {}", String::from_utf8_lossy(&err));
    let out_str = String::from_utf8(out).unwrap();
    assert!(out_str.contains("Trace.record"));
    assert!(out_str.contains("Trace.stopped"));

    // 2. Timeout branch (Ok(None) until deadline).
    let mut out = Vec::new();
    let mut err = Vec::new();
    let code = run_with(
        &strings(&[
            "--session",
            &session_path,
            "trace",
            "follow",
            "--timeout-ms",
            "10",
        ]),
        None,
        &mut Cursor::new(Vec::<u8>::new()),
        &mut out,
        &mut err,
        &mut |_| {
            Ok(Box::new(FakeConn::with_events(
                vec![Ok(Reply::ok(1, json!({"subscribed": true})))],
                vec![],
            )))
        },
    );
    assert_eq!(code, 0);

    // 3. Protocol error on Trace.subscribe.
    let mut out = Vec::new();
    let mut err = Vec::new();
    let code = run_with(
        &strings(&["--session", &session_path, "trace", "follow"]),
        None,
        &mut Cursor::new(Vec::<u8>::new()),
        &mut out,
        &mut err,
        &mut |_| {
            Ok(Box::new(FakeConn::new(vec![Ok(Reply::error(
                1,
                ErrorCode::NotReady,
                "no trace running",
            ))])))
        },
    );
    assert_eq!(code, EXIT_PROTOCOL);
    assert!(String::from_utf8(err).unwrap().contains("not_ready"));

    // 4. Client I/O error on Trace.subscribe.
    let mut out = Vec::new();
    let mut err = Vec::new();
    let code = run_with(
        &strings(&["--session", &session_path, "trace", "follow"]),
        None,
        &mut Cursor::new(Vec::<u8>::new()),
        &mut out,
        &mut err,
        &mut |_| {
            Ok(Box::new(FakeConn::new(vec![Err(ClientError::Io(
                "broken pipe".into(),
            ))])))
        },
    );
    assert_eq!(code, EXIT_CLIENT);

    // 5. Client I/O error while reading events.
    let mut out = Vec::new();
    let mut err = Vec::new();
    let code = run_with(
        &strings(&["--session", &session_path, "trace", "follow"]),
        None,
        &mut Cursor::new(Vec::<u8>::new()),
        &mut out,
        &mut err,
        &mut |_| {
            Ok(Box::new(FakeConn::with_events(
                vec![Ok(Reply::ok(1, json!({"subscribed": true})))],
                vec![Err(ClientError::Io("reset".into()))],
            )))
        },
    );
    assert_eq!(code, EXIT_CLIENT);

    // Default trait impl `Connection::read_event_line` returns Ok(None).
    let mut def = DefaultEventConn;
    assert_eq!(def.read_event_line(Duration::from_millis(5)).unwrap(), None);
}

#[test]
fn trace_follow_unsubscribes_when_a_poll_ends_at_the_deadline() {
    use std::cell::RefCell;
    use std::rc::Rc;

    struct LastPoll {
        calls: Rc<RefCell<Vec<String>>>,
        blank_line: bool,
        polled: bool,
    }

    impl Connection for LastPoll {
        fn call(&mut self, request: &Request) -> Result<Reply, ClientError> {
            self.calls.borrow_mut().push(request.method.clone());
            Ok(Reply::ok(request.id, json!({})))
        }

        fn read_event_line(&mut self, timeout: Duration) -> Result<Option<String>, ClientError> {
            assert!(!self.polled, "polled again after the deadline");
            self.polled = true;
            // Consume the whole remaining poll budget. A blank line takes the
            // loop back to its deadline check. An idle poll checks it in place.
            std::thread::sleep(timeout + Duration::from_millis(1));
            Ok(self.blank_line.then(String::new))
        }
    }

    let dir = write_session_file("127.0.0.1:1", "tok");
    let path = dir.path().join("session.json").display().to_string();
    for blank_line in [false, true] {
        let calls = Rc::new(RefCell::new(Vec::new()));
        let mut out = Vec::new();
        let mut err = Vec::new();
        let code = run_with(
            &strings(&["trace", "follow", "--timeout-ms", "10"]),
            Some(path.clone()),
            &mut std::io::empty(),
            &mut out,
            &mut err,
            &mut |_| {
                Ok(Box::new(LastPoll {
                    calls: Rc::clone(&calls),
                    blank_line,
                    polled: false,
                }))
            },
        );
        assert_eq!(code, 0);
        assert!(out.is_empty() && err.is_empty());
        assert_eq!(*calls.borrow(), ["Trace.subscribe", "Trace.unsubscribe"]);
    }
}

#[test]
fn native_tcp_covers_read_event_line_id_mismatch_and_truncated_reply() {
    // 1. Live loopback TCP server pushing an event line, then EOF, plus timeout.
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap().to_string();
    let dir = write_session_file(&addr, "secret");
    let session = Session::load(&dir.path().join("session.json")).unwrap();

    let server = std::thread::spawn(move || {
        let (mut sock, _) = listener.accept().unwrap();
        let mut reader = BufReader::new(sock.try_clone().unwrap());
        let mut line = String::new();
        let _ = reader.read_line(&mut line);
        let reply = Reply::ok(1, json!({"subscribed": true}));
        writeln!(sock, "{}", serde_json::to_string(&reply).unwrap()).unwrap();
        writeln!(sock, r#"{{"event":"Trace.record","seq":1,"params":{{}}}}"#).unwrap();
        sock.flush().unwrap();
        std::thread::sleep(Duration::from_millis(60));
    });

    let mut conn = NativeTcp::connect(&session).unwrap();
    let rep = conn
        .call(&Request {
            v: VERSION,
            id: 1,
            method: "Trace.subscribe".into(),
            params: json!({}),
        })
        .unwrap();
    assert!(rep.ok);
    let ev = conn.read_event_line(Duration::from_millis(500)).unwrap();
    assert!(ev.unwrap().contains("Trace.record"));
    // Timeout before server closes, then EOF.
    let none_timeout = conn.read_event_line(Duration::from_millis(10)).unwrap();
    assert!(none_timeout.is_none());
    server.join().unwrap();
    let none_eof = conn.read_event_line(Duration::from_millis(100)).unwrap();
    assert!(none_eof.is_none());

    // 2. Reply id mismatch -> ClientError::Protocol.
    let listener2 = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr2 = listener2.local_addr().unwrap().to_string();
    let dir2 = write_session_file(&addr2, "secret");
    let session2 = Session::load(&dir2.path().join("session.json")).unwrap();
    let srv2 = std::thread::spawn(move || {
        let (mut sock, _) = listener2.accept().unwrap();
        let mut reader = BufReader::new(sock.try_clone().unwrap());
        let mut line = String::new();
        let _ = reader.read_line(&mut line);
        let reply = Reply::ok(999, json!({}));
        writeln!(sock, "{}", serde_json::to_string(&reply).unwrap()).unwrap();
        sock.flush().unwrap();
    });
    let mut conn2 = NativeTcp::connect(&session2).unwrap();
    let err2 = conn2
        .call(&Request {
            v: VERSION,
            id: 1,
            method: "DOM.snapshot".into(),
            params: json!({}),
        })
        .unwrap_err();
    assert!(err2.to_string().contains("does not match"));
    srv2.join().unwrap();

    // 3. Truncated reply without trailing newline -> ClientError::Protocol.
    let listener3 = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr3 = listener3.local_addr().unwrap().to_string();
    let dir3 = write_session_file(&addr3, "secret");
    let session3 = Session::load(&dir3.path().join("session.json")).unwrap();
    let srv3 = std::thread::spawn(move || {
        let (mut sock, _) = listener3.accept().unwrap();
        let mut reader = BufReader::new(sock.try_clone().unwrap());
        let mut line = String::new();
        let _ = reader.read_line(&mut line);
        sock.write_all(br#"{"id":1,"ok":true,"result":{}}"#)
            .unwrap();
        sock.flush().unwrap();
    });
    let mut conn3 = NativeTcp::connect(&session3).unwrap();
    let err3 = conn3
        .call(&Request {
            v: VERSION,
            id: 1,
            method: "DOM.snapshot".into(),
            params: json!({}),
        })
        .unwrap_err();
    assert!(err3.to_string().contains("cut off"));
    srv3.join().unwrap();
}

#[test]
fn run_mcp_and_binary_entrypoint_and_session_errors() {
    // 1. Direct `run(...)` usage error (covers `lib.rs::run`).
    let mut out = Vec::new();
    let mut err = Vec::new();
    let code = run(
        vec![],
        &mut Cursor::new(Vec::<u8>::new()),
        &mut out,
        &mut err,
    );
    assert_eq!(code, EXIT_USAGE);

    // 2. Spawn actual `surface-devtools` binary (covers `src/main.rs`).
    let output = ProcessCommand::new(env!("CARGO_BIN_EXE_surface-devtools"))
        .output()
        .expect("spawn surface-devtools binary");
    assert_eq!(output.status.code(), Some(EXIT_USAGE));

    // 3. `run_with` `Command::Mcp` both Ok and Err.
    let dir = write_session_file("127.0.0.1:1", "tok");
    let session_path = dir.path().join("session.json").display().to_string();
    let mut out = Vec::new();
    let mut err = Vec::new();
    let mcp_in = b"{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"initialize\"}\n".to_vec();
    let code = run_with(
        &strings(&["--session", &session_path, "mcp"]),
        None,
        &mut Cursor::new(mcp_in),
        &mut out,
        &mut err,
        &mut |_| Ok(Box::new(FakeConn::new(vec![]))),
    );
    assert_eq!(code, 0);
    assert!(String::from_utf8(out).unwrap().contains("protocolVersion"));

    // 4. `Session::load` on a directory -> `SessionError::Invalid` Display.
    let err_sess = Session::load(dir.path()).unwrap_err();
    assert!(matches!(err_sess, SessionError::Invalid(_, _)));
    assert!(err_sess.to_string().contains("cannot read"));
}

#[test]
fn mcp_error_branches_and_invalid_screenshot_metadata() {
    let mut server = McpServer::new();
    let mut fake = FakeConn::new(vec![
        Ok(Reply::error(1, ErrorCode::NotReady, "caps not ready")),
        Ok(Reply::ok(
            2,
            json!({
                "version": 1,
                "domains": ["Devtools", "Page"],
                "methods": ["Devtools.capabilities", "Page.screenshot"],
                "limits": {"request_bytes": 1048576, "response_bytes": 16777216, "ring_size": 4096},
                "schemas": ["surface.dom.v1"],
                "application": "Cov"
            }),
        )),
        Err(ClientError::Io("boom".into())),
        Err(ClientError::Io("shot boom".into())),
    ]);

    // Non-object JSON message -> INVALID_REQUEST (-32600).
    let r = server.handle_line(&mut fake, "123").unwrap();
    assert_eq!(r["error"]["code"], -32600);

    // Missing method with id -> INVALID_REQUEST.
    let r = server
        .handle_line(&mut fake, &json!({"jsonrpc":"2.0","id":2}).to_string())
        .unwrap();
    assert_eq!(r["error"]["code"], -32600);

    // `tools/list` when `Devtools.capabilities` returns protocol error -> INTERNAL_ERROR (-32603).
    let r = server
        .handle_line(
            &mut fake,
            &json!({"jsonrpc":"2.0","id":3,"method":"tools/list"}).to_string(),
        )
        .unwrap();
    assert_eq!(r["error"]["code"], -32603);
    assert!(r["error"]["message"]
        .as_str()
        .unwrap()
        .contains("not_ready"));

    // `tools/list` succeeds on second call.
    let r = server
        .handle_line(
            &mut fake,
            &json!({"jsonrpc":"2.0","id":4,"method":"tools/list"}).to_string(),
        )
        .unwrap();
    assert!(r["result"]["tools"].is_array());

    // `tools/call` with non-object arguments -> INVALID_PARAMS (-32602).
    let r = server
        .handle_line(
            &mut fake,
            &json!({"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"devtools_capabilities","arguments":42}}).to_string(),
        )
        .unwrap();
    assert_eq!(r["error"]["code"], -32602);

    // `tools/call` with `arguments: null` and client error -> isError tool result.
    let r = server
        .handle_line(
            &mut fake,
            &json!({"jsonrpc":"2.0","id":6,"method":"tools/call","params":{"name":"devtools_capabilities","arguments":null}}).to_string(),
        )
        .unwrap();
    assert_eq!(r["result"]["isError"], true);

    // `tools/call` `page_screenshot` with client error -> isError tool result.
    let r = server
        .handle_line(
            &mut fake,
            &json!({"jsonrpc":"2.0","id":7,"method":"tools/call","params":{"name":"page_screenshot","arguments":{}}}).to_string(),
        )
        .unwrap();
    assert_eq!(r["result"]["isError"], true);

    // `SaveScreenshot` with invalid metadata (missing width/height) -> EXIT_CLIENT.
    let dir = write_session_file("127.0.0.1:1", "tok");
    let session_path = dir.path().join("session.json").display().to_string();
    let out_png = dir.path().join("bad.png").display().to_string();
    let mut out = Vec::new();
    let mut err = Vec::new();
    let code = run_with(
        &strings(&[
            "--session",
            &session_path,
            "page",
            "screenshot",
            "--out",
            &out_png,
        ]),
        None,
        &mut Cursor::new(Vec::<u8>::new()),
        &mut out,
        &mut err,
        &mut |_| {
            Ok(Box::new(FakeConn::new(vec![Ok(Reply::ok(
                1,
                json!({"format": "png", "width": 0, "height": 1, "scale": 1.0, "data_base64": "AAAA"}),
            ))])))
        },
    );
    assert_eq!(code, EXIT_CLIENT);
    assert!(String::from_utf8(err)
        .unwrap()
        .contains("invalid screenshot metadata"));
}

#[test]
fn cli_rejects_unbounded_traces_and_incomplete_or_oversized_drags() {
    for args in [
        vec!["trace", "follow", "--after-seq", "overflow"],
        vec!["input", "drag", "--to", "0,0"],
        vec![
            "input", "drag", "--from", "1,2", "--to", "9,8", "--steps", "0",
        ],
        vec![
            "input", "drag", "--from", "1,2", "--to", "9,8", "--steps", "255",
        ],
    ] {
        assert!(parse_args(&strings(&args)).is_err(), "{args:?}");
    }
    let invalid = json!({"protocol":"surface-devtools","version":1,"pid":4294967296_u64});
    let error =
        Session::parse(std::path::Path::new("session.json"), &invalid.to_string()).unwrap_err();
    assert!(matches!(error, SessionError::Invalid(_, ref reason) if reason == "no pid"));
}

#[test]
fn native_wait_distinguishes_bad_encoding_bad_json_and_a_host_error_without_an_id() {
    let host_error = Reply::error(0, ErrorCode::InvalidParams, "unknown request");
    for (bytes, expected) in [
        (vec![0xff], "read reply"),
        (b"{bad}".to_vec(), "reply line"),
        (serde_json::to_vec(&host_error).unwrap(), ""),
    ] {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let dir = write_session_file(&listener.local_addr().unwrap().to_string(), "test");
        let session = Session::load(&dir.path().join("session.json")).unwrap();
        let mut client = NativeTcp::connect(&session).unwrap();
        let (mut host, _) = listener.accept().unwrap();
        host.write_all(&bytes).unwrap();
        host.write_all(b"\n").unwrap();
        let result = client.call(&Request {
            v: VERSION,
            id: 41,
            method: "Wait.idle".into(),
            params: json!({"timeout_ms": 0}),
        });
        if expected.is_empty() {
            let reply = result.unwrap();
            assert_eq!(reply.id, 0);
            assert!(!reply.ok);
        } else {
            assert!(result.unwrap_err().to_string().contains(expected));
        }
        host.set_read_timeout(Some(Duration::from_secs(1))).unwrap();
        let mut request = String::new();
        BufReader::new(host).read_line(&mut request).unwrap();
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&request).unwrap()["id"],
            41
        );
        assert!(matches!(
            client.read_event_line(Duration::ZERO),
            Err(ClientError::Io(_))
        ));
    }
}
