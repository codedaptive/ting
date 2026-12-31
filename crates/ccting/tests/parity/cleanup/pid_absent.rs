use super::guard_probe_classify;

pub fn pid_absent(pid: u32) -> bool {
    let target = libc::pid_t::try_from(pid).expect("a pid fits pid_t");
    // SAFETY: signal zero on a positive checked pid inspects existence only; no process is signalled.
    if unsafe { libc::kill(target, 0) } == 0 {
        return false;
    }
    guard_probe_classify(std::io::Error::last_os_error().raw_os_error()).unwrap_or(false)
}
