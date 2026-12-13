use super::*;

fn registry() -> ToolRegistry {
    let mut registry = ToolRegistry::new();
    registry.register(Box::new(Echo));
    tool_protocol::contracts::tool(registry.get("explore").unwrap());
    registry
}

/// How long `serve_case` waits for each next reply before failing the test. It guards against a hang only and
/// measures nothing: the proxy answers the handshake and the listings from its own session, and the in-process
/// server answers the echo tool in well under a second, so a reply missing after a minute is lost, not slow.
const REPLY_WAIT: Duration = Duration::from_secs(60);

pub(super) struct RunningDaemon(pub(super) Daemon);
impl Drop for RunningDaemon {
    fn drop(&mut self) { self.0.stop(); }
}

pub(super) fn serve(args: &[&str], cwd: &Path, requests: &[Value]) -> (i32, Vec<Value>, String) {
    serve_with_tools(args, cwd, None, requests)
}

pub(super) fn serve_with_tools(args: &[&str], cwd: &Path, tools: Option<&str>, requests: &[Value]) -> (i32, Vec<Value>, String) {
    serve_case(args, cwd, tools, None, requests, false)
}

pub(super) fn serve_case(args: &[&str], cwd: &Path, tools: Option<&str>, no_daemon: Option<&str>, requests: &[Value], offline: bool) -> (i32, Vec<Value>, String) {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let fixture = Repo::new(&format!("serve-machine-{}", NEXT.fetch_add(1, Ordering::Relaxed)));
    let state = if offline {
        let file = fixture.dir.join("file");
        std::fs::write(&file, "not a directory").unwrap();
        file.join("state")
    } else {
        fixture.dir.join("state")
    };
    let _daemon = if offline { None } else {
        std::fs::create_dir_all(&state).unwrap();
        let engine = Engine::new(registry(), OpenProjects::new(open_fake_project(), None));
        let paths = ServerPaths::for_state_dir(&::server_host_daemon::daemon::TING, &state).unwrap();
        Some(RunningDaemon(Daemon::start(&paths, engine, env!("CARGO_PKG_VERSION"), None).unwrap()))
    };
    let env = ServeEnv {
        mode: ServeMode::Proxy,
        state_dir: Some(state.to_string_lossy().into_owned()),
        ppid_poll: Some("0".into()),
        no_watchdog: Some("1".into()),
        daemon_retry: Some("0".into()),
        no_daemon: no_daemon.map(String::from),
        tools: tools.map(String::from),
        ..ServeEnv::default()
    };
    let (input, mut writer) = std::io::pipe().unwrap();
    let (output, out) = std::io::pipe().unwrap();
    for request in requests { writeln!(writer, "{request}").unwrap(); }
    let args: Vec<String> = args.iter().map(|s| s.to_string()).collect();
    let cwd = cwd.to_path_buf();
    let (finished, completion) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let mut err = Vec::new();
        let code = serve_command(
            &args, &cwd, registry(), &env, false, BufReader::new(input), out, &mut err,
        );
        let _ = finished.send((code, String::from_utf8(err).unwrap()));
    });
    // The replies are read before `writer` is dropped: the proxy, as the fork's, ends at stdin EOF and drops
    // the replies it has not written yet. The lines come through a thread so each wait is bounded, and a
    // reply that never comes fails the test instead of hanging it; a closed output (a refused launch) ends the
    // reading with the replies so far.
    let (sent, received) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        for line in BufReader::new(output).lines() {
            if sent.send(line).is_err() {
                return;
            }
        }
    });
    let mut replies: Vec<Value> = Vec::new();
    while replies.len() < requests.len() {
        match received.recv_timeout(REPLY_WAIT) {
            Ok(line) => replies.push(serde_json::from_str(&line.unwrap()).unwrap()),
            Err(RecvTimeoutError::Disconnected) => break,
            Err(RecvTimeoutError::Timeout) => panic!(
                "serve --mcp gave {} of {} replies and no other within {REPLY_WAIT:?}",
                replies.len(),
                requests.len()
            ),
        }
    }
    drop(writer);
    let (code, err) = completion.recv_timeout(REPLY_WAIT).unwrap_or_else(|error| {
        panic!("serve --mcp worker did not complete within {REPLY_WAIT:?}: {error}")
    });
    replies.sort_by_key(|reply| reply["id"].as_u64());
    (code, replies, err)
}

pub(super) fn call(id: u64, project_path: &str) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "method": "tools/call", "params": {"name": "explore", "arguments": {"projectPath": project_path}}})
}

pub(super) fn text(reply: &Value) -> String {
    reply["result"]["content"][0]["text"]
        .as_str()
        .unwrap()
        .to_string()
}
