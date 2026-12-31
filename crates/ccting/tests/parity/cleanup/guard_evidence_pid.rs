//! Direct ps metadata, never signal authority. Its allowance begins after the registry lock; an in-flight slot
//! records its exclusive off-lock owner. Failed inspections return their Child so teardown can reap them.
//! Uses unsafe only for libc kill(pid, 0): empty ps output needs kernel ESRCH corroboration, not exit-code guessing.
use std::io::Read;
use std::path::Path;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use super::guard_registry;

pub fn guard_evidence_pid(root: &Path, pid: u32, deadline: Instant) -> Result<String, String> {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    let target = i32::try_from(pid)
        .ok()
        .filter(|pid| *pid > 0)
        .ok_or("invalid evidence pid")?;
    let allowance = deadline.saturating_duration_since(Instant::now());
    let mut fixtures = guard_registry().lock().unwrap_or_else(|e| e.into_inner());
    // Exclude registry contention without renewing allowance spent before entering this call.
    let deadline = Instant::now() + allowance;
    let fixture = fixtures.entry(root.to_path_buf()).or_default();
    if fixture.in_teardown {
        return Err("metadata refused: teardown in progress".to_string());
    }
    if allowance.is_zero() {
        return Err("metadata phase observation deadline exceeded".to_string());
    }
    let token = NEXT
        .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |next| next.checked_add(1))
        .map_err(|_| "metadata inspection tokens exhausted")?;
    // Allocate the return slot before spawn; None means its registered inspector owns the Child off-lock.
    let slot = fixture.inspections.entry(token).or_default();
    *slot = match Command::new("/bin/ps")
        .args([
            "-o", "ppid=", "-o", "pgid=", "-o", "stat=", "-o", "lstart=", "-p", &pid.to_string(),
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
    {
        Ok(child) => Some(child),
        Err(error) => {
            fixture.inspections.remove(&token);
            return Err(format!("cannot start metadata ps: {error}"));
        }
    };
    let mut child = slot.take().ok_or("metadata inspection has no child")?;
    drop(fixtures);
    let status = poll(&mut child, deadline);
    let mut fixtures = guard_registry().lock().unwrap_or_else(|e| e.into_inner());
    let fixture = fixtures.entry(root.to_path_buf()).or_default();
    let status = match status {
        Ok(status) => {
            fixture.inspections.remove(&token);
            status
        }
        Err(error) => {
            // Returning to our slot is allowed under the mark: teardown is waiting for this exact owner.
            fixture.inspections.insert(token, Some(child));
            return Err(error);
        }
    };
    drop(fixtures);
    metadata(&mut child, target, status)
}

fn poll(child: &mut Child, deadline: Instant) -> Result<ExitStatus, String> {
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return Ok(status),
            Ok(None) if Instant::now() < deadline => std::thread::sleep(Duration::from_millis(5)),
            result => {
                let pid = child.id();
                let kill = child.kill();
                let reaped = child.try_wait();
                return Err(format!("metadata ps {pid} unfinished: {result:?}; kill={kill:?}; reap={reaped:?}"));
            }
        }
    }
}

fn metadata(child: &mut Child, target: i32, status: ExitStatus) -> Result<String, String> {
    let mut stdout = Vec::new();
    let mut stderr = Vec::new();
    // ps is direct, with no descendant pipe writers. Read only after its exit, capped in bytes.
    if let Some(pipe) = child.stdout.take() {
        pipe.take(1024)
            .read_to_end(&mut stdout)
            .map_err(|e| format!("metadata stdout: {e}"))?;
    }
    if let Some(pipe) = child.stderr.take() {
        pipe.take(256)
            .read_to_end(&mut stderr)
            .map_err(|e| format!("metadata stderr: {e}"))?;
    }
    let text = String::from_utf8(stdout).map_err(|e| format!("metadata encoding: {e}"))?;
    if status.success() && !text.trim().is_empty() {
        return Ok(text.trim().to_string());
    }
    // SAFETY: positive checked pid and signal zero inspect existence only; no process is signalled.
    let returned = unsafe { libc::kill(target, 0) };
    let errno = if returned == -1 {
        std::io::Error::last_os_error().raw_os_error()
    } else {
        None
    };
    if text.trim().is_empty() && status.code() == Some(1) && errno == Some(libc::ESRCH) {
        return Ok(format!("absent errno={}", libc::ESRCH));
    }
    Err(format!(
        "metadata ps status={status}; kernel={returned} errno={errno:?}; stderr={}",
        String::from_utf8_lossy(&stderr)
            .chars()
            .take(120)
            .collect::<String>()
    ))
}
