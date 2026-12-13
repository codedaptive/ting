//! The machine server's install check, end to end on the shipped binary (rule 11: a run of the built binary is
//! validation, which runs on the quiet machine): a copy of the binary serves with
//! `CCTING_DAEMON_INSTALL_CHECK_MS` at 50, its executable is removed or replaced, and the server must notice, say
//! why on stderr, exit 0 and remove its lock and socket. `HANG_GUARD` bounds each wait so a server that never answers
//! fails the test instead of hanging it; it is not a timing claim, and no assertion measures how fast.

use std::io::Read;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

/// How long a wait may run before the test fails rather than hangs.
const HANG_GUARD: Duration = Duration::from_secs(60);

/// A temporary directory removed on drop.
struct Scratch {
    dir: PathBuf,
}

impl Scratch {
    fn new(tag: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("ccting-validation-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Scratch { dir: std::fs::canonicalize(&dir).unwrap() }
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

struct Server {
    child: Child,
    exe: PathBuf,
    state: PathBuf,
    socket: PathBuf,
    _tmp: Scratch,
}

impl Server {
    fn start(tag: &str) -> Self {
        let tmp = Scratch::new(tag);
        let exe = tmp.dir.join(shared::PROGRAM_NAME);
        let state = tmp.dir.join("state");
        std::fs::copy(env!("CARGO_BIN_EXE_ccting-accept"), &exe).unwrap();
        let child = Command::new(&exe)
            .args(["serve", "--mcp"])
            .env("CCTING_DAEMON_INTERNAL", "1")
            .env("CCTING_STATE_DIR", &state)
            .env("CCTING_DAEMON_INSTALL_CHECK_MS", "50")
            .env_remove("CCTING_NO_DAEMON")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn().unwrap();
        let mut server = Self { child, exe, state, socket: PathBuf::new(), _tmp: tmp };
        let deadline = Instant::now() + HANG_GUARD;
        loop {
            if let Ok(raw) = std::fs::read_to_string(server.state.join("server.pid")) {
                if let Ok(lock) = serde_json::from_str::<serde_json::Value>(&raw) {
                    if let Some(socket) = lock["socketPath"].as_str() {
                        server.socket = socket.into();
                        break;
                    }
                }
            }
            assert!(server.child.try_wait().unwrap().is_none(), "server exited before publishing its lock");
            assert!(Instant::now() < deadline, "server did not publish its lock");
            std::thread::sleep(Duration::from_millis(10));
        }
        server
    }

    fn finish(&mut self) -> String {
        let deadline = Instant::now() + HANG_GUARD;
        let status = loop {
            if let Some(status) = self.child.try_wait().unwrap() { break status; }
            assert!(Instant::now() < deadline, "server did not exit after install changed");
            std::thread::sleep(Duration::from_millis(10));
        };
        let mut stderr = String::new();
        self.child.stderr.take().unwrap().read_to_string(&mut stderr).unwrap();
        assert_eq!(status.code(), Some(0), "{stderr}");
        assert!(!self.state.join("server.pid").exists());
        assert!(!self.socket.exists());
        stderr
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn validation_install_check_removed_executable_stops_server_and_cleans_up() {
    let mut server = Server::start("install-removed-e2e");
    std::fs::remove_file(&server.exe).unwrap();
    let stderr = server.finish();
    let lines: Vec<_> = stderr.lines().collect();
    let removed = lines.iter().position(|line| line.starts_with("[Ting daemon] Install removed (") && line.ends_with(&format!("/{} is gone); exiting so the next session starts a server from the current install.", shared::PROGRAM_NAME))).expect("removed line");
    let path = lines[removed].strip_prefix("[Ting daemon] Install removed (").unwrap().strip_suffix(" is gone); exiting so the next session starts a server from the current install.").unwrap();
    assert!(server.exe.ends_with(path) || std::path::Path::new(path).ends_with(&server.exe) || path.trim_start_matches("/private") == server.exe.to_string_lossy().trim_start_matches("/private"), "{path}");
    assert_eq!(lines.get(removed + 1), Some(&"[Ting daemon] Shutting down (install changed; clients=0)."));
}

fn validation_install_check_replaced_executable_stops_server_and_cleans_up() {
    let mut server = Server::start("install-replaced-e2e");
    let replacement = server.exe.with_extension("new");
    std::fs::write(&replacement, b"different executable").unwrap();
    std::fs::rename(replacement, &server.exe).unwrap();
    let stderr = server.finish();
    let expected = format!("[Ting daemon] Install replaced (this daemon is v{}); exiting so the next session starts a server from the current install.\n[Ting daemon] Shutting down (install changed; clients=0).", env!("CARGO_PKG_VERSION"));
    assert!(stderr.contains(&expected), "{stderr}");
}

#[test]
fn install_change_shutdown() {
    check_cases![
        validation_install_check_removed_executable_stops_server_and_cleans_up,
        validation_install_check_replaced_executable_stops_server_and_cleans_up,
    ];
}
