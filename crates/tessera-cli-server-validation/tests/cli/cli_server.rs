//! Machine server fixture and catch-up startup shared by CLI and server tests.
use crate::catch_up_ends::catch_up_ends;
use crate::wait_for_catch_up::wait_for_catch_up;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant};

pub(crate) struct Server {
    pub(crate) state: PathBuf,
    /// The folder `outside_root` made for `state`, removed after `drop` has stopped the server.
    _state_dir: Option<::shared::test_support::TempDir>,
}

impl Server {
    pub(crate) fn new(state: PathBuf) -> Self {
        Self {
            state,
            _state_dir: None,
        }
    }

    /// A server whose state folder is a fresh temp folder of its own, outside every fixture root. A state folder
    /// inside a root the server holds keeps that root's watcher busy: the builder renews its drain lease there every
    /// second by writing and renaming a file, each event queues a whole-root watch-sync job, and each such job sets
    /// the index's incomplete mark while it runs, so an answer read after the catch-up can still say "did not
    /// finish". Use it wherever the server holds a root its state would otherwise sit in.
    pub(crate) fn outside_root() -> Self {
        let dir = ::shared::test_support::TempDir::new("cli-server-state");
        Self {
            state: dir.path.clone(),
            _state_dir: Some(dir),
        }
    }

    pub(crate) fn command(&self, cwd: &Path) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_ccting-accept"));
        command
            .current_dir(cwd)
            .env("CCTING_STATE_DIR", &self.state)
            // Blast runs in the daemon. Model Jin being absent from the very first launch,
            // including the unsandboxed warm-up, so it cannot discover an installed ccjin.
            .env("CCTING_JIN", "/dev/null/ccjin")
            .env("CCTING_NO_WATCHDOG", "1")
            .env("CCTING_PPID_POLL_MS", "0")
            .env_remove("CCTING_NO_DAEMON")
            .env_remove("CCTING_MCP_TOOLS");
        command
    }
}

impl Drop for Server {
    /// Stops this test's machine server, waiting at most 60 seconds for `daemon --stop`; one that hangs is killed
    /// and fails the test instead of hanging it (when the test has not already failed).
    fn drop(&mut self) {
        let mut child = self
            .command(std::env::temp_dir().as_path())
            .args(["daemon", "--stop"])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("start daemon --stop");
        let deadline = Instant::now() + Duration::from_secs(60);
        while child.try_wait().expect("poll daemon --stop").is_none() {
            if Instant::now() >= deadline {
                let _ = child.kill();
                let _ = child.wait();
                // A test already failing is unwinding: a second panic would abort the whole binary.
                if !std::thread::panicking() {
                    panic!("daemon --stop did not exit within 60 seconds");
                }
                return;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    }
}

/// Runs `args` from `cwd` as the call that starts `server` and has its builder hold the index under `root`, then
/// waits for the catch-up that hold queued (`wait_for_catch_up`), so what is read next is read from a settled index.
/// The tests pass a tool-form call (`suspects`, `explore`, `node` text). Returns the call's output.
pub(crate) fn started(server: &Server, cwd: &Path, root: &Path, args: &[&str]) -> Output {
    let before = catch_up_ends(&server.state, root).len();
    let output = server.command(cwd).args(args).output().unwrap();
    assert!(output.status.success(), "starting {args:?}: {}", String::from_utf8_lossy(&output.stderr));
    wait_for_catch_up(&server.state, root, before);
    output
}
