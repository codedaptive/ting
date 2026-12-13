//! `serve --mcp` as hosts run it: real processes over a real socket. Each test has its own state dir
//! (`CCTING_STATE_DIR`), so the machine's own server is never touched. A deliberately unregistered tool
//! probe proves request routing by its "Unknown tool" answer without triggering indexing.
#![cfg(unix)]

use crate::process_slot::process_slot;
use serde_json::{json, Value};
use std::cell::RefCell;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::rc::Rc;
use std::sync::mpsc::{channel, Receiver};
use std::time::{Duration, Instant, SystemTime};

// A hang guard under machine load, not a bound under test.
const HANG_GUARD: Duration = Duration::from_secs(60);

/// One `serve --mcp` process: its stdin, and its stdout lines as they arrive.
struct Launcher {
    child: Rc<RefCell<Child>>,
    stdin: Option<ChildStdin>,
    lines: Receiver<String>,
}

impl Launcher {
    fn start(fixture: &Fixture, extra: &[(&str, &str)]) -> Launcher {
        Self::start_inner(fixture, extra, false)
    }

    fn start_inner(fixture: &Fixture, extra: &[(&str, &str)], capture_stderr: bool) -> Launcher {
        let mut child = Command::new(env!("CARGO_BIN_EXE_ccting"))
            .args(["serve", "--mcp"])
            .current_dir(fixture.repo())
            .env("CCTING_STATE_DIR", fixture.state())
            .env_remove("CCTING_NO_DAEMON")
            .env_remove("CCTING_MCP_TOOLS")
            .envs(extra.iter().copied())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(if capture_stderr { Stdio::piped() } else { Stdio::null() })
            .spawn()
            .expect("spawn ccting");
        let stdout = child.stdout.take().unwrap();
        let (tx, lines) = channel();
        std::thread::spawn(move || {
            for line in BufReader::new(stdout).lines().map_while(Result::ok) {
                let _ = tx.send(line);
            }
        });
        let stdin = child.stdin.take();
        let child = Rc::new(RefCell::new(child));
        fixture.launchers.borrow_mut().push(child.clone());
        Launcher {
            child,
            stdin,
            lines,
        }
    }

    fn request(&mut self, id: u64, method: &str, params: Value) -> Value {
        let line = json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params});
        writeln!(self.stdin.as_mut().unwrap(), "{line}").unwrap();
        let reply = self.lines.recv_timeout(HANG_GUARD).expect("a reply");
        let reply: Value = serde_json::from_str(&reply).unwrap();
        assert_eq!(reply["id"], json!(id), "{reply}");
        reply
    }

    fn finish_with_stderr(mut self) -> (i32, String) {
        drop(self.stdin.take());
        let mut child = self.child.borrow_mut();
        let code = child.wait().unwrap().code().unwrap_or(-1);
        let mut stderr = String::new();
        child.stderr.take().unwrap().read_to_string(&mut stderr).unwrap();
        (code, stderr)
    }

    /// Closes stdin, as a host that exits does, and returns the exit code.
    fn finish(mut self) -> i32 {
        drop(self.stdin.take());
        self.child.borrow_mut().wait().unwrap().code().unwrap_or(-1)
    }
}

impl Drop for Launcher {
    fn drop(&mut self) {
        stop_launcher(&mut self.child.borrow_mut());
    }
}

fn stop_launcher(child: &mut Child) {
    // Child remembers a reaped exit, so finish() and repeated cleanup cannot signal a reused pid.
    let _ = child.kill();
    let _ = child.wait();
}

/// A one-commit repository and state path. The server writes its lock before it binds its socket and starts
/// serving, so a test that signals the server or removes the state dir first waits for it to log that it is
/// listening (`wait_until_listening`). Cleanup kills and reaps launchers, then waits for discoverable
/// servers before Repo deletes the state dir; it also runs when a test unwinds.
struct Fixture {
    r: crate::repo::Repo,
    created: SystemTime,
    launchers: RefCell<Vec<Rc<RefCell<Child>>>>,
}

impl Fixture {
    fn new(tag: &str) -> Fixture {
        Fixture {
            created: SystemTime::now(),
            r: crate::repo::Repo::new(&format!("proc-{tag}")),
            launchers: RefCell::new(Vec::new()),
        }
    }
    fn repo(&self) -> PathBuf {
        self.r.repo()
    }
    fn state(&self) -> PathBuf {
        self.r.dir.join("state")
    }
    fn server_lock(&self) -> Option<Value> {
        let raw = std::fs::read_to_string(self.state().join("server.pid")).ok()?;
        serde_json::from_str(&raw).ok()
    }
    fn wait_for_lock(&self) -> Value {
        wait_until(|| self.server_lock()).expect("the server publishes its lock")
    }
    fn wait_until_listening(&self) {
        wait_until(|| server_log(self).contains("Listening on").then_some(()))
            .expect("the server logs that it is listening");
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        for child in self.launchers.get_mut() {
            stop_launcher(&mut child.borrow_mut());
        }
        crate::server::stop_servers::stop_servers_of(&self.state(), self.created);
    }
}

fn wait_until<T>(mut probe: impl FnMut() -> Option<T>) -> Option<T> {
    let deadline = Instant::now() + HANG_GUARD;
    while Instant::now() < deadline {
        if let Some(found) = probe() {
            return Some(found);
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    None
}

fn server_log(f: &Fixture) -> String {
    std::fs::read_to_string(f.state().join("server.log")).unwrap_or_default()
}

fn alive(pid: i64) -> bool {
    // SAFETY: signal 0 only checks that the process exists.
    unsafe { libc::kill(pid as libc::pid_t, 0) == 0 }
}

#[test]
fn validation_launchers_share_one_server_that_outlives_a_client_and_stops_on_sigterm() {
    let _slot = process_slot(true);
    let f = Fixture::new("share");
    let mut first = Launcher::start(&f, &[("CCTING_DAEMON_RETRY_MS", "0")]);
    let init = first.request(
        0,
        "initialize",
        json!({"protocolVersion": "2025-11-25", "capabilities": {}}),
    );
    assert_eq!(init["result"]["serverInfo"]["name"], json!("ccting"));
    assert_eq!(first.request(1, "ping", json!({}))["result"], json!({}));
    let lock = f.wait_for_lock();
    f.wait_until_listening();
    let server_pid = lock["pid"].as_i64().unwrap();
    assert_ne!(server_pid, first.child.borrow().id() as i64);
    assert_eq!(lock["version"], json!(env!("CARGO_PKG_VERSION")));

    // A second client joins the same server.
    let mut second = Launcher::start(&f, &[]);
    let call = second.request(
        2,
        "tools/call",
        json!({"name": "test_unregistered_lifecycle_probe", "arguments": {"projectPath": f.repo()}}),
    );
    assert_eq!(
        call["error"]["message"],
        json!("Unknown tool: test_unregistered_lifecycle_probe")
    );
    assert_eq!(f.server_lock().unwrap()["pid"], json!(server_pid));

    // The second client leaves; the server and the first client, which started it, carry on.
    assert_eq!(second.finish(), 0);
    let released = first.request(3, "ccting/releaseProject", json!({"root": f.repo()}));
    assert_eq!(released["result"], json!({"released": true}));
    assert!(alive(server_pid));

    // Stop while the launcher that spawned the server still runs: the server removes its lock and socket and
    // exits, and is reaped rather than left a zombie a pid probe would take for live. Requests then fail
    // with the connection-closed reason while ping remains local. On a failure the server's log tells a server
    // killed before it logged "Shutting down" from one whose stop the backstop ended ("did not finish within").
    // SAFETY: signalling the test's own server process.
    unsafe { libc::kill(server_pid as libc::pid_t, libc::SIGTERM) };
    assert!(
        wait_until(|| (!alive(server_pid)).then_some(())).is_some(),
        "the server exits"
    );
    assert!(f.server_lock().is_none(), "the server removes its lock; server.log:\n{}", server_log(&f));
    assert!(
        !f.state().join("server.sock").exists(),
        "the server removes its socket; server.log:\n{}",
        server_log(&f)
    );
    let offline = first.request(4, "ccting/releaseProject", json!({"root": f.repo()}));
    assert_eq!(offline["error"]["code"], -32603);
    assert_eq!(
        offline["error"]["message"],
        json!("the connection to the Ting server closed (it stopped or crashed).")
    );
    assert_eq!(first.request(5, "ping", json!({}))["result"], json!({}));
    assert_eq!(first.finish(), 0);
}

#[test]
fn validation_no_daemon_is_ignored_and_the_session_goes_through_the_server() {
    let _slot = process_slot(true);
    let f = Fixture::new("ignored-no-daemon");
    let mut client = Launcher::start_inner(&f, &[("CCTING_NO_DAEMON", "1")], true);
    let released = client.request(1, "ccting/releaseProject", json!({"root": f.repo()}));
    assert_eq!(released["result"], json!({"released": true}));
    f.wait_for_lock();
    let (code, stderr) = client.finish_with_stderr();
    assert_eq!(code, 0);
    assert_eq!(stderr.lines().filter(|line| *line == "CCTING_NO_DAEMON is ignored: this command answers through the Ting server.").count(), 1, "{stderr}");
}

#[test]
fn validation_the_server_outlives_the_launcher_that_started_it() {
    let _slot = process_slot(true);
    let f = Fixture::new("outlive");
    let mut first = Launcher::start(&f, &[]);
    assert_eq!(first.request(1, "ping", json!({}))["result"], json!({}));
    let server_pid = f.wait_for_lock()["pid"].as_i64().unwrap();
    let mut second = Launcher::start(&f, &[]);
    assert_eq!(second.request(1, "ping", json!({}))["result"], json!({}));
    assert_eq!(first.finish(), 0);
    // Still the same server, and still serving the client that joined it.
    let released = second.request(2, "ccting/releaseProject", json!({"root": f.repo()}));
    assert_eq!(released["result"], json!({"released": true}));
    assert!(alive(server_pid));
    assert_eq!(f.server_lock().unwrap()["pid"], json!(server_pid));
    assert_eq!(second.finish(), 0);
}

#[test]
fn validation_a_launch_that_never_hears_a_byte_shuts_itself_down() {
    let _slot = process_slot(true);
    let f = Fixture::new("abandoned");
    let extra = [
        ("CCTING_STARTUP_HANDSHAKE_TIMEOUT_MS", "200"),
    ];
    // Its stdin stays open, as a host that killed the launcher chain but kept the pipes leaves it.
    let silent = Launcher::start(&f, &extra);
    let exited = wait_until(|| silent.child.borrow_mut().try_wait().unwrap());
    assert_eq!(exited.expect("the abandoned launch exits").code(), Some(0));
}

#[test]
fn validation_a_proxy_whose_server_was_stopped_starts_and_attaches_to_a_new_one() {
    let _slot = process_slot(true);
    let f = Fixture::new("reattach");
    let mut client = Launcher::start(&f, &[("CCTING_DAEMON_RETRY_MS", "50")]);
    let release = json!({"root": f.repo()});
    let reply = client.request(1, "ccting/releaseProject", release.clone());
    assert_eq!(reply["result"], json!({"released": true}));
    let first_pid = f.wait_for_lock()["pid"].clone();
    let (code, _) = daemon(&f.state(), &["--stop"]);
    assert_eq!(code, 0);
    // While offline the request has no server to answer it; once the proxy has started and attached a new one,
    // it is the server's again.
    let mut id = 1;
    let attached = wait_until(|| {
        id += 1;
        let reply = client.request(id, "ccting/releaseProject", release.clone());
        (reply["result"] == json!({"released": true})).then_some(())
    });
    assert!(attached.is_some(), "the proxy attached to a new server");
    let second = f.server_lock().expect("a new server holds the lock");
    assert_ne!(second["pid"], first_pid);
    assert_eq!(client.finish(), 0);
}

/// Runs `<program> daemon <args>` against `state`; the exit code and stdout.
fn daemon(state: &Path, args: &[&str]) -> (i32, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_ccting"))
        .arg("daemon")
        .args(args)
        .env("CCTING_STATE_DIR", state)
        .stderr(Stdio::null())
        .output()
        .expect("run ccting daemon");
    let stdout = String::from_utf8(out.stdout).unwrap();
    (out.status.code().unwrap_or(-1), stdout)
}

#[test]
fn validation_daemon_shows_the_server_and_stop_ends_it() {
    let _slot = process_slot(true);
    let f = Fixture::new("control");
    let mut client = Launcher::start(&f, &[("CCTING_DAEMON_RETRY_MS", "0")]);
    assert_eq!(client.request(1, "ping", json!({}))["result"], json!({}));
    let server_pid = f.wait_for_lock()["pid"].as_i64().unwrap();
    // The lock is published before the server answers its first hello; wait for it to answer.
    let shown = wait_until(|| {
        let (code, out) = daemon(&f.state(), &[]);
        (code == 0 && out.starts_with("pid ")).then_some(out)
    })
    .expect("daemon shows the server");
    let version = env!("CARGO_PKG_VERSION");
    assert!(
        shown.starts_with(&format!("pid {server_pid}  v{version}  up ")),
        "{shown}"
    );
    assert!(shown.contains("\nsocket: "), "{shown}");
    let (code, out) = daemon(&f.state(), &["--stop"]);
    assert_eq!(code, 0, "{out}");
    assert!(
        out.contains(&format!(
            "Stopped the Ting server (pid {server_pid}, v{version})."
        )),
        "{out}"
    );
    assert!(!alive(server_pid));
    assert!(f.server_lock().is_none());
    let (code, out) = daemon(&f.state(), &[]);
    assert_eq!(code, 0);
    assert!(out.contains("No Ting server running."), "{out}");
    assert_eq!(client.request(2, "ping", json!({}))["result"], json!({}));
    assert_eq!(client.finish(), 0);
}

#[test]
fn validation_a_launcher_replaces_a_server_of_an_older_release() {
    let _slot = process_slot(true);
    use std::os::unix::fs::MetadataExt;
    use std::os::unix::net::UnixListener;
    let f = Fixture::new("older");
    std::fs::create_dir_all(f.state()).unwrap();
    // The "older server": a process to stop, and a socket answering with a hello naming it and an old version.
    // The socket a server of this state dir binds first (a temp-dir path when the state dir's is too long).
    let paths = ::server_host::daemon::ServerPaths::for_state_dir(&::server_host::daemon::TING, &f.state()).unwrap();
    let socket = paths.sockets[0].clone();
    let _ = std::fs::remove_file(&socket);
    let listener = UnixListener::bind(&socket).unwrap();
    let mut old = Command::new("sleep").arg("30").spawn().unwrap();
    let old_pid = old.id();
    let reaped = std::thread::spawn(move || old.wait().unwrap());
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { return };
            let hello =
                json!({"ccting": "0.0.1", "pid": old_pid, "socketPath": "", "protocol": 1});
            let _ = writeln!(stream, "{hello}");
        }
    });
    let meta = std::fs::metadata(f.state()).unwrap();
    let lock = json!({
        "pid": old_pid,
        "version": "0.0.1",
        "socketPath": socket,
        "startedAt": 1,
        "stateDir": f.state(),
        "stateId": format!("{}:{}", meta.dev(), meta.ino()),
    });
    std::fs::write(f.state().join("server.pid"), lock.to_string()).unwrap();

    let mut client = Launcher::start(&f, &[]);
    assert_eq!(client.request(1, "ping", json!({}))["result"], json!({}));
    // The old one was signalled and exited; one from this install holds the lock now.
    assert!(!reaped.join().unwrap().success());
    let new = wait_until(|| f.server_lock().filter(|l| l["pid"] != json!(old_pid)))
        .expect("a server from this install takes the lock");
    assert_eq!(new["version"], json!(env!("CARGO_PKG_VERSION")));
    assert_eq!(client.finish(), 0);
}

#[test]
fn validation_a_lock_naming_a_live_process_that_is_not_the_server_is_taken_over() {
    let _slot = process_slot(true);
    use std::os::unix::fs::MetadataExt;
    let f = Fixture::new("takeover");
    std::fs::create_dir_all(f.state()).unwrap();
    let meta = std::fs::metadata(f.state()).unwrap();
    // This test process is alive, started long ago by the record, and answers no hello on the socket named.
    let stale = json!({
        "pid": std::process::id(),
        "version": env!("CARGO_PKG_VERSION"),
        "socketPath": f.state().join("nothing.sock"),
        "startedAt": 1,
        "stateDir": f.state(),
        "stateId": format!("{}:{}", meta.dev(), meta.ino()),
    });
    std::fs::write(f.state().join("server.pid"), stale.to_string()).unwrap();
    let mut client = Launcher::start(&f, &[]);
    assert_eq!(client.request(1, "ping", json!({}))["result"], json!({}));
    let lock = wait_until(|| {
        f.server_lock()
            .filter(|l| l["pid"] != json!(std::process::id()))
    })
    .expect("a new server takes the lock");
    assert!(alive(lock["pid"].as_i64().unwrap()));
    let released = client.request(2, "ccting/releaseProject", json!({"root": f.repo()}));
    assert_eq!(released["result"], json!({"released": true}));
    assert_eq!(client.finish(), 0);
}

#[test]
fn validation_a_server_that_lost_its_state_dir_exits_on_sigterm() {
    let _slot = process_slot(true);
    let f = Fixture::new("lost-state");
    let mut launcher = Launcher::start(&f, &[]);
    assert_eq!(launcher.request(1, "ping", json!({}))["result"], json!({}));
    let lock = f.wait_for_lock();
    let pid = lock["pid"].as_i64().unwrap();
    let socket = PathBuf::from(lock["socketPath"].as_str().unwrap());
    // The server writes into the state dir until it listens; removing the dir earlier races those writes.
    f.wait_until_listening();
    assert_eq!(launcher.finish(), 0);
    std::fs::remove_dir_all(f.state()).unwrap();
    // Long temporary paths use a fallback socket outside the state dir; simulate its loss too.
    if socket.exists() {
        std::fs::remove_file(socket).unwrap();
    }
    // SAFETY: this pid belongs to the server started by this test.
    unsafe { libc::kill(pid as libc::pid_t, libc::SIGTERM) };
    let exited = wait_until(|| (!alive(pid)).then_some(()));
    if exited.is_none() {
        // SAFETY: this pid belongs to the server started by this test.
        unsafe { libc::kill(pid as libc::pid_t, libc::SIGKILL) };
    }
    assert!(exited.is_some(), "the server exits after its state dir is removed");
}

#[test]
fn validation_a_test_that_panics_after_its_server_started_leaves_no_process() {
    let _slot = process_slot(true);
    let mut server_pid = None;
    let mut launcher_pid = None;
    let mut state = None;
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let f = Fixture::new("panic-started");
        state = Some(f.state());
        let mut launcher = Launcher::start(&f, &[]);
        launcher_pid = Some(i64::from(launcher.child.borrow().id()));
        assert_eq!(launcher.request(1, "ping", json!({}))["result"], json!({}));
        server_pid = Some(f.wait_for_lock()["pid"].as_i64().unwrap());
        panic!("simulate a failing test");
    }));
    assert!(result.is_err());
    let server_pid = server_pid.unwrap();
    let launcher_pid = launcher_pid.unwrap();
    let server_alive = alive(server_pid);
    let launcher_alive = alive(launcher_pid);
    for (pid, is_alive) in [(server_pid, server_alive), (launcher_pid, launcher_alive)] {
        if is_alive {
            // SAFETY: both pids belong to processes started by this test.
            unsafe { libc::kill(pid as libc::pid_t, libc::SIGKILL) };
        }
    }
    assert!(!launcher_alive, "launcher was not killed and reaped");
    assert!(!server_alive, "server was not stopped");
    assert!(
        !state.unwrap().exists(),
        "fixture repository was not removed"
    );
}

struct HeldDiscovery {
    fifo: PathBuf,
    writer: Option<std::fs::File>,
    pid: i64,
}

impl Drop for HeldDiscovery {
    fn drop(&mut self) {
        use std::os::unix::fs::OpenOptionsExt;
        let reader = std::fs::OpenOptions::new()
            .read(true)
            .custom_flags(libc::O_NONBLOCK)
            .open(&self.fifo);
        let writer = std::fs::OpenOptions::new()
            .write(true)
            .custom_flags(libc::O_NONBLOCK)
            .open(&self.fifo);
        let _ = std::fs::remove_file(&self.fifo);
        drop(self.writer.take());
        drop(writer);
        drop(reader);
        if alive(self.pid) {
            // SAFETY: this is the server owned by this test.
            unsafe { libc::kill(self.pid as libc::pid_t, libc::SIGKILL) };
        }
    }
}

fn hold_discovery(f: &Fixture, client: &mut Launcher, pid: i64) -> HeldDiscovery {
    use std::os::unix::fs::OpenOptionsExt;
    let fifo = f.repo().join(".gitignore");
    let mut held = HeldDiscovery {
        fifo,
        writer: None,
        pid,
    };
    assert!(Command::new("mkfifo")
        .arg(&held.fifo)
        .status()
        .unwrap()
        .success());
    let reply = client.request(2, "tools/call", json!({"name": "status", "arguments": {"projectPath": f.repo()}}));
    assert!(reply.get("result").is_some(), "status call failed: {reply}");
    held.writer = wait_until(|| {
        match std::fs::OpenOptions::new()
            .write(true)
            .custom_flags(libc::O_NONBLOCK)
            .open(&held.fifo)
        {
            Ok(writer) => Some(writer),
            Err(error) if error.raw_os_error() == Some(libc::ENXIO) => None,
            Err(error) => panic!("opening FIFO writer: {error}"),
        }
    });
    assert!(
        held.writer.is_some(),
        "status measurement did not open the FIFO"
    );
    held
}

fn indexed_server(f: &Fixture) -> (Launcher, i64) {
    let output = Command::new(env!("CARGO_BIN_EXE_ccting"))
        .args(["init", "--yes"])
        .current_dir(f.repo())
        .env("CCTING_STATE_DIR", f.state())
        .env_remove("CCTING_NO_DAEMON")
        .env_remove("CCTING_DIR")
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "index failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let mut client = Launcher::start(f, &[]);
    assert_eq!(client.request(1, "ping", json!({}))["result"], json!({}));
    let pid = f.wait_for_lock()["pid"].as_i64().unwrap();
    (client, pid)
}

fn signal_server(pid: i64) {
    // SAFETY: the pid is the server started by this test.
    assert_eq!(unsafe { libc::kill(pid as libc::pid_t, libc::SIGTERM) }, 0);
}

#[test]
fn validation_a_server_whose_stop_hangs_exits_within_the_backstop() {
    let _slot = process_slot(true);
    let f = Fixture::new("stop-backstop");
    let (mut client, pid) = indexed_server(&f);
    let _held = hold_discovery(&f, &mut client, pid);
    signal_server(pid);
    let deadline = Instant::now() + Duration::from_secs(30);
    while alive(pid) && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(
        !alive(pid),
        "server did not exit within the shutdown hang guard"
    );
    assert!(
        server_log(&f).contains("did not finish within"),
        "{}",
        server_log(&f)
    );
}

#[test]
fn validation_a_second_sigterm_ends_a_server_whose_stop_hangs() {
    let _slot = process_slot(true);
    let f = Fixture::new("stop-repeat");
    let (mut client, pid) = indexed_server(&f);
    let _held = hold_discovery(&f, &mut client, pid);
    signal_server(pid);
    assert!(wait_until(|| server_log(&f).contains("Shutting down").then_some(())).is_some());
    signal_server(pid);
    assert!(
        wait_until(|| (!alive(pid)).then_some(())).is_some(),
        "server did not exit within the hang guard after the second SIGTERM"
    );
    let log = std::fs::read_to_string(f.state().join("server.log"))
        .expect("read server log after the second SIGTERM");
    assert!(log.contains("Shutting down"), "server did not log shutdown: {log}");
    assert!(
        !log.contains("did not finish within"),
        "the 8 s shutdown backstop, not the second SIGTERM, ended the server: {log}"
    );
}

#[test]
fn validation_a_test_that_panics_before_its_server_published_leaves_no_process() {
    let _slot = process_slot(true);
    let mut state = None;
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let f = Fixture::new("panic-before-publish");
        state = Some(f.state());
        let _launcher = Launcher::start(&f, &[]);
        panic!("simulate a failing test before publication");
    }));
    assert!(result.is_err());
    // A fork not yet exec'd when the launcher is killed cannot be seen by the guard: an accepted leftover.
    assert!(crate::server::stop_servers::servers_of(&state.unwrap()).is_empty());
}
