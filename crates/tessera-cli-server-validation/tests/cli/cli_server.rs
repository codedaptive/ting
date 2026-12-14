//! Machine server fixture and catch-up startup shared by CLI and server tests.
use crate::catch_up_ends::catch_up_ends;
use crate::wait_for_catch_up::wait_for_catch_up;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

pub(crate) struct Server {
    pub(crate) state: PathBuf,
    guard: crate::process::State,
    /// The folder `outside_root` made for `state`, removed after `drop` has stopped the server.
    _state_dir: Option<::shared::test_support::TempDir>,
}

impl Server {
    pub(crate) fn new(state: PathBuf) -> Self {
        Self {
            guard: crate::process::State::new(&state),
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
            guard: crate::process::State::new(&dir.path),
            state: dir.path.clone(),
            _state_dir: Some(dir),
        }
    }

    pub(crate) fn command(&self, cwd: &Path) -> Command {
        let mut command = self.guard.command(cwd);
        command
            // Blast runs in the daemon. Model Jin being absent from the very first launch,
            // including the unsandboxed warm-up, so it cannot discover an installed ccjin.
            .env("CCTING_JIN", "/dev/null/ccjin")
            .env_remove("CCTING_MCP_TOOLS");
        command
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
