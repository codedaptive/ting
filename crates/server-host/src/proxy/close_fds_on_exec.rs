pub(crate) fn close_fds_on_exec(first: libc::c_int, below: libc::c_int) {
    for fd in first..below {
        // SAFETY: F_GETFD takes no argument and reports invalid descriptors by returning -1.
        let flags = unsafe { libc::fcntl(fd, libc::F_GETFD) };
        if flags >= 0 && flags & libc::FD_CLOEXEC == 0 {
            // SAFETY: F_SETFD takes an integer flag word; fcntl is async-signal-safe after fork.
            unsafe { libc::fcntl(fd, libc::F_SETFD, flags | libc::FD_CLOEXEC) };
        }
    }
}
