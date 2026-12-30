// codechi:test rit
use std::process::Child;

pub(super) fn kill_and_reap(child: &mut Child, group: bool) {
    #[cfg(unix)]
    if group {
        if let Ok(pid) = libc::pid_t::try_from(child.id()) {
            // SAFETY: The negative pid names the group led by our still-unreaped child.
            unsafe { libc::kill(-pid, libc::SIGKILL) };
        }
    }
    #[cfg(not(unix))]
    let _ = group;
    let _ = child.kill();
    let _ = child.wait();
}
