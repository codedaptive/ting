// codechi:test rit
//! `serve --mcp` as hosts run it: real processes over a real socket. Each test has its own state dir
//! (`CCTING_STATE_DIR`), so the machine's own server is never touched. A deliberately unregistered tool
//! probe proves request routing by its "Unknown tool" answer without triggering indexing.
#![cfg(unix)]

use crate::bounded_output::{bounded_output, bounded_wait, bounded_wait_stderr, LIMIT};
use crate::process_slot::process_slot;
use serde_json::{json, Value};
use std::cell::RefCell;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::rc::Rc;
use std::sync::mpsc::{channel, Receiver};
use std::time::{Duration, Instant, SystemTime};

const HANG_GUARD: Duration = Duration::from_secs(60);
const LAUNCHER_COMMAND: &str = concat!(env!("CARGO_BIN_EXE_ccting"), " serve --mcp");

struct Launcher {
    child: Rc<RefCell<Child>>,
    stdin: Option<ChildStdin>,
    lines: Receiver<String>,
    folder: PathBuf,
    state: PathBuf,
    since: SystemTime,
}

impl Launcher {
    fn start(fixture: &Fixture, extra: &[(&str, &str)]) -> Launcher {
        Self::start_inner(fixture, extra, false)
    }

    fn start_inner(fixture: &Fixture, extra: &[(&str, &str)], capture_stderr: bool) -> Launcher {
        let folder = fixture.repo();
        let state = fixture.state();
        let since = SystemTime::now();
        let mut child = Command::new(env!("CARGO_BIN_EXE_ccting"))
            .args(["serve", "--mcp"])
            .current_dir(&folder)
            .env("CCTING_STATE_DIR", &state)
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
            folder,
            state,
            since,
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
        let (status, stderr) = bounded_wait_stderr(
            &mut child,
            LAUNCHER_COMMAND,
            &self.folder,
            Some(&self.state),
            self.since,
            LIMIT,
        );
        (status.code().unwrap_or(-1), stderr)
    }

    fn finish(mut self) -> i32 {
        drop(self.stdin.take());
        let mut child = self.child.borrow_mut();
        let status = bounded_wait(
            &mut child,
            LAUNCHER_COMMAND,
            &self.folder,
            Some(&self.state),
            self.since,
            LIMIT,
        );
        status.code().unwrap_or(-1)
    }
}

impl Drop for Launcher {
    fn drop(&mut self) {
        stop_launcher(&mut self.child.borrow_mut());
    }
}

fn stop_launcher(child: &mut Child) {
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

    assert_eq!(second.finish(), 0);
    let released = first.request(3, "ccting/releaseProject", json!({"root": f.repo()}));
    assert_eq!(released["result"], json!({"released": true}));
    assert!(alive(server_pid));

    // SAFETY: signalling the test's own server process.
    unsafe { libc::kill(server_pid as libc::pid_t, libc::SIGTERM) };
    assert!(
        wait_until(|| (!alive(server_pid)).then_some(())).is_some(),
        "the server exits"
    );
    assert!(
        server_log(&f).contains("Shutting down"),
        "the server logs its shutdown; server.log:\n{}",
        server_log(&f)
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
fn validation_an_idle_server_logs_clients_0_and_exits_on_sigterm() {
    let _slot = process_slot(true);
    let f = Fixture::new("idle-sigterm");
    std::fs::create_dir_all(f.state()).unwrap();
    let log = std::fs::File::create(f.state().join("server.log")).unwrap();
    let server = Command::new(env!("CARGO_BIN_EXE_ccting"))
        .args(["serve", "--mcp"])
        .current_dir(f.state())
        .env("CCTING_DAEMON_INTERNAL", "1")
        .env("CCTING_STATE_DIR", f.state())
        .env_remove("CCTING_NO_DAEMON")
        .env_remove("CCTING_MCP_TOOLS")
        .env_remove("CCTING_HOST_PPID")
        .env_remove("CCTING_LOGIN_SERVICE")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(log)
        .spawn()
        .expect("spawn the server");
    let server = Rc::new(RefCell::new(server));
    f.launchers.borrow_mut().push(server.clone());
    let pid = server.borrow().id();
    assert_eq!(f.wait_for_lock()["pid"], json!(pid));
    f.wait_until_listening();

    // SAFETY: signalling the test's own server process.
    unsafe { libc::kill(pid as libc::pid_t, libc::SIGTERM) };
    let status = wait_until(|| server.borrow_mut().try_wait().unwrap());
    assert_eq!(status.and_then(|status| status.code()), Some(0), "the server exits on SIGTERM; server.log:\n{}", server_log(&f));
    assert!(
        server_log(&f).lines().any(|line| line == "[Ting daemon] Shutting down (SIGTERM; clients=0)."),
        "server.log:\n{}",
        server_log(&f)
    );
    assert!(f.server_lock().is_none(), "the server removes its lock; server.log:\n{}", server_log(&f));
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

fn daemon(state: &Path, args: &[&str]) -> (i32, String) {
    let out = bounded_output(
        Command::new(env!("CARGO_BIN_EXE_ccting"))
            .arg("daemon")
            .args(args)
            .stdin(Stdio::null())
            .env("CCTING_STATE_DIR", state),
        None,
        LIMIT,
    );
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
    let paths = ::server_host::daemon::ServerPaths::for_state_dir(&f.state()).unwrap();
    let socket = paths.sockets[0].clone();
    let _ = std::fs::remove_file(&socket);
    let listener = UnixListener::bind(&socket).unwrap();
    let mut old = Command::new("sleep").arg("30").spawn().unwrap();
    let old_pid = old.id();
    let (reaped, exited) = channel();
    std::thread::spawn(move || {
        let _ = reaped.send(old.wait());
    });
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
    let status = exited.recv_timeout(HANG_GUARD).unwrap_or_else(|error| {
        // SAFETY: kill takes no pointers; the old server is this test's own child, not yet reaped.
        unsafe { libc::kill(old_pid as libc::pid_t, libc::SIGKILL) };
        panic!("the old server (`sleep 30`, pid {old_pid}) did not exit within {HANG_GUARD:?}: {error}")
    });
    assert!(!status.unwrap().success());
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
    let paths = ::server_host::daemon::ServerPaths::for_state_dir(&f.state()).unwrap();
    let stale = json!({
        "pid": std::process::id(),
        "version": env!("CARGO_PKG_VERSION"),
        "socketPath": paths.sockets[0],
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
    f.wait_until_listening();
    assert_eq!(launcher.finish(), 0);
    std::fs::rename(f.state(), f.r.dir.join("state-lost")).unwrap();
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
