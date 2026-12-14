//! `serve --mcp` answers `ping` while no server serves the session (server spec rule 41), including while it is
//! still waiting for a server's hello.

use crate::fixture::{init_repo, TempDir};
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};
use std::sync::mpsc;

/// A server socket at the state dir's first candidate that accepts and never says hello holds the proxy in
/// "connecting" for `SERVER_HELLO_TIMEOUT`. The ping reply must come before that runs out: after it the proxy
/// would give up on the socket and start a real server, which could then answer the ping in its place. So the
/// read deadline is half the timeout, counted from the moment the fake accepted the proxy's connection.
#[cfg(unix)]
#[test]
fn zit_serve_mcp_answers_ping_while_the_server_is_silent() {
    use ::server_host_daemon::daemon::ServerPaths;
    use ::ccsrv_relay::SERVER_HELLO_TIMEOUT;
    // How long the test waits for `serve --mcp` to start and connect before calling it hung.
    const STARTUP_HANG_GUARD: std::time::Duration = std::time::Duration::from_secs(120);
    let tmp = TempDir::new("ping-silent");
    let repo = init_repo(&tmp.path.join("repo"));
    let state = tmp.path.join("state");
    std::fs::create_dir_all(&state).unwrap();
    let paths = ServerPaths::for_state_dir(&::server_host_daemon::daemon::TING, &state).expect("state dir paths");
    let listener = std::os::unix::net::UnixListener::bind(&paths.sockets[0]).expect("bind silent server");
    let (accepted_tx, accepted) = mpsc::channel();
    std::thread::spawn(move || {
        if let Ok((stream, _)) = listener.accept() {
            let _ = accepted_tx.send(stream);
        }
    });
    let _guard = crate::process::State::new(&state);
    let mut child = crate::process::ManagedChild(Command::new(env!("CARGO_BIN_EXE_ccting-accept"))
        .args(["serve", "--mcp"])
        .current_dir(&repo)
        .env("CCTING_STATE_DIR", &state)
        .env("CCTING_PPID_POLL_MS", "0")
        .env("CCTING_NO_WATCHDOG", "1")
        .env("CCTING_DAEMON_RETRY_MS", "0")
        .env_remove("CCTING_MCP_TOOLS")
        .env_remove("CCTING_NO_DAEMON")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn serve --mcp"));
    let mut stdin = child.0.stdin.take().unwrap();
    let stdout = BufReader::new(child.0.stdout.take().unwrap());
    let (lines_tx, lines) = mpsc::channel();
    std::thread::spawn(move || {
        for line in stdout.lines().map_while(Result::ok) {
            let _ = lines_tx.send(line);
        }
    });
    // A hang guard only: how fast the child starts is not the product's promise, so the bound is generous and not
    // SERVER_HELLO_TIMEOUT. The product's time starts at the accept.
    let held = accepted.recv_timeout(STARTUP_HANG_GUARD).expect("the proxy connects to the silent server");
    let deadline = std::time::Instant::now() + SERVER_HELLO_TIMEOUT / 2;
    let init = json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {}});
    let ping = json!({"jsonrpc": "2.0", "id": 2, "method": "ping"});
    writeln!(stdin, "{init}\n{ping}").unwrap();
    let mut pong = None;
    while let Ok(line) = lines.recv_timeout(deadline.saturating_duration_since(std::time::Instant::now())) {
        let reply: Value = serde_json::from_str(&line).expect("JSON reply");
        if reply["id"] == json!(2) {
            pong = Some(reply);
            break;
        }
    }
    drop(child);
    drop(held);
    assert_eq!(pong, Some(json!({"jsonrpc": "2.0", "id": 2, "result": {}})));
}
