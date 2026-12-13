//! The machine server's HTTP transport alongside its Unix-socket transport.

mod ports;
mod sessions;
use {ports::*, sessions::*};

use super::{fake_tool::EchoTool, fixture::{init_repo, TempDir}};
#[cfg(unix)]
use std::os::unix::net::UnixStream;
use serde_json::{json, Value};
use std::{collections::HashMap, io::{BufRead, BufReader, Read, Write}};
use std::{net::{TcpListener, TcpStream, UdpSocket}, path::Path, sync::{atomic::AtomicUsize, Arc}, time::Duration};
use ::server_core_projects::projects::OpenProjects;
use project_fake::open_fake_project;
use server_core_tools::protocol::ToolRegistry;
use tool_protocol::{Tool, ToolCall, ToolResult};
use ::server_host_daemon::daemon::{Daemon, ServerPaths};
use ::server_host_session::engine::Engine;

// Below the default ephemeral ranges, so bind(0) and outgoing connections do not take these ports unless the
// machine's range is changed. Two tests here draw from it, half the range apart, so they never pick the same port;
// the loopback test tries up to 32 ports when another program holds one, and after stop checks only that nothing
// listens there. The port-record test makes one attempt, since the server binds the recorded port or none.
const HTTP_TEST_PORTS: std::ops::Range<u32> = 20000..32768;

struct StatusTool;
impl Tool for StatusTool {
    fn name(&self) -> &str { "status" }
    fn definition(&self) -> Value {
        json!({"name":"status", "description":"Status probe", "inputSchema":{"type":"object", "properties":{"projectPath":{"type":"string"}}}})
    }
    fn call(&self, call: &ToolCall) -> Result<ToolResult, String> {
        Ok(ToolResult::text(json!({"projectPath":call.project_path, "focus":call.focus}).to_string()))
    }
}

struct Server(Daemon);

impl Server {
    fn start(state: &Path) -> Self {
        let mut registry = ToolRegistry::new();
        registry.register(Box::new(EchoTool { calls: Arc::new(AtomicUsize::new(0)) }));
        tool_protocol::contracts::tool(registry.get("explore").unwrap());
        registry.register(Box::new(StatusTool));
        tool_protocol::contracts::tool(registry.get("status").unwrap());
        let engine = Engine::new(registry, OpenProjects::new(open_fake_project(), None));
        let paths = ServerPaths::for_state_dir(&::server_host_daemon::daemon::TING, state).unwrap();
        Self(Daemon::start(&paths, engine, "test", None).unwrap())
    }

    fn port(&self, state: &Path) -> u16 {
        let path = state.join("http-port");
        assert!(path.is_file(), "server must create {}", path.display());
        let port: u16 = std::fs::read_to_string(path).unwrap().trim().parse().unwrap();
        assert_ne!(port, 0);
        port
    }
}

impl Drop for Server {
    fn drop(&mut self) { self.0.stop(); }
}

#[cfg(unix)]
mod socket;
#[cfg(unix)]
use socket::Socket;

struct Response {
    status: u16,
    headers: HashMap<String, String>,
    body: Vec<u8>,
}

impl Response {
    fn json(&self) -> Value { serde_json::from_slice(&self.body).unwrap() }
    fn session(&self) -> &str { self.headers.get("mcp-session-id").unwrap() }
}

fn http(port: u16, method: &str, headers: &[(&str, &str)], body: &str) -> Response {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
    stream.set_read_timeout(Some(Duration::from_secs(60))).unwrap();
    write!(stream, "{method} /mcp HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nContent-Length: {}\r\nConnection: close\r\n", body.len()).unwrap();
    for (name, value) in headers { write!(stream, "{name}: {value}\r\n").unwrap(); }
    // An MCP client POSTs JSON-RPC as application/json; a test names another type to see it refused.
    if method == "POST" && !headers.iter().any(|(name, _)| name.eq_ignore_ascii_case("Content-Type")) {
        write!(stream, "Content-Type: application/json\r\n").unwrap();
    }
    write!(stream, "\r\n{body}").unwrap();
    let mut reader = BufReader::new(stream);
    let mut line = String::new();
    reader.read_line(&mut line).unwrap();
    let status = line.split_whitespace().nth(1).unwrap().parse().unwrap();
    let mut response_headers = HashMap::new();
    loop {
        line.clear();
        assert_ne!(reader.read_line(&mut line).unwrap(), 0, "incomplete HTTP headers");
        if line == "\r\n" { break; }
        let (name, value) = line.split_once(':').unwrap();
        response_headers.insert(name.to_ascii_lowercase(), value.trim().to_string());
    }
    assert_eq!(response_headers.get("ccting-server-pid"), Some(&std::process::id().to_string()));
    let length: usize = response_headers.get("content-length").expect("Content-Length").parse().unwrap();
    let mut body = vec![0; length];
    reader.read_exact(&mut body).unwrap();
    Response { status, headers: response_headers, body }
}

fn rpc(id: u64, method: &str, params: Value) -> Value {
    json!({"jsonrpc":"2.0", "id":id, "method":method, "params":params})
}

fn initialize(port: u16, launch: &Path, focus: &str, tools: &str) -> Response {
    let body = rpc(1, "initialize", json!({"protocolVersion":"2025-11-25", "capabilities":{}, "clientInfo":{"name":"test", "version":"0"}}));
    let response = http(port, "POST", &[("Content-Type", "application/json"), ("Ccting-Launch-Dir", launch.to_str().unwrap()), ("Ccting-Focus", focus), ("Ccting-Tools", tools)], &body.to_string());
    assert_eq!(response.status, 200);
    assert_eq!(response.headers.get("content-type").map(String::as_str), Some("application/json"));
    assert_eq!(response.json()["id"], 1);
    assert_eq!(response.json()["result"]["serverInfo"]["name"], "ccting");
    assert!(!response.session().is_empty());
    response
}

#[cfg(unix)]
#[test]
fn zit_occupied_recorded_port_does_not_stop_the_socket() {
    let tmp = TempDir::new("http-occupied");
    let repo = init_repo(&tmp.path.join("repo"));
    let held = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let port = held.local_addr().unwrap().port();
    std::fs::write(tmp.path.join("http-port"), port.to_string()).unwrap();
    let server = Server::start(&tmp.path);
    assert_eq!(server.port(&tmp.path), port);
    let mut socket = Socket::connect(&server, &repo, &[], "");
    let reply = socket.request(&rpc(1, "tools/list", json!({})));
    assert_eq!(reply["result"]["tools"][0]["name"], "explore");
}

#[test]
fn http_transport_and_session_policy() {
    check_cases![
        zit_http_binds_the_recorded_port_loopback_only_and_stops_listening_on_stop,
        zit_http_uses_an_existing_port_record,
        zit_http_sessions_enforce_methods_and_lifecycle,
        zit_http_rejects_nonlocal_origins_and_accepts_local_or_absent,
        #[cfg(unix)] zit_http_and_socket_sessions_share_scope_allowlist_and_tool_results,
        #[cfg(unix)] zit_http_cannot_issue_control_index_write,
    ];
}
