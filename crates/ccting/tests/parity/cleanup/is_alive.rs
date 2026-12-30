//! Whether a process is running. A zombie (exited, not yet reaped) counts as gone.
use std::process::Command;

pub fn is_alive(pid: u32) -> bool {
    let pid = pid.to_string();
    let out = Command::new("ps")
        .args(["-o", "stat=", "-p", pid.as_str()])
        .output()
        .expect("ps runs");
    let text = String::from_utf8_lossy(&out.stdout);
    let stat = text.trim();
    !stat.is_empty() && !stat.starts_with('Z')
}
