//! Register creation ownership atomically; a marked root refuses a spawn before any process is started.
use std::io;
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

use super::{guard_registry, GuardProcess};

pub(super) fn guard_spawn_registered(
    root: &Path,
    command: &mut Command,
    reap_on_exit: bool,
) -> io::Result<(u32, u64)> {
    static NEXT_TOKEN: AtomicU64 = AtomicU64::new(1);
    // Never reuse a token, even after a failed spawn: stale waiters must not select later entries.
    let token = NEXT_TOKEN
        .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |next| next.checked_add(1))
        .map_err(|_| io::Error::other("fixture creation tokens exhausted"))?;
    let mut fixtures = guard_registry().lock().unwrap_or_else(|e| e.into_inner());
    let fixture = fixtures.entry(root.to_path_buf()).or_default();
    if fixture.in_teardown {
        return Err(io::Error::other("fixture teardown in progress"));
    }
    // Reserve before spawn: inserting the returned Child cannot allocate or leave a registration gap.
    fixture.processes.reserve(1);
    let child = command.process_group(0).spawn()?;
    let pid = child.id();
    fixture.processes.push(GuardProcess {
        child,
        expected: pid,
        token,
        reap_on_exit,
        status: None,
    });
    Ok((pid, token))
}
