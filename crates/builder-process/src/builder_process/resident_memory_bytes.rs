#[cfg(target_os = "macos")]
pub(crate) fn resident_memory_bytes() -> u64 {
    use std::mem::{size_of, MaybeUninit};

    let mut info = MaybeUninit::<libc::proc_taskinfo>::uninit();
    let size = size_of::<libc::proc_taskinfo>() as libc::c_int;
    // SAFETY: The aligned task-info buffer is read only after proc_pidinfo fills the entire struct.
    unsafe {
        if libc::proc_pidinfo(libc::getpid(), libc::PROC_PIDTASKINFO, 0, info.as_mut_ptr().cast(), size) != size {
            return 0;
        }
        info.assume_init().pti_resident_size
    }
}

#[cfg(target_os = "linux")]
pub(crate) fn resident_memory_bytes() -> u64 {
    // SAFETY: sysconf accepts the page-size selector and takes no pointers.
    let page_size = unsafe { libc::sysconf(libc::_SC_PAGESIZE) };
    let Ok(page_size) = u64::try_from(page_size) else {
        return 0;
    };
    std::fs::read_to_string("/proc/self/statm")
        .ok()
        .and_then(|statm| statm.split_ascii_whitespace().nth(1)?.parse::<u64>().ok())
        .and_then(|pages| pages.checked_mul(page_size))
        .unwrap_or(0)
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
pub(crate) fn resident_memory_bytes() -> u64 {
    0
}
