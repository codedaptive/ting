//! A `tool/tool.sh fork stop` the test owns as a child, so it can stall the stop's Node process (stop_owned.mjs) with
//! SIGSTOP mid-lookup. Drop always sends SIGCONT first, then kills and reaps a stop still running, so a failed
//! assertion or an unwind never leaves a stopped or orphaned stop behind.
use std::io::Read;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use crate::cleanup::{clean_command, ShRun};

pub(super) struct StalledStop {
    child: Child,
    node: Option<u32>,
}

impl StalledStop {
    pub(super) fn spawn(script: &Path, args: &[&str], env: &[(String, String)]) -> Self {
        let child = clean_command("sh", env)
            .arg(script)
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("sh runs");
        Self { child, node: None }
    }

    /// SIGSTOPs the stop's Node process, holds it stopped for `stall`, then SIGCONTs it. Returns whether `ps` saw it
    /// stopped (state T) before the hold, so a stop that ended before the signal cannot pass as stalled.
    pub(super) fn stall(&mut self, stall: Duration) -> bool {
        let node = stop_owned_pid(self.child.id())
            .expect("the stop's own pid or a descendant runs stop_owned.mjs");
        self.node = Some(node);
        signal("STOP", node);
        let stopped = ps_field("stat", node).starts_with('T');
        thread::sleep(stall);
        signal("CONT", node);
        stopped
    }

    /// Waits up to `bound` for the stop to exit and returns what it printed; past the bound it panics, and Drop kills it.
    pub(super) fn finish(&mut self, bound: Duration) -> ShRun {
        let end = Instant::now() + bound;
        let status = loop {
            if let Some(status) = self.child.try_wait().expect("the stop's status is readable") {
                break status;
            }
            assert!(Instant::now() < end, "the stop ran past its {bound:?} hang guard");
            thread::sleep(Duration::from_millis(50));
        };
        // Reaped: its pid may be reused, so Drop must not signal it again.
        self.node = None;
        let mut stdout = String::new();
        let mut stderr = String::new();
        if let Some(mut pipe) = self.child.stdout.take() {
            pipe.read_to_string(&mut stdout).expect("the stop's stdout is readable");
        }
        if let Some(mut pipe) = self.child.stderr.take() {
            pipe.read_to_string(&mut stderr).expect("the stop's stderr is readable");
        }
        ShRun {
            code: status.code().unwrap_or(-1),
            stdout,
            stderr,
        }
    }
}

impl Drop for StalledStop {
    fn drop(&mut self) {
        if let Some(node) = self.node {
            signal("CONT", node);
        }
        if matches!(self.child.try_wait(), Ok(None)) {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }
}

/// tool.sh and fork.sh exec into `env`, which execs Node, so the owned child's pid is normally stop_owned's own.
/// Should a shell in that chain ever fork instead, the descendants are searched breadth-first by command line.
fn stop_owned_pid(root: u32) -> Option<u32> {
    let mut queue = vec![root];
    while !queue.is_empty() {
        let pid = queue.remove(0);
        if ps_field("command", pid).contains("stop_owned.mjs") {
            return Some(pid);
        }
        let children = Command::new("/usr/bin/pgrep")
            .args(["-P", &pid.to_string()])
            .output()
            .expect("pgrep runs");
        queue.extend(
            String::from_utf8_lossy(&children.stdout)
                .split_whitespace()
                .filter_map(|word| word.parse::<u32>().ok()),
        );
    }
    None
}

fn ps_field(field: &str, pid: u32) -> String {
    let out = Command::new("/bin/ps")
        .args(["-o", &format!("{field}="), "-p", &pid.to_string()])
        .output()
        .expect("ps runs");
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

fn signal(name: &str, pid: u32) {
    let _ = Command::new("/bin/kill")
        .args([&format!("-{name}"), &pid.to_string()])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}
