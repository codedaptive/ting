use crate::bounded_child::bounded_child_wait;
use crate::bounded_output::{try_bounded_output, LIMIT};

use std::fs::File;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{channel, Receiver};
use std::time::{Duration, Instant};

use serde_json::{json, Value};
use ::server_core::allowlist::MCP_TOOLS_ENV;
use ::server_core::serve_env::{DAEMON_INTERNAL_ENV, HOST_PPID_ENV};


// Bounds the waits for `server.pid`, for replies and for the cleanup: a hang guard under machine load, not a bound
// under test.
const HANG_GUARD: Duration = Duration::from_secs(60);

// Kernel command names omit the terminating NUL: macOS MAXCOMLEN and Linux TASK_COMM_LEN - 1.
#[cfg(target_os = "macos")]
const COMMAND_NAME_LIMIT: usize = 16;
#[cfg(target_os = "linux")]
const COMMAND_NAME_LIMIT: usize = 15;

/// One `serve --mcp` launcher, initialized, with its stdout lines and the server it started.
pub struct ServedSession {
    launcher: Child,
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
        let launcher = Command::new(env!("CARGO_BIN_EXE_ccting"))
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
            .unwrap();
        // The session owns the launcher before anything else can panic, so its drop always stops it.
        let mut session = ServedSession {
            launcher,
            replies,
            state: state.to_path_buf(),
            stderr,
            server: None,
        };
        let stdout = session.launcher.stdout.take().unwrap();
        std::thread::spawn(move || {
            for line in BufReader::new(stdout).lines().map_while(Result::ok) {
                let _ = lines.send(line);
            }
        });
        let lock = session.state.join("server.pid");
        let launcher = session.launcher_pid();
        session.server = wait_for(|| {
            pid_in(&lock).filter(|&pid| Some(pid) != launcher && runs_ccting_under_test(pid))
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
            runs_ccting_under_test(server),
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
        i32::try_from(self.launcher.id()).ok()
    }

    fn request(&mut self, id: u64, method: &str, params: Value) -> Value {
        let line = json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params});
        writeln!(self.launcher.stdin.as_mut().unwrap(), "{line}").unwrap();
        let answer = self
            .replies
            .recv_timeout(HANG_GUARD)
            .unwrap_or_else(|_| panic!("no reply to request {id} within the hang guard"));
        let reply: Value = serde_json::from_str(&answer).unwrap();
        assert_eq!(reply["id"], json!(id), "{reply}");
        reply
    }
}

impl Drop for ServedSession {
    fn drop(&mut self) {
        let killed = match (self.launcher.try_wait(), self.launcher_pid()) {
            (Ok(None), Some(launcher)) => kill_children_of_stopped(launcher),
            _ => self
                .server
                .or_else(|| pid_in(&self.state.join("server.pid")))
                .filter(|&server| runs_ccting_under_test(server))
                .map(|server| {
                    kill_with_group(server);
                    vec![server]
                })
                .unwrap_or_default(),
        };
        let _ = self.launcher.kill();
        if let Ok(None) = self.launcher.try_wait() {
            let _ = bounded_child_wait(
                &mut self.launcher,
                "ccting serve --mcp",
                &self.state,
                LIMIT,
                &mut String::new,
            );
        }
        let _ = wait_for(|| (!killed.iter().any(|&pid| alive(pid) || alive(-pid))).then_some(()));
    }
}

/// Stops `launcher` and kills each of its children with its process group; returns the children.
fn kill_children_of_stopped(launcher: i32) -> Vec<i32> {
    // SAFETY: `launcher` is this process's own unreaped child; SIGSTOP freezes its retries and forks, and a stopped
    // parent cannot reap, so its children's pids cannot be reused before they are killed.
    unsafe {
        libc::kill(launcher, libc::SIGSTOP);
    }
    let children = children_of(launcher);
    children.iter().for_each(|&child| kill_with_group(child));
    children
}

fn children_of(parent: i32) -> Vec<i32> {
    let Ok(ps) = try_bounded_output(
        Command::new("ps").args(["-A", "-o", "pid=,ppid="]),
        None,
        LIMIT,
    ) else {
        return Vec::new();
    };
    String::from_utf8_lossy(&ps.stdout)
        .lines()
        .filter_map(|row| {
            let mut columns = row.split_whitespace().map(str::parse::<i32>);
            match (columns.next(), columns.next()) {
                (Some(Ok(pid)), Some(Ok(ppid))) if ppid == parent => Some(pid),
                _ => None,
            }
        })
        .collect()
}

/// SIGKILLs `pid`, then its process group; a pid that leads no group makes the group kill fail harmlessly.
fn kill_with_group(pid: i32) {
    // SAFETY: `pid` is a child of this process's stopped launcher, or a server pid checked just before to run the
    // `ccting` binary under test; it is never the launcher, so the group kill never reaches this test's own group.
    unsafe {
        libc::kill(pid, libc::SIGKILL);
        libc::kill(-pid, libc::SIGKILL);
    }
}

/// The `pid` field of the JSON lock file at `file`, if the file exists and holds one.
fn pid_in(file: &Path) -> Option<i32> {
    let lock: Value = serde_json::from_str(&std::fs::read_to_string(file).ok()?).ok()?;
    i32::try_from(lock["pid"].as_i64()?).ok()
}

/// Polls `probe` every 20 ms until it gives a value, or `None` at the hang guard.
fn wait_for<T>(mut probe: impl FnMut() -> Option<T>) -> Option<T> {
    let deadline = Instant::now() + HANG_GUARD;
    loop {
        if let Some(found) = probe() {
            return Some(found);
        }
        if Instant::now() >= deadline {
            return None;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// Whether the process (or, for a negative `pid`, the process group) exists; a zombie still counts.
fn alive(pid: i32) -> bool {
    // SAFETY: signal 0 only checks that the process or group exists.
    unsafe { libc::kill(pid, 0) == 0 }
}

fn runs_ccting_under_test(pid: i32) -> bool {
    let Ok(ps) = try_bounded_output(
        Command::new("ps").args(["-o", "comm=", "-p", &pid.to_string()]),
        None,
        LIMIT,
    ) else {
        return false;
    };
    let shown = String::from_utf8_lossy(&ps.stdout);
    let command = Path::new(shown.trim()).file_name().unwrap_or_default();
    let ours = Path::new(env!("CARGO_BIN_EXE_ccting"))
        .file_name()
        .unwrap_or_default();
    let cut = |name: &[u8]| name[..name.len().min(COMMAND_NAME_LIMIT)].to_vec();
    alive(pid) && cut(command.as_encoded_bytes()) == cut(ours.as_encoded_bytes())
}
