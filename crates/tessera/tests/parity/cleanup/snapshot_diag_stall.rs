use std::io::Read;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use super::{clean_command, ShRun};

pub(super) struct StalledStop {
    pub(super) child: Child,
    pub(super) node: Option<u32>,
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

    pub(super) fn finish(&mut self, bound: Duration) -> ShRun {
        let end = Instant::now() + bound;
        let status = loop {
            if let Some(status) = self.child.try_wait().expect("the stop's status is readable") {
                break status;
            }
            assert!(Instant::now() < end, "the stop ran past its {bound:?} hang guard");
            thread::sleep(Duration::from_millis(50));
        };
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

pub(super) fn signal(name: &str, pid: u32) {
    let _ = Command::new("/bin/kill")
        .args([&format!("-{name}"), &pid.to_string()])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}
