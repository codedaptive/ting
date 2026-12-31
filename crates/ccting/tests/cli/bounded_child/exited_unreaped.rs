// codechi:test rit
use std::io;
use std::process::Child;

pub(super) fn exited_unreaped(child: &mut Child) -> io::Result<bool> {
    #[cfg(not(unix))]
    return child.try_wait().map(|status| status.is_some());

    #[cfg(unix)]
    loop {
        // SAFETY: An all-zero siginfo_t is valid and leaves the pid zero if no exit is reported.
        let mut info: libc::siginfo_t = unsafe { std::mem::zeroed() };
        // SAFETY: info is writable, and WNOWAIT preserves the child's pid until we reap it.
        let result = unsafe {
            libc::waitid(
                libc::P_PID,
                child.id() as libc::id_t,
                &mut info,
                libc::WEXITED | libc::WNOHANG | libc::WNOWAIT,
            )
        };
        if result == 0 {
            #[cfg(target_vendor = "apple")]
            return Ok(info.si_pid != 0);
            #[cfg(not(target_vendor = "apple"))]
            // SAFETY: waitid supplies child status, with a zeroed pid when no child exited.
            return Ok(unsafe { info.si_pid() } != 0);
        }
        let error = io::Error::last_os_error();
        if error.kind() != io::ErrorKind::Interrupted {
            return Err(error);
        }
    }
}
