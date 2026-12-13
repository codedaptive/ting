//! A detached sleep holding `files` open: the parent `sh` opens them before the fork, so the sleep has them from
//! its first instant, and the parent exits, so the sleep is never this test's zombie. The test's `Leftovers` kills it.
use std::process::Command;

pub fn detached_holder(files: &[String]) -> u32 {
    let opens: Vec<String> = files.iter().enumerate().map(|(i, f)| format!("{}<'{f}'", i + 3)).collect();
    let script = format!("exec {}; sleep 120 >/dev/null 2>&1 </dev/null & echo $!", opens.join(" "));
    let out = Command::new("sh").args(["-c", &script]).output().expect("sh starts a sleep");
    String::from_utf8_lossy(&out.stdout).trim().parse().expect("sh printed the sleep's pid")
}
