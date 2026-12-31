// codechi:test zit
use super::barrier_tool::BarrierTool;
use super::fixture::{init_repo, TempDir};
use serde_json::{json, Value};
use server_core::anchor::resolve_repo_anchor;
use server_core::projects::{open_fake_project, OpenProjects};
use server_core::protocol::ToolRegistry;
use server_host::engine::Engine;
use server_host::http::{serve_http_connection, HttpSessions, HttpShared};
use server_host::protocol::Session;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

fn registry() -> ToolRegistry {
    let mut registry = ToolRegistry::new();
    registry.register(Box::new(BarrierTool::new()));
    registry
}

fn engine() -> Arc<Engine> {
    Arc::new(Engine::new(registry(), OpenProjects::new(open_fake_project(), None)))
}

fn initialize() -> Value {
    json!({"jsonrpc":"2.0", "id":0, "method":"initialize", "params":{"protocolVersion":"2025-11-25", "capabilities":{}, "clientInfo":{"name":"test", "version":"0"}}})
}

fn call(id: u64, repo: &Path) -> Value {
    json!({"jsonrpc":"2.0", "id":id, "method":"tools/call", "params":{"name":"probe", "arguments":{"projectPath":repo}}})
}

fn read_json(reader: &mut impl BufRead) -> Value {
    let mut line = String::new();
    reader.read_line(&mut line).unwrap();
    serde_json::from_str(&line).unwrap()
}

fn assert_met(mut replies: Vec<Value>) {
    replies.sort_by_key(|reply| reply["id"].as_u64().unwrap());
    for (reply, id) in replies.iter().zip([1, 2]) {
        assert_eq!(reply["id"], id, "{reply}");
        assert_eq!(reply["result"]["content"][0]["text"], "met", "{reply}");
        assert_eq!(reply["result"]["isError"], Value::Null, "{reply}");
    }
}

#[test]
fn zit_pipe_requests_in_one_session_run_side_by_side() {
    let tmp = TempDir::new("side-by-side-pipe");
    let repo = init_repo(&tmp.path.join("repo"));
    let mut client = super::Client::start(Session::new(Some(resolve_repo_anchor(&repo)), &[], registry()));
    client.request(0, "initialize", initialize()["params"].clone());
    let writer = client.to_server.as_mut().unwrap();
    writeln!(writer, "{}", call(1, &repo)).unwrap();
    writeln!(writer, "{}", call(2, &repo)).unwrap();
    let replies = vec![read_json(&mut client.from_server), read_json(&mut client.from_server)];
    client.close();
    assert_met(replies);
}

#[cfg(unix)]
#[test]
fn zit_socket_requests_in_one_session_run_side_by_side() {
    use std::os::unix::net::UnixStream;
    let tmp = TempDir::new("side-by-side-socket");
    let repo = init_repo(&tmp.path.join("repo"));
    let (mut writer, server_stream) = UnixStream::pair().unwrap();
    let server = std::thread::spawn(move || server_host::daemon::serve_connection(server_stream, engine(), "{}", None, &|_| {}));
    writer.set_read_timeout(Some(Duration::from_secs(90))).unwrap();
    let mut reader = BufReader::new(writer.try_clone().unwrap());
    read_json(&mut reader);
    writeln!(writer, "{}", json!({"ccting_client":1, "pid":std::process::id(), "launchDir":repo, "tools":"probe"})).unwrap();
    writeln!(writer, "{}", initialize()).unwrap();
    read_json(&mut reader);
    writeln!(writer, "{}", call(1, &repo)).unwrap();
    writeln!(writer, "{}", call(2, &repo)).unwrap();
    let replies = vec![read_json(&mut reader), read_json(&mut reader)];
    drop(reader);
    drop(writer);
    server.join().unwrap().unwrap();
    assert_met(replies);
}

fn http(port: u16, headers: &[(&str, &str)], body: &Value) -> (Vec<(String, String)>, Value) {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
    stream.set_read_timeout(Some(Duration::from_secs(90))).unwrap();
    let body = body.to_string();
    write!(stream, "POST /mcp HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n", body.len()).unwrap();
    for (name, value) in headers { write!(stream, "{name}: {value}\r\n").unwrap(); }
    write!(stream, "\r\n{body}").unwrap();
    let mut reader = BufReader::new(stream);
    let mut line = String::new();
    reader.read_line(&mut line).unwrap();
    assert!(line.contains(" 200 "), "{line}");
    let mut response_headers = Vec::new();
    loop {
        line.clear();
        reader.read_line(&mut line).unwrap();
        if line == "\r\n" { break; }
        let (name, value) = line.split_once(':').unwrap();
        response_headers.push((name.to_ascii_lowercase(), value.trim().to_string()));
    }
    let length: usize = response_headers.iter().find(|(name, _)| name == "content-length").unwrap().1.parse().unwrap();
    let mut bytes = vec![0; length];
    reader.read_exact(&mut bytes).unwrap();
    (response_headers, serde_json::from_slice(&bytes).unwrap())
}

#[test]
fn zit_http_requests_in_one_session_run_side_by_side() {
    let tmp = TempDir::new("side-by-side-http");
    let repo = init_repo(&tmp.path.join("repo"));
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let port = listener.local_addr().unwrap().port();
    let shared = Arc::new(HttpShared {
        engine: engine(),
        process_tools: None,
        sessions: HttpSessions::default(),
        server_pid: std::process::id(),
    });
    let server = std::thread::spawn(move || {
        let mut connections = Vec::new();
        for _ in 0..3 {
            let (stream, _) = listener.accept().unwrap();
            let shared = shared.clone();
            connections.push(std::thread::spawn(move || serve_http_connection(stream, &shared).unwrap()));
        }
        for connection in connections { connection.join().unwrap(); }
    });
    let (headers, _) = http(port, &[("Ccting-Launch-Dir", repo.to_str().unwrap()), ("Ccting-Tools", "probe")], &initialize());
    let session = headers.iter().find(|(name, _)| name == "mcp-session-id").unwrap().1.clone();
    let threads: Vec<_> = [1, 2].into_iter().map(|id| {
        let session = session.clone();
        let repo = repo.clone();
        std::thread::spawn(move || http(port, &[("Mcp-Session-Id", &session)], &call(id, &repo)).1)
    }).collect();
    let replies = threads.into_iter().map(|thread| thread.join().unwrap()).collect();
    server.join().unwrap();
    assert_met(replies);
}
