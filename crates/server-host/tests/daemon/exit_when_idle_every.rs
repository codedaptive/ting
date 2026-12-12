use ::server_core::projects::{open_fake_project, OpenProjects};
use ::server_core::protocol::ToolRegistry;
use ::server_host::daemon::{Daemon, ServerPaths};
use ::server_host::engine::Engine;
use ::server_host::http::{find_header, read_http_response};
use ::server_host::local_ipc::LocalStream;
use ::shared::test_repo::TempDir;
use std::io::{BufReader, Read, Write};
use std::net::TcpStream;
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant};

const GUARD: Duration = Duration::from_secs(5);

fn start(label: &str) -> (TempDir, Daemon) {
    let tmp = TempDir::new(label);
    let paths = ServerPaths::for_state_dir(&tmp.path).unwrap();
    let engine = Engine::new(ToolRegistry::new(), OpenProjects::new(open_fake_project(), None));
    let daemon = Daemon::start(&paths, engine, "1", None).unwrap();
    (tmp, daemon)
}

fn open_http_session(daemon: &Daemon) -> String {
    let port = daemon.http_port.unwrap();
    let mut stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
    stream.set_read_timeout(Some(GUARD)).unwrap();
    stream.set_write_timeout(Some(GUARD)).unwrap();
    let body = r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"test","version":"0"}}}"#;
    write!(stream, "POST /mcp HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()).unwrap();
    let mut reader = BufReader::new(stream);
    let response = read_http_response(&mut reader).unwrap();
    assert_eq!(response.status, 200);
    let session_id = find_header(&response.headers, "Mcp-Session-Id").unwrap().to_owned();
    assert!(!session_id.is_empty());
    let mut remaining = Vec::new();
    reader.read_to_end(&mut remaining).unwrap();
    assert!(remaining.is_empty());
    session_id
}

fn delete_http_session(daemon: &Daemon, session_id: &str) {
    let port = daemon.http_port.unwrap();
    let mut stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
    stream.set_read_timeout(Some(GUARD)).unwrap();
    stream.set_write_timeout(Some(GUARD)).unwrap();
    write!(stream, "DELETE /mcp HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nMcp-Session-Id: {session_id}\r\nConnection: close\r\n\r\n").unwrap();
    let mut reader = BufReader::new(stream);
    let response = read_http_response(&mut reader).unwrap();
    assert_eq!(response.status, 200);
    let mut remaining = Vec::new();
    reader.read_to_end(&mut remaining).unwrap();
    assert!(remaining.is_empty());
}

fn wait_for_clients(daemon: &Daemon, count: usize) {
    let deadline = Instant::now() + GUARD;
    while daemon.client_count() != count && Instant::now() < deadline {
        std::thread::yield_now();
    }
    assert_eq!(daemon.client_count(), count);
}

#[test]
fn zit_exit_when_idle_every_records_each_reason() {
    let _measurements = ::repo_state::measurement_test_lock();
    let mut failed = Vec::new();
    for (label, seconds, standing, empty, remove, expected) in [
        ("idle", 601, false, true, false, Some("idle")),
        ("early", 599, false, true, false, None),
        ("standing", 601, true, true, false, None),
        ("busy", 601, false, false, false, None),
        ("gone", 0, true, false, true, Some("state dir gone")),
        ("http session", 601, false, true, false, None),
        ("command between samples", 600, false, true, false, None),
        ("http session between samples", 600, false, true, false, None),
    ] {
        let outcome = std::panic::catch_unwind(|| {
            let (tmp, daemon) = start(label);
            let clock = Arc::new(Mutex::new(Instant::now()));
            let initial = *clock.lock().unwrap();
            let reader = clock.clone();
            let (advance, tick) = mpsc::channel();
            let (entered, ready) = mpsc::channel();
            daemon.exit_when_idle_every(
                move || {
                    entered.send(()).unwrap();
                    tick.recv_timeout(GUARD).unwrap();
                },
                move || *reader.lock().unwrap(),
                standing,
                move || empty,
            );
            ready.recv_timeout(GUARD).unwrap();
            if label == "http session" {
                open_http_session(&daemon);
            }
            if label == "command between samples" {
                advance.send(()).unwrap();
                ready.recv_timeout(GUARD).unwrap();
                *clock.lock().unwrap() = initial + Duration::from_secs(590);
                let client = LocalStream::connect(&daemon.socket_path).unwrap();
                wait_for_clients(&daemon, 1);
                *clock.lock().unwrap() = initial + Duration::from_secs(591);
                drop(client);
                wait_for_clients(&daemon, 0);
            }
            if label == "http session between samples" {
                advance.send(()).unwrap();
                ready.recv_timeout(GUARD).unwrap();
                *clock.lock().unwrap() = initial + Duration::from_secs(590);
                let session_id = open_http_session(&daemon);
                *clock.lock().unwrap() = initial + Duration::from_secs(591);
                delete_http_session(&daemon, &session_id);
            }
            *clock.lock().unwrap() = initial + Duration::from_secs(seconds);
            if remove {
                std::fs::remove_dir_all(&tmp.path).unwrap();
            }
            advance.send(()).unwrap();
            let pass = ready.recv_timeout(GUARD);
            let reason = daemon.idle_exit();
            let later = if (label == "command between samples" || label == "http session between samples") && pass.is_ok() {
                *clock.lock().unwrap() = initial + Duration::from_secs(1201);
                advance.send(()).unwrap();
                let next = ready.recv_timeout(GUARD);
                Some((next, daemon.idle_exit()))
            } else {
                None
            };
            daemon.stop();
            if later.as_ref().map_or(pass.is_ok(), |(next, _)| next.is_ok()) {
                advance.send(()).unwrap();
            }
            assert_ne!(pass, Err(mpsc::RecvTimeoutError::Timeout), "{label}");
            assert_eq!(reason, expected, "{label}");
            if label == "command between samples" || label == "http session between samples" {
                let (next, reason) = later.unwrap();
                assert_ne!(next, Err(mpsc::RecvTimeoutError::Timeout), "{label}");
                assert_eq!(reason, Some("idle"), "{label} at 1201 seconds");
            }
        });
        if outcome.is_err() {
            failed.push(label);
        } else {
            eprintln!("{label}: passed");
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
