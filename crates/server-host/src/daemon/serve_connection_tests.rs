// codechi:test rit
#![cfg(unix)]

use super::serve_connection;
use crate::engine::Engine;
use ::server_core::projects::open_fake_project;
use ::server_core::projects::OpenProjects;
use ::server_core::protocol::ToolRegistry;
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::sync::Arc;

// A hang guard, not a timing budget: loaded machines can delay the server and its git calls.
const HANG_GUARD: std::time::Duration = std::time::Duration::from_secs(60);

fn finish(served: std::thread::JoinHandle<std::io::Result<()>>) {
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || { tx.send(served.join().unwrap()).unwrap(); });
    rx.recv_timeout(HANG_GUARD).unwrap().unwrap();
}

fn start() -> (
    UnixStream,
    BufReader<UnixStream>,
    std::thread::JoinHandle<std::io::Result<()>>,
) {
    let (client, server) = UnixStream::pair().unwrap();
    client.set_read_timeout(Some(HANG_GUARD)).unwrap();
    let engine = Arc::new(Engine::new(
        ToolRegistry::new(),
        OpenProjects::new(open_fake_project(), None),
    ));
    let served = std::thread::spawn(move || {
        serve_connection(server, engine, "{\"hello\":1}", None, &|_| {})
    });
    let reader = BufReader::new(client.try_clone().unwrap());
    (client, reader, served)
}

fn line(reader: &mut BufReader<UnixStream>) -> String {
    let mut text = String::new();
    reader.read_line(&mut text).unwrap();
    text
}

struct BlockingTool {
    entered: std::sync::mpsc::Sender<()>,
    release: std::sync::Mutex<std::sync::mpsc::Receiver<()>>,
}

impl ::server_core::protocol::Tool for BlockingTool {
    fn name(&self) -> &str { "explore" }
    fn definition(&self) -> Value { json!({"name": "explore", "inputSchema": {"type": "object"}}) }
    fn call(&self, _: &::server_core::protocol::ToolCall) -> Result<::server_core::protocol::ToolResult, String> {
        self.entered.send(()).unwrap();
        self.release.lock().unwrap().recv_timeout(HANG_GUARD).unwrap();
        Ok(::server_core::protocol::ToolResult::text("done"))
    }
}

#[test]
fn reply_does_not_advance_last_call() {
    let (entered, called) = std::sync::mpsc::channel();
    let (release, proceed) = std::sync::mpsc::channel();
    let mut registry = ToolRegistry::new();
    registry.register(Box::new(BlockingTool { entered, release: std::sync::Mutex::new(proceed) }));
    let engine = Arc::new(Engine::new(registry, OpenProjects::new(open_fake_project(), None)));
    let last = engine.last_call.clone();
    let (mut client, server) = UnixStream::pair().unwrap();
    client.set_read_timeout(Some(HANG_GUARD)).unwrap();
    let (finished, done) = std::sync::mpsc::channel();
    std::thread::spawn(move || { finished.send(serve_connection(server, engine, "{\"hello\":1}", None, &|_| {})).unwrap(); });
    let mut reader = BufReader::new(client.try_clone().unwrap());
    line(&mut reader);
    let root = env!("CARGO_MANIFEST_DIR");
    writeln!(client, "{}", json!({"ccting_client": 1, "pid": 1, "launchDir": root})).unwrap();
    writeln!(client, "{}", json!({"jsonrpc": "2.0", "id": 9, "method": "tools/call", "params": {"name": "explore", "arguments": {"projectPath": root}}})).unwrap();
    called.recv_timeout(HANG_GUARD).unwrap();
    let marker = crate::maintenance::wall_clock_ms() + 1;
    last.touch(marker);
    let deadline = std::time::Instant::now() + HANG_GUARD;
    while crate::maintenance::wall_clock_ms() <= marker && std::time::Instant::now() < deadline { std::thread::yield_now(); }
    assert!(crate::maintenance::wall_clock_ms() > marker);
    release.send(()).unwrap();
    let reply: Value = serde_json::from_str(&line(&mut reader)).unwrap();
    assert_eq!(reply["id"], json!(9));
    let after = last.at();
    client.shutdown(std::net::Shutdown::Write).unwrap();
    done.recv_timeout(HANG_GUARD).unwrap().unwrap();
    assert_eq!(after, marker, "a reply is not client activity");
}

#[test]
fn client_disconnect_during_call_ends_connection_and_reader() {
    let (entered, called) = std::sync::mpsc::channel();
    let (release, proceed) = std::sync::mpsc::channel();
    let mut registry = ToolRegistry::new();
    registry.register(Box::new(BlockingTool { entered, release: std::sync::Mutex::new(proceed) }));
    let engine = Arc::new(Engine::new(registry, OpenProjects::new(open_fake_project(), None)));
    let (mut client, server) = UnixStream::pair().unwrap();
    client.set_read_timeout(Some(HANG_GUARD)).unwrap();
    let (finished, done) = std::sync::mpsc::channel();
    std::thread::spawn(move || { finished.send(serve_connection(server, engine, "{\"hello\":1}", None, &|_| {})).unwrap(); });
    let mut reader = BufReader::new(client.try_clone().unwrap());
    assert_eq!(line(&mut reader), "{\"hello\":1}\n");
    let root = env!("CARGO_MANIFEST_DIR");
    writeln!(client, "{}", json!({"ccting_client": 1, "pid": 1, "launchDir": root})).unwrap();
    writeln!(client, "{}", json!({"jsonrpc": "2.0", "id": 9, "method": "tools/call", "params": {"name": "explore", "arguments": {"projectPath": root}}})).unwrap();
    called.recv_timeout(HANG_GUARD).unwrap();
    drop(reader);
    drop(client);
    release.send(()).unwrap();
    // Returning at all is the point: serve_connection joins the reader before it returns. Whether the late reply's
    // write fails or the session first reads the closed input depends on timing, so the result is not asserted.
    let _ = done.recv_timeout(HANG_GUARD).expect("serve_connection returned after the client left");
}

#[test]
fn silent_connection_closes_without_updating_last_call() {
    let engine = Arc::new(Engine::new(ToolRegistry::new(), OpenProjects::new(open_fake_project(), None)));
    let last = engine.last_call.clone();
    let before = last.at();
    let deadline = std::time::Instant::now() + HANG_GUARD;
    while crate::maintenance::wall_clock_ms() <= before && std::time::Instant::now() < deadline {
        std::thread::yield_now();
    }
    assert!(crate::maintenance::wall_clock_ms() > before);
    let (client, server) = UnixStream::pair().unwrap();
    client.set_read_timeout(Some(HANG_GUARD)).unwrap();
    let served = std::thread::spawn(move || serve_connection(server, engine, "{\"hello\":1}", None, &|_| {}));
    let mut reader = BufReader::new(client.try_clone().unwrap());
    assert_eq!(line(&mut reader), "{\"hello\":1}\n");
    client.shutdown(std::net::Shutdown::Write).unwrap();
    finish(served);
    assert_eq!(last.at(), before, "a silent connection is not client activity");
}

#[test]
fn client_hello_alone_updates_last_call_before_any_request() {
    let mut engine = Engine::new(ToolRegistry::new(), OpenProjects::new(open_fake_project(), None));
    engine.last_call = Arc::new(crate::maintenance::LastCall::new(0));
    let last = engine.last_call.clone();
    let before_connect = u64::try_from(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis()).unwrap();
    let (mut client, server) = UnixStream::pair().unwrap();
    client.set_read_timeout(Some(HANG_GUARD)).unwrap();
    let served = std::thread::spawn(move || serve_connection(server, Arc::new(engine), "{\"hello\":1}", None, &|_| {}));
    let mut reader = BufReader::new(client.try_clone().unwrap());
    assert_eq!(line(&mut reader), "{\"hello\":1}\n");
    writeln!(client, "{}", json!({"ccting_client": 1, "pid": 1})).unwrap();
    client.shutdown(std::net::Shutdown::Write).unwrap();
    finish(served);
    assert!(last.at() >= before_connect, "hello was not stamped: {} < {before_connect}", last.at());
}

#[test]
fn request_line_updates_the_shared_last_call() {
    let (mut client, server) = UnixStream::pair().unwrap();
    client.set_read_timeout(Some(HANG_GUARD)).unwrap();
    let engine = Arc::new(Engine::new(ToolRegistry::new(), OpenProjects::new(open_fake_project(), None)));
    let last = engine.last_call.clone();
    let initial = last.at();
    let served = std::thread::spawn(move || serve_connection(server, engine, "{\"hello\":1}", None, &|_| {}));
    let mut reader = BufReader::new(client.try_clone().unwrap());
    line(&mut reader);
    let before_send = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as u64;
    writeln!(client, "{}", json!({"jsonrpc": "2.0", "id": 8, "method": "ping"})).unwrap();
    let reply: Value = serde_json::from_str(&line(&mut reader)).unwrap();
    assert_eq!(reply["id"], json!(8));
    assert!(last.at() >= initial);
    assert!(last.at() >= before_send);
    client.shutdown(std::net::Shutdown::Write).unwrap();
    finish(served);
}

#[test]
fn an_mcp_hello_queues_its_registered_folder_and_a_control_hello_does_not() {
    use crate::engine::engine_ensure_start_tests::Probe;
    use crate::engine::engine_registered_overlay_open_tests::overlay;
    for (case, control) in [("mcp", false), ("control", true)] {
        let temp = ::shared::test_repo::TempDir::new(case);
        let root = temp.path.canonicalize().unwrap().join("root");
        std::fs::create_dir_all(&root).unwrap();
        let state = temp.path.join("state");
        overlay(&state, &root, &temp.path.join("base"), None, None);
        let probe = Probe::new(Some(state));
        let engine = probe.engine.clone();
        let (mut client, server) = UnixStream::pair().unwrap();
        client.set_read_timeout(Some(HANG_GUARD)).unwrap();
        let served = std::thread::spawn(move || serve_connection(server, engine, "{\"hello\":1}", None, &|_| {}));
        let mut reader = BufReader::new(client.try_clone().unwrap());
        line(&mut reader);
        let hello = match control {
            true => json!({"ccting_client": 1, "pid": 1, "control": 1}),
            false => json!({"ccting_client": 1, "pid": 1, "launchDir": root}),
        };
        writeln!(client, "{hello}").unwrap();
        writeln!(client, "{}", json!({"jsonrpc": "2.0", "id": 1, "method": "ping"})).unwrap();
        assert_eq!(serde_json::from_str::<Value>(&line(&mut reader)).unwrap()["id"], json!(1), "{case}");
        match control {
            true => probe.idle(),
            false => probe.expect(&root, &root, None),
        }
        client.shutdown(std::net::Shutdown::Write).unwrap();
        finish(served);
    }
}

#[test]
fn sends_the_hello_first_then_serves_after_a_client_hello() {
    let (mut client, mut reader, served) = start();
    assert_eq!(line(&mut reader), "{\"hello\":1}\n");
    writeln!(client, "{}", json!({"ccting_client": 1, "pid": 1})).unwrap();
    writeln!(
        client,
        "{}",
        json!({"jsonrpc": "2.0", "id": 7, "method": "ping"})
    )
    .unwrap();
    let reply: Value = serde_json::from_str(&line(&mut reader)).unwrap();
    assert_eq!(reply, json!({"jsonrpc": "2.0", "id": 7, "result": {}}));
    client.shutdown(std::net::Shutdown::Write).unwrap();
    finish(served);
}

#[test]
fn a_client_without_a_hello_has_its_first_message_answered() {
    let (mut client, mut reader, served) = start();
    line(&mut reader);
    writeln!(
        client,
        "{}",
        json!({"jsonrpc": "2.0", "id": 8, "method": "ping"})
    )
    .unwrap();
    let reply: Value = serde_json::from_str(&line(&mut reader)).unwrap();
    assert_eq!(reply["id"], json!(8));
    client.shutdown(std::net::Shutdown::Write).unwrap();
    finish(served);
}
