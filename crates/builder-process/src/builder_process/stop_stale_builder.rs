use std::path::Path;
use std::time::{Duration, Instant};

use super::reclaimed_holder_fault::reclaimed_holder_fault;
use super::state_lock::BUILDER_LOCK_FILE;
use host_lock::fault_log::FaultLog;
use host_lock::lockfile::{is_process_alive, process_start_time, remove_lock_if_unchanged, snapshot_lock};

const STOP_WAIT: Duration = Duration::from_secs(10);
const POLL: Duration = Duration::from_millis(50);

pub fn stop_stale_builder(state_dir: &Path) -> Result<Option<u32>, String> {
    stop_holder(&state_dir.join(BUILDER_LOCK_FILE), None)
}

pub(super) fn stop_holder(path: &Path, reclaim: Option<&dyn FaultLog>) -> Result<Option<u32>, String> {
    let Some(lock) = snapshot_lock(path).map_err(|e| format!("cannot read {}: {e}", path.display()))? else {
        return Ok(None);
    };
    let holder = holder_record(&lock.raw, std::process::id());
    let Some((pid, start)) = holder.clone().filter(|(pid, start)| alive(*pid, start.as_deref())) else {
        if let Some(log) = reclaim {
            reclaimed_holder_fault(log, path, holder.is_some(), remove_lock_if_unchanged(path, &lock));
        }
        return Ok(None);
    };
    for force in [false, true] {
        if !confirmed(pid, start.as_deref()) {
            return Err(format!("cannot confirm index builder identity for pid {pid}; leaving process and lock alone"));
        }
        if let Err(error) = signal(pid, force) {
            if alive(pid, start.as_deref()) {
                return Err(format!("cannot stop index builder {pid}: {error}"));
            }
        }
        if wait_for_exit(pid, start.as_deref()) {
            remove_lock_if_unchanged(path, &lock);
            return Ok(Some(pid));
        }
    }
    Err(format!("index builder {pid} did not exit"))
}

pub(super) fn holder_record(raw: &str, own_pid: u32) -> Option<(u32, Option<String>)> {
    let record: serde_json::Value = serde_json::from_str(raw).ok()?;
    let pid = u32::try_from(record.get("pid")?.as_u64()?).ok()?;
    if pid == 0 || pid == own_pid {
        return None;
    }
    Some((pid, record.get("startTime").and_then(|v| v.as_str()).map(str::to_owned)))
}

fn alive(pid: u32, start: Option<&str>) -> bool {
    is_process_alive(pid) && !matches!((start, process_start_time(pid)), (Some(then), Some(now)) if then != now)
}

fn confirmed(pid: u32, start: Option<&str>) -> bool {
    if let (Some(then), Some(now)) = (start, process_start_time(pid)) {
        return then == now;
    }
    let Ok(exe) = std::env::current_exe() else { return false };
    let Some(name) = exe.file_name().and_then(|name| name.to_str()) else { return false };
    same_image(pid, name)
}

#[cfg(unix)]
fn same_image(pid: u32, name: &str) -> bool {
    std::process::Command::new("ps")
        .args(["-o", "comm=", "-p", &pid.to_string()])
        .output()
        .is_ok_and(|out| out.status.success()
            && Path::new(String::from_utf8_lossy(&out.stdout).trim()).file_name() == Some(name.as_ref()))
}

#[cfg(windows)]
fn same_image(pid: u32, name: &str) -> bool {
    std::process::Command::new("tasklist.exe")
        .args(["/FI", &format!("PID eq {pid}"), "/FO", "CSV", "/NH"])
        .output()
        .is_ok_and(|out| out.status.success() && matches_image(&out.stdout, pid, name))
}

#[cfg(any(windows, test))]
pub(super) fn matches_image(output: &[u8], pid: u32, name: &str) -> bool {
    let prefix = format!(r#""{name}","{pid}","#);
    output.trim_ascii_start().get(..prefix.len()).is_some_and(|row| row.eq_ignore_ascii_case(prefix.as_bytes()))
}

fn wait_for_exit(pid: u32, start: Option<&str>) -> bool {
    let deadline = Instant::now() + STOP_WAIT;
    while alive(pid, start) {
        #[cfg(unix)]
        if zombie(pid) {
            return true;
        }
        if Instant::now() >= deadline {
            return false;
        }
        std::thread::sleep(POLL);
    }
    true
}

#[cfg(unix)]
fn zombie(pid: u32) -> bool {
    std::process::Command::new("ps")
        .args(["-o", "stat=", "-p", &pid.to_string()])
        .output()
        .is_ok_and(|out| out.status.success() && out.stdout.trim_ascii_start().starts_with(b"Z"))
}

#[cfg(unix)]
fn signal(pid: u32, force: bool) -> std::io::Result<()> {
    let pid = libc::pid_t::try_from(pid).map_err(std::io::Error::other)?;
    let signal = if force { libc::SIGKILL } else { libc::SIGTERM };
    if unsafe { libc::kill(pid, signal) } == 0 {
        Ok(())
    } else {
        Err(std::io::Error::last_os_error())
    }
}

#[cfg(windows)]
fn signal(pid: u32, _: bool) -> std::io::Result<()> {
    let exe = std::env::current_exe()?;
    let name = exe.file_name().and_then(|name| name.to_str())
        .ok_or_else(|| std::io::Error::other("cannot identify the builder executable"))?;
    let out = std::process::Command::new("taskkill.exe")
        .args(["/F", "/PID", &pid.to_string(), "/FI", &format!("IMAGENAME eq {name}")])
        .output()?;
    if out.status.success() {
        Ok(())
    } else {
        Err(std::io::Error::other(String::from_utf8_lossy(&out.stderr).into_owned()))
    }
}
