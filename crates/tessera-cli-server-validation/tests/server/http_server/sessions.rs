use super::*;

pub(super) fn zit_http_sessions_enforce_methods_and_lifecycle() {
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
pub(super) fn zit_http_rejects_nonlocal_origins_and_accepts_local_or_absent() {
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
pub(super) fn zit_http_and_socket_sessions_share_scope_allowlist_and_tool_results() {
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
pub(super) fn zit_http_cannot_issue_control_index_write() {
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
