// codechi:test rit
#![cfg(unix)]

use crate::fixture::{init_repo, TempDir};
use server_host::daemon::{ServerLock, ServerPaths};
use std::io::{BufRead, BufReader};
use std::os::unix::net::{UnixListener, UnixStream};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

#[test]
fn zit_a_second_daemon_is_refused_while_a_live_silent_holder_keeps_the_socket() {
    let tmp = TempDir::new("silent-holder");
    let repo = init_repo(&tmp.path.join("repo"));
    let state = tmp.path.join("state");
    std::fs::create_dir_all(&state).unwrap();
    let paths = ServerPaths::for_state_dir(&state).unwrap();
    let _listener = UnixListener::bind(&paths.sockets[0]).unwrap();
    let lock = ServerLock {
        pid: std::process::id(),
        version: env!("CARGO_PKG_VERSION").into(),
        socket_path: paths.sockets[0].to_str().unwrap().into(),
        started_at: 1,
        state_dir: paths.state_dir.to_str().unwrap().into(),
        state_id: paths.state_id.clone(),
    }.encode();
    std::fs::write(&paths.pid_file, &lock).unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_ccting"))
        .args(["serve", "--mcp"])
        .current_dir(&repo)
        .env("CCTING_STATE_DIR", &state)
        .env("CCTING_DAEMON_INTERNAL", "1")
        .env("CCTING_NO_WATCHDOG", "1")
        .env("CCTING_PPID_POLL_MS", "0")
        .env_remove("CCTING_NO_DAEMON")
        .env_remove("CCTING_MCP_TOOLS")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn().unwrap();
    let stderr = child.stderr.take().unwrap();
    let (tx, rx) = mpsc::channel();
    let reader = std::thread::spawn(move || {
        for line in BufReader::new(stderr).lines().map_while(Result::ok) {
            if tx.send(line).is_err() { break; }
        }
    });
    let deadline = Instant::now() + Duration::from_secs(120);
    let mut lines = Vec::new();
    let mut timed_out = false;
    loop {
        if let Ok(line) = rx.recv_timeout(Duration::from_millis(25)) {
            let listening = line.contains("Listening on");
            lines.push(line);
            if listening {
                let _ = child.kill();
                break;
            }
        }
        if child.try_wait().unwrap().is_some() { break; }
        if Instant::now() >= deadline {
            timed_out = true;
            let _ = child.kill();
            break;
        }
    }
    let status = child.wait().unwrap();
    reader.join().unwrap();
    lines.extend(rx.try_iter());
    let stderr = lines.join("\n");
    assert!(!stderr.contains("Listening on"), "second daemon listened: {stderr}");
    assert!(!timed_out, "second daemon did not exit: {stderr}");
    assert_eq!(status.code(), Some(1), "{stderr}");
    assert!(stderr.contains(&std::process::id().to_string()), "{stderr}");
    assert!(paths.sockets[0].exists());
    UnixStream::connect(&paths.sockets[0]).expect("holder's socket is still connectable");
    assert_eq!(std::fs::read_to_string(&paths.pid_file).unwrap(), lock);
}
