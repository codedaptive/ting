use std::process::Command;
use std::thread;
use std::time::Duration;

use super::snapshot_diag_stall::{signal, StalledStop};

impl StalledStop {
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
}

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
