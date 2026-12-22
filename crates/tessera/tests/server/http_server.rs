// codechi:test rit

#[cfg(unix)]
use super::fixture::init_repo;
use super::fixture::TempDir;
use super::http_fixture::{Server, HTTP_TEST_PORTS};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
#[cfg(unix)]
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::time::Duration;
use ::server_host::daemon::ServerPaths;

impl Server {
    fn start(state: &Path) -> Self {
        Self::try_start(state).unwrap()
    }
}

#[cfg(unix)]
struct Socket {
    writer: UnixStream,
    reader: BufReader<UnixStream>,
}

#[cfg(unix)]
impl Socket {
    fn connect(server: &Server, launch: &Path, focus: &[&str], tools: &str) -> Self {
        let writer = UnixStream::connect(&server.0.socket_path).unwrap();
        writer.set_read_timeout(Some(Duration::from_secs(60))).unwrap();
        let mut reader = BufReader::new(writer.try_clone().unwrap());
        let mut hello = String::new();
        reader.read_line(&mut hello).unwrap();
        assert_eq!(serde_json::from_str::<Value>(&hello).unwrap()["ccting"], "test");
        let mut socket = Self { writer, reader };
        writeln!(socket.writer, "{}", json!({"ccting_client":1, "pid":std::process::id(), "hostPid":null, "launchDir":launch, "focus":focus, "tools":tools})).unwrap();
        socket
    }

    fn request(&mut self, body: &Value) -> Value {
        writeln!(self.writer, "{body}").unwrap();
        let mut line = String::new();
        self.reader.read_line(&mut line).unwrap();
        serde_json::from_str(&line).unwrap()
    }
}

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

#[test]
fn zit_http_uses_an_existing_port_record() {
    let width = HTTP_TEST_PORTS.end - HTTP_TEST_PORTS.start;
    let port = u16::try_from(HTTP_TEST_PORTS.start + (std::process::id() % width + width / 2) % width).unwrap();
    let tmp = TempDir::new("http-record");
    std::fs::write(tmp.path.join("http-port"), format!("{port}\n")).unwrap();
    let server = Server::start(&tmp.path);
    assert_eq!(server.0.http_port, Some(port), "HTTP server did not bind the recorded port {port}");
    assert_eq!(server.port(&tmp.path), port);
    assert!(TcpStream::connect(("127.0.0.1", port)).is_ok(), "nothing answers on the recorded port {port}");
}

#[test]
fn zit_http_sessions_enforce_methods_and_lifecycle() {
    let tmp = TempDir::new("http-session");
    let server = Server::start(&tmp.path);
    let port = server.port(&tmp.path);
    let init = initialize(port, &tmp.path, "", "");
    let id = init.session();
    let request = rpc(2, "ping", json!({})).to_string();
    for (method, session, body, expected) in [
        ("POST", None, request.as_str(), 400),
        ("POST", Some("unknown-session"), request.as_str(), 404),
        ("DELETE", Some("unknown-session"), "", 404),
        ("GET", None, "", 405),
    ] {
        let headers: Vec<_> = session.map(|s| vec![("Mcp-Session-Id", s)]).unwrap_or_default();
        assert_eq!(http(port, method, &headers, body).status, expected, "{method} {session:?}");
    }
    let headers = [("Mcp-Session-Id", id)];
    let reply = http(port, "POST", &headers, &request);
    assert_eq!(reply.status, 200);
    assert_eq!(reply.json()["result"], json!({}));
    let notification = http(port, "POST", &headers, &json!({"jsonrpc":"2.0", "method":"notifications/initialized"}).to_string());
    assert_eq!(notification.status, 202);
    assert!(notification.body.is_empty());
    let text_plain = [("Mcp-Session-Id", id), ("Content-Type", "text/plain")];
    assert_eq!(http(port, "POST", &text_plain, &request).status, 415);
    assert_eq!(http(port, "DELETE", &headers, "").status, 200);
    assert_eq!(http(port, "POST", &headers, &request).status, 404);
}

// Each request in this case reaches this test's own server, so `http()` reads that server's answer: with no
// port record, the server binds a free port and records the port its listener already holds
// (`start_http_listener`), and keeps it until `stop`, so no other test's listener can answer on the recorded
// port while this case runs.
#[test]
fn zit_http_rejects_nonlocal_origins_and_accepts_local_or_absent() {
    let tmp = TempDir::new("http-origin");
    let server = Server::start(&tmp.path);
    let port = server.port(&tmp.path);
    let init = rpc(1, "initialize", json!({"protocolVersion":"2025-11-25", "capabilities":{}, "clientInfo":{"name":"test", "version":"0"}})).to_string();
    for (origin, expected) in [(None, 200), (Some(format!("http://localhost:{port}")), 200), (Some(format!("http://127.0.0.1:{port}")), 200), (Some("http://evil.example".to_string()), 403)] {
        let mut headers = vec![("Content-Type", "application/json")];
        if let Some(value) = origin.as_deref() { headers.push(("Origin", value)); }
        assert_eq!(http(port, "POST", &headers, &init).status, expected, "{origin:?}");
    }
}

#[cfg(unix)]
#[test]
fn zit_http_and_socket_sessions_share_scope_allowlist_and_tool_results() {
    let tmp = TempDir::new("http-parity");
    let repo = init_repo(&tmp.path.join("repo"));
    let other = init_repo(&tmp.path.join("other"));
    let launch = repo.join("src");
    let server = Server::start(&tmp.path);
    let port = server.port(&tmp.path);
    for (tools, expected_names) in [("", vec!["explore"]), ("explore,status", vec!["explore", "status"]), ("status", vec!["status"])] {
        let init = initialize(port, &launch, "src/app,src/lib", tools);
        let mut socket = Socket::connect(&server, &launch, &["src/app", "src/lib"], tools);
        let list = rpc(2, "tools/list", json!({}));
        let socket_list = socket.request(&list);
        let changed_headers = [("Mcp-Session-Id", init.session()), ("Ccting-Launch-Dir", other.to_str().unwrap()), ("Ccting-Focus", "other"), ("Ccting-Tools", "status")];
        let http_list = http(port, "POST", &changed_headers, &list.to_string());
        assert_eq!(http_list.status, 200);
        assert_eq!(http_list.json()["id"], list["id"]);
        assert_eq!(http_list.json()["result"], socket_list["result"]);
        let names: Vec<_> = socket_list["result"]["tools"].as_array().unwrap().iter().map(|t| t["name"].as_str().unwrap()).collect();
        assert_eq!(names, expected_names);
        for (index, name) in names.iter().enumerate() {
            let call = rpc(10 + index as u64, "tools/call", json!({"name":name, "arguments":{"projectPath":"app", "query":"probe"}}));
            let socket_reply = socket.request(&call);
            let http_reply = http(port, "POST", &changed_headers, &call.to_string());
            assert_eq!(http_reply.status, 200);
            assert_eq!(http_reply.json()["id"], call["id"]);
            assert_eq!(http_reply.json()["result"], socket_reply["result"], "{name}");
            let text = socket_reply["result"]["content"][0]["text"].as_str().unwrap();
            let echoed: Value = serde_json::from_str(text).unwrap();
            assert_eq!(echoed["projectPath"], json!(repo.join("src/app")));
            assert_eq!(echoed["focus"], json!(["src/app", "src/lib"]));
        }
        let outside = rpc(30, "tools/call", json!({"name":"explore", "arguments":{"projectPath":other, "query":"probe"}}));
        let socket_reply = socket.request(&outside);
        let http_reply = http(port, "POST", &changed_headers, &outside.to_string());
        assert_eq!(http_reply.json()["result"], socket_reply["result"]);
        assert!(http_reply.json()["result"]["content"][0]["text"].as_str().unwrap().contains("answers only for the repository it was launched in"));
    }
}

#[cfg(unix)]
#[test]
fn zit_http_cannot_issue_control_index_write() {
    let tmp = TempDir::new("http-control");
    let repo = init_repo(&tmp.path.join("repo"));
    let server = Server::start(&tmp.path);
    let port = server.port(&tmp.path);
    let init = initialize(port, &repo, "", "");
    let mut socket = Socket::connect(&server, &repo, &[], "");
    let request = rpc(2, "ccting/indexWrite", json!({}));
    let socket_reply = socket.request(&request);
    let response = http(port, "POST", &[("Mcp-Session-Id", init.session())], &request.to_string());
    assert_eq!(response.status, 200);
    assert_eq!(response.json()["id"], request["id"]);
    assert!(socket_reply["error"].is_object());
    assert_eq!(response.json()["error"], socket_reply["error"]);
}

#[test]
fn zit_occupied_recorded_port_prevents_socket_start() {
    let tmp = TempDir::new("http-occupied");
    let held = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let port = held.local_addr().unwrap().port();
    let paths = ServerPaths::for_state_dir(&tmp.path).unwrap();
    std::fs::write(&paths.http_port_file, port.to_string()).unwrap();
    let error = Server::try_start(&tmp.path).err().expect("the port is held");
    assert!(error.to_string().contains(&format!("port {port}")), "{error}");
    assert!(!paths.pid_file.exists());
    assert!(!paths.sockets[0].exists());
}
