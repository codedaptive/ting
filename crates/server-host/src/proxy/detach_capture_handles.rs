// SAFETY: Only Win32 exposes the inheritance bit. These calls borrow the standard handles without closing them.
use super::capture_handles::capture_handles;
use std::os::windows::io::{AsRawHandle, RawHandle};
use std::sync::{Mutex, MutexGuard, PoisonError};

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetHandleInformation(handle: RawHandle, flags: *mut u32) -> i32;
    fn SetHandleInformation(handle: RawHandle, mask: u32, flags: u32) -> i32;
}

const HANDLE_FLAG_INHERIT: u32 = 1;

struct RestoreInheritance {
    handles: Vec<RawHandle>,
    _lock: MutexGuard<'static, ()>,
}

impl Drop for RestoreInheritance {
    fn drop(&mut self) {
        for &handle in &self.handles {
            unsafe { SetHandleInformation(handle, HANDLE_FLAG_INHERIT, HANDLE_FLAG_INHERIT) };
        }
    }
}

pub(super) fn detach_capture_handles() -> std::io::Result<impl Drop> {
    use std::io;

    static SPAWN: Mutex<()> = Mutex::new(());
    const ERROR_INVALID_HANDLE: i32 = 6;

    let mut restore = RestoreInheritance {
        handles: Vec::with_capacity(3),
        _lock: SPAWN.lock().unwrap_or_else(PoisonError::into_inner),
    };
    for handle in capture_handles([
        io::stdin().as_raw_handle() as isize,
        io::stdout().as_raw_handle() as isize,
        io::stderr().as_raw_handle() as isize,
    ]) {
        let handle = handle as RawHandle;
        let mut flags = 0;
        if unsafe { GetHandleInformation(handle, &mut flags) } == 0 {
            let error = io::Error::last_os_error();
            if error.raw_os_error() == Some(ERROR_INVALID_HANDLE) {
                continue;
            }
            return Err(error);
        }
        if flags & HANDLE_FLAG_INHERIT == 0 {
            continue;
        }
        if unsafe { SetHandleInformation(handle, HANDLE_FLAG_INHERIT, 0) } == 0 {
            return Err(io::Error::last_os_error());
        }
        restore.handles.push(handle);
    }
    Ok(restore)
}
