use super::*;

/// Stops `launcher` and kills each of its children with its process group; returns the children.
pub(super) fn kill_children_of_stopped(launcher: i32) -> Vec<i32> {
    // SAFETY: `launcher` is this process's own unreaped child; SIGSTOP freezes its retries and forks, and a stopped
    // parent cannot reap, so its children's pids cannot be reused before they are killed.
    unsafe {
        libc::kill(launcher, libc::SIGSTOP);
    }
    let children = children_of(launcher);
    children.iter().for_each(|&child| kill_with_group(child));
    children
}

/// The pids whose parent is `parent`, from `ps -A -o pid=,ppid=`.
fn children_of(parent: i32) -> Vec<i32> {
    let Ok(ps) = Command::new("ps")
        .args(["-A", "-o", "pid=,ppid="])
        .stderr(Stdio::null())
        .output()
    else {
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
pub(super) fn kill_with_group(pid: i32) {
    // SAFETY: `pid` is a child of this process's stopped launcher, or a server pid checked just before to run the
    // `ccting` binary under test; it is never the launcher, so the group kill never reaches this test's own group.
    unsafe {
        libc::kill(pid, libc::SIGKILL);
        libc::kill(-pid, libc::SIGKILL);
    }
}

/// The `pid` field of the JSON lock file at `file`, if the file exists and holds one.
pub(super) fn pid_in(file: &Path) -> Option<i32> {
    let lock: Value = serde_json::from_str(&std::fs::read_to_string(file).ok()?).ok()?;
    i32::try_from(lock["pid"].as_i64()?).ok()
}

/// Polls `probe` every 20 ms until it gives a value, or `None` at the hang guard.
pub(super) fn wait_for<T>(mut probe: impl FnMut() -> Option<T>) -> Option<T> {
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
pub(super) fn alive(pid: i32) -> bool {
    // SAFETY: signal 0 only checks that the process or group exists.
    unsafe { libc::kill(pid, 0) == 0 }
}

/// Whether `pid` is alive and its command name (`ps -o comm=`, cut to the kernel's limit) is the `ccting` binary
/// under test's.
pub(super) fn runs_ccting_under_test(pid: i32) -> bool {
    let Ok(ps) = Command::new("ps")
        .args(["-o", "comm=", "-p", &pid.to_string()])
        .stderr(Stdio::null())
        .output()
    else {
        return false;
    };
    let shown = String::from_utf8_lossy(&ps.stdout);
    let command = Path::new(shown.trim()).file_name().unwrap_or_default();
    let ours = Path::new(env!("CARGO_BIN_EXE_ccting-accept"))
        .file_name()
        .unwrap_or_default();
    let cut = |name: &[u8]| name[..name.len().min(COMMAND_NAME_LIMIT)].to_vec();
    alive(pid) && cut(command.as_encoded_bytes()) == cut(ours.as_encoded_bytes())
}
