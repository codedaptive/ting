//! Whether a held lookup's Node script installed under `root` still runs. Free lookups exec `/bin/ps` without naming
//! this script, so this helper does not detect those processes.
use std::path::Path;
use std::process::Command;

pub fn ps_shim_running(root: &Path) -> bool {
    let script = root.join("shim/ps_shim.mjs").display().to_string();
    // output() pipes pgrep's PID lines: inherited, they would reach the test run's real stdout.
    Command::new("pgrep")
        .args(["-f", script.as_str()])
        .output()
        .expect("pgrep runs")
        .status
        .success()
}
