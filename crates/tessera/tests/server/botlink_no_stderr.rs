// codechi:test rit
//! Botlink writes nothing on stderr, ever (server spec rule 23): every failure is one JSON line on stdout,
//! `{"ok":false,"error":"<why>"}` (or, for an `rpc` reply carrying a JSON-RPC `error`, that reply whole), and a
//! given socket or URL is never started. Each failure here exits 1: an older server that cannot be proven, a
//! given socket running another version, a state dir that cannot be made or is relative, and a given socket or
//! URL with nothing behind it. The `CCTING_NO_DAEMON` case is a ping that succeeds, since botlink ignores
//! the variable and starts the server.

use super::botlink_starts_server::StopServer;
use crate::fixture::{init_repo, TempDir};
use serde_json::{json, Value};
use std::path::Path;
use std::process::{Command, Stdio};

fn botlink(repo: &Path, state: &str, args: &[&str], envs: &[(&str, &str)]) -> (Option<i32>, Value, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_ccting"))
        .arg("botlink")
        .args(args)
        .current_dir(repo)
        .env("CCTING_STATE_DIR", state)
        .env_remove("CCTING_MCP_TOOLS")
        .env_remove("CCTING_FAULT_LOG")
        .envs(envs.iter().copied())
        .stdin(Stdio::null())
        .output()
        .expect("run botlink");
    let stdout = String::from_utf8(out.stdout).unwrap();
    let stderr = String::from_utf8(out.stderr).unwrap();
    assert_eq!(stderr, "", "stderr must be empty; stdout was {stdout}");
    assert_eq!(stdout.matches('\n').count(), 1, "one stdout line: {stdout}");
    let value = serde_json::from_str(stdout.trim_end()).expect("stdout is JSON");
    (out.status.code(), value, stderr)
}

/// A fake server at `socket` that greets every connection with a hello naming `version` and `pid`, then
/// closes it. Its thread blocks in accept for the rest of the test process and is never joined.
#[cfg(unix)]
fn fake_server(socket: &Path, version: &str, pid: u32) {
    use std::io::Write;
    let listener = std::os::unix::net::UnixListener::bind(socket).expect("bind fake server");
    let hello = json!({"ccting": version, "pid": pid, "socketPath": socket, "protocol": 1}).to_string();
    std::thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            let _ = writeln!(stream, "{hello}");
        }
    });
}

#[cfg(unix)]
#[test]
fn zit_botlink_no_stderr_when_an_older_server_cannot_be_proven() {
    use ::server_host::daemon::{ServerLock, ServerPaths};
    let tmp = TempDir::new("older");
    let repo = init_repo(&tmp.path.join("repo"));
    let state = tmp.path.join("state");
    std::fs::create_dir_all(&state).unwrap();
    let paths = ServerPaths::for_state_dir(&state).expect("state dir paths");
    let socket = &paths.sockets[0];
    // The hello names pid 1, the lock this live test process: the proof fails, so nothing is ever signalled.
    fake_server(socket, "0.0.1", 1);
    let lock = ServerLock {
        pid: std::process::id(),
        version: "0.0.1".into(),
        socket_path: socket.to_string_lossy().into(),
        started_at: 0,
        state_dir: state.to_string_lossy().into(),
        state_id: paths.state_id.clone(),
    };
    std::fs::write(&paths.pid_file, lock.encode()).unwrap();
    let (code, out, stderr) = botlink(&repo, state.to_str().unwrap(), &["ping"], &[]);
    assert_eq!(stderr, "");
    assert_eq!(out["ok"], json!(false), "{out}");
    assert!(out["error"].is_string(), "{out}");
    assert_eq!(code, Some(1), "{out}");
}

#[cfg(unix)]
#[test]
fn zit_botlink_no_stderr_when_the_given_socket_runs_another_version() {
    let tmp = TempDir::new("newer");
    let repo = init_repo(&tmp.path.join("repo"));
    let socket = tmp.path.join("fake.sock");
    fake_server(&socket, "999999.0.0", 1);
    let state = tmp.path.join("state");
    let args = ["ping", "--socket", socket.to_str().unwrap()];
    let (code, out, stderr) = botlink(&repo, state.to_str().unwrap(), &args, &[]);
    assert_eq!(stderr, "");
    assert_eq!(out["ok"], json!(false), "{out}");
    assert_eq!(code, Some(1), "{out}");
}

// With no address given, the ping goes through find-or-start: the variable is ignored, so the server is started
// and answers, and nothing is said about it on stderr.
#[test]
fn zit_botlink_no_stderr_with_no_daemon_set() {
    let tmp = TempDir::new("nodaemon");
    let server = StopServer {
        repo: init_repo(&tmp.path.join("repo")),
        state: tmp.path.join("state"),
    };
    let state = server.state.to_str().unwrap();
    let (code, out, stderr) = botlink(&server.repo, state, &["ping"], &[("CCTING_NO_DAEMON", "1")]);
    assert_eq!(stderr, "");
    assert_eq!(out["ok"], json!(true), "{out}");
    assert_eq!(out["transport"], json!("socket"), "{out}");
    assert_eq!(code, Some(0), "{out}");
}

#[test]
fn zit_botlink_no_stderr_when_the_state_dir_cannot_be_made() {
    let tmp = TempDir::new("nostate");
    let repo = init_repo(&tmp.path.join("repo"));
    let file = tmp.path.join("file");
    std::fs::write(&file, "not a directory").unwrap();
    let state = file.join("state");
    let (code, out, stderr) = botlink(&repo, state.to_str().unwrap(), &["ping"], &[]);
    assert_eq!(stderr, "");
    assert_eq!(out["ok"], json!(false), "{out}");
    assert!(out["error"].is_string(), "{out}");
    assert_eq!(code, Some(1), "{out}");
}

#[test]
fn zit_botlink_no_stderr_for_a_relative_state_dir() {
    let tmp = TempDir::new("relstate");
    let repo = init_repo(&tmp.path.join("repo"));
    let (code, out, stderr) = botlink(&repo, "relative/state", &["ping"], &[]);
    assert_eq!(stderr, "");
    assert_eq!(out["ok"], json!(false), "{out}");
    assert!(out["error"].as_str().unwrap_or("").contains("relative/state"), "{out}");
    assert_eq!(code, Some(1), "{out}");
    assert!(!repo.join("relative").exists(), "no state dir made under the repo");
}

#[test]
fn zit_botlink_no_stderr_and_no_start_for_a_given_address() {
    let tmp = TempDir::new("given");
    let repo = init_repo(&tmp.path.join("repo"));
    let port = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let socket = tmp.path.join("none.sock");
    let url = format!("http://127.0.0.1:{port}/mcp");
    for (case, args) in [
        ("socket", ["ping", "--socket", socket.to_str().unwrap()]),
        ("http", ["ping", "--http", url.as_str()]),
    ] {
        let state = tmp.path.join(format!("state-{case}"));
        let (code, out, stderr) = botlink(&repo, state.to_str().unwrap(), &args, &[]);
        assert_eq!(stderr, "", "{case}");
        assert_eq!(out["ok"], json!(false), "{case}: {out}");
        assert_eq!(code, Some(1), "{case}: {out}");
        assert!(!state.join("server.pid").exists(), "{case}: no server started");
        let made: Vec<_> = std::fs::read_dir(&state).into_iter().flatten().flatten().map(|entry| entry.file_name()).collect();
        assert!(made.iter().all(|name| name == "faults.jsonl"), "{case}: only the fault log is written: {made:?}");
        let faults = std::fs::read_to_string(state.join("faults.jsonl"))
            .unwrap_or_else(|error| panic!("{case}: the fault log is written: {error}"));
        let lines: Vec<&str> = faults.lines().collect();
        assert_eq!(lines.len(), 1, "{case}: one fault line: {faults}");
        let line: Value = serde_json::from_str(lines[0])
            .unwrap_or_else(|error| panic!("{case}: the fault line is JSON ({error}): {faults}"));
        assert_eq!(line["reason"], json!("unreachable"), "{case}: {faults}");
    }
}
