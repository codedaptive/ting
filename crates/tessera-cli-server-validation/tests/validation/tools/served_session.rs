//! `ServedSession`: `ccting serve --mcp` (the binary under test) run as a host runs it, out of process, with
//! the test's own state dir (`CCTING_STATE_DIR`). The launcher is the proxy: it starts that state dir's machine server, which
//! runs the `ccting` binary under test as its builder, and pipes the session to it. The launcher's stderr goes to
//! `launcher.stderr` beside the state dir, so it can be read after the calls without a pipe filling.
//!
//! `start` waits for the server to publish `<state>/server.pid` before the first request, and keeps its pid.
//! The launcher is reaped before the state guard stops its detached server and builders.

mod cleanup;
use cleanup::*;

use std::fs::File;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use crate::process::{ManagedChild, State};
use std::sync::mpsc::{channel, Receiver};
use std::time::{Duration, Instant};

use serde_json::{json, Value};
use ::server_core_allowlist::allowlist::MCP_TOOLS_ENV;
use ::server_core_wire::serve_env::{DAEMON_INTERNAL_ENV, HOST_PPID_ENV};

// Bounds the waits for `server.pid`, for replies and for the cleanup: a hang guard under machine load, not a bound
// under test.
const HANG_GUARD: Duration = Duration::from_secs(60);

/// One `serve --mcp` launcher, initialized, with its stdout lines and the server it started.
pub struct ServedSession {
    launcher: ManagedChild,
    _guard: State,
    replies: Receiver<String>,
    state: PathBuf,
    stderr: PathBuf,
    server: Option<i32>,
}

impl ServedSession {
    /// Starts the launcher in `launch_dir` over the state dir `state`, waits for its server's `server.pid`, and
    /// answers its `initialize` (id 0).
    pub fn start(launch_dir: &Path, state: &Path) -> ServedSession {
        let stderr = state.with_file_name("launcher.stderr");
        let (lines, replies) = channel();
        let guard = State::new(state);
        let launcher = ManagedChild(Command::new(env!("CARGO_BIN_EXE_ccting-accept"))
            .args(["serve", "--mcp"])
            .current_dir(launch_dir)
            .env("CCTING_STATE_DIR", state)
            .env("CCTING_NO_WATCHDOG", "1")
            .env_remove("CCTING_NO_DAEMON")
            .env_remove(DAEMON_INTERNAL_ENV)
            .env_remove(MCP_TOOLS_ENV)
            .env_remove(HOST_PPID_ENV)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(File::create(&stderr).unwrap())
            .spawn()
            .unwrap());
        // The session owns the launcher before anything else can panic, so its drop always stops it.
        let mut session = ServedSession {
            launcher,
            _guard: guard,
            replies,
            state: state.to_path_buf(),
            stderr,
            server: None,
        };
        let stdout = session.launcher.0.stdout.take().unwrap();
        std::thread::spawn(move || {
            for line in BufReader::new(stdout).lines().map_while(Result::ok) {
                let _ = lines.send(line);
            }
        });
        let lock = session.state.join("server.pid");
        let launcher = session.launcher_pid();
        session.server = wait_for(|| {
            pid_in(&lock).filter(|&pid| Some(pid) != launcher && crate::process::stop_servers::servers_of(&session.state).contains(&pid))
        });
        assert!(session.server.is_some(), "the server publishes server.pid");
        let params = json!({"protocolVersion": "2025-11-25", "capabilities": {}});
        session.request(0, "initialize", params);
        session
    }

    /// Sends one `tools/call` of `tool` (the name the server registers it under) and returns the answer's text; the
    /// answer must not be an error.
    pub fn call_text(&mut self, id: u64, tool: &str, arguments: Value) -> String {
        let reply = self.request(
            id,
            "tools/call",
            json!({"name": tool, "arguments": arguments}),
        );
        assert_ne!(reply["result"]["isError"], json!(true), "{reply}");
        reply["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .to_string()
    }

    /// Asserts the answers came from the machine server: `server.pid` still names the server `start` found, a live
    /// process of the `ccting` binary under test other than the launcher, and the launcher never said it serves the
    /// session in-process.
    pub fn assert_served_by_the_server(&self) {
        let server =
            pid_in(&self.state.join("server.pid")).expect("the server published server.pid");
        assert_eq!(
            Some(server),
            self.server,
            "server.pid names the server start found"
        );
        assert!(
            crate::process::stop_servers::servers_of(&self.state).contains(&server),
            "server pid {server} is alive and runs the ccting binary under test"
        );
        assert_ne!(
            Some(server),
            self.launcher_pid(),
            "the server is not the launcher"
        );
        let errors = std::fs::read_to_string(&self.stderr).unwrap();
        assert!(
            !errors.lines().any(|line| line.contains("in-process")),
            "{errors}"
        );
    }

    fn launcher_pid(&self) -> Option<i32> {
        i32::try_from(self.launcher.0.id()).ok()
    }

    fn request(&mut self, id: u64, method: &str, params: Value) -> Value {
        let line = json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params});
        writeln!(self.launcher.0.stdin.as_mut().unwrap(), "{line}").unwrap();
        let answer = self
            .replies
            .recv_timeout(HANG_GUARD)
            .unwrap_or_else(|_| panic!("no reply to request {id} within the hang guard"));
        let reply: Value = serde_json::from_str(&answer).unwrap();
        assert_eq!(reply["id"], json!(id), "{reply}");
        reply
    }
}
