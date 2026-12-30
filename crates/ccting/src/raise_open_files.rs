use cli_support::pick_open_files_soft;

pub(crate) fn raise_open_files() {
    let mut limit = libc::rlimit {
        rlim_cur: 0,
        rlim_max: 0,
    };
    // SAFETY: limit is writable storage for one rlimit.
    if unsafe { libc::getrlimit(libc::RLIMIT_NOFILE, &mut limit) } != 0 {
        report_failure();
        return;
    }
    let Some(n) = pick_open_files_soft(limit.rlim_cur as u64, limit.rlim_max as u64, os_cap()) else {
        return;
    };
    limit.rlim_cur = n as libc::rlim_t;
    // SAFETY: limit is initialized and remains readable throughout the call.
    if unsafe { libc::setrlimit(libc::RLIMIT_NOFILE, &limit) } != 0 {
        report_failure();
    }
}

fn report_failure() {
    let err = std::io::Error::last_os_error();
    eprintln!("ccting: could not raise the open-files limit: {err}");
}

#[cfg(target_os = "macos")]
const OPEN_MAX: u64 = 10240;

#[cfg(target_os = "macos")]
fn os_cap() -> Option<u64> {
    Some(max_files_per_proc().unwrap_or(OPEN_MAX))
}

#[cfg(target_os = "macos")]
fn max_files_per_proc() -> Option<u64> {
    let mut value: libc::c_int = 0;
    let mut size = std::mem::size_of_val(&value);
    // SAFETY: the name is NUL-terminated, size matches the writable buffer, and no new value is supplied.
    let result = unsafe {
        libc::sysctlbyname(
            c"kern.maxfilesperproc".as_ptr(),
            std::ptr::from_mut(&mut value).cast(),
            &mut size,
            std::ptr::null_mut(),
            0,
        )
    };
    (result == 0 && value > 0).then_some(value as u64)
}

#[cfg(not(target_os = "macos"))]
fn os_cap() -> Option<u64> {
    None
}
