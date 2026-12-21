// codechi:test zut
use super::close_fds_on_exec;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};

#[test]
fn marks_only_the_pipe_in_range_for_close_on_exec() {
    let pipe = || {
        let mut ends = [-1; 2];
        // SAFETY: pipe writes two integers and transfers ownership of both fds on success.
        unsafe {
            assert_eq!(libc::pipe(ends.as_mut_ptr()), 0);
            ends.map(|fd| OwnedFd::from_raw_fd(fd))
        }
    };
    let cloexec = |fd: &OwnedFd| {
        // SAFETY: the borrowed fd stays open and F_GETFD takes no argument.
        let flags = unsafe { libc::fcntl(fd.as_raw_fd(), libc::F_GETFD) };
        assert!(flags >= 0);
        flags & libc::FD_CLOEXEC
    };
    let inside = pipe();
    let outside = pipe();
    assert_eq!(inside.each_ref().map(cloexec), [0; 2]);
    assert_eq!(outside.each_ref().map(cloexec), [0; 2]);

    let mut range = inside.each_ref().map(AsRawFd::as_raw_fd);
    range.sort_unstable();
    let [lo, hi] = range;
    if hi == lo + 1 {
        close_fds_on_exec(lo, hi + 1);
    } else {
        close_fds_on_exec(lo, lo + 1);
        close_fds_on_exec(hi, hi + 1);
    }

    assert_eq!(inside.each_ref().map(cloexec), [libc::FD_CLOEXEC; 2]);
    assert_eq!(outside.each_ref().map(cloexec), [0; 2]);
}
