//! Registers a fixture child and observes its exit without taking the registry's ownership of its Child.
//! Unsafe is limited to waitid: its output buffer is writable, and WNOWAIT leaves reaping to the registry lock.
use std::io;
use std::mem::MaybeUninit;
use std::path::{Path, PathBuf};
use std::process::Command;

use super::guard_reaper::guard_reap_entry;
use super::guard_spawn_registered::guard_spawn_registered;

pub fn guard_spawn_reaped(root: &Path, command: &mut Command) -> io::Result<(u32, u64)> {
    let (pid, token) = guard_spawn_registered(root, command, true)?;
    let root = root.to_path_buf();
    // Registration has released the lock. A failed thread start leaves the child registered and teardown-capable:
    // early reaping is an optimisation; ownership is the guarantee.
    let _ = std::thread::Builder::new().spawn(move || wait_for_exit(root, token, pid));
    Ok((pid, token))
}

fn wait_for_exit(root: PathBuf, token: u64, pid: u32) {
    let mut info = MaybeUninit::<libc::siginfo_t>::uninit();
    loop {
        let result = unsafe {
            libc::waitid(libc::P_PID, pid, info.as_mut_ptr(), libc::WEXITED | libc::WNOWAIT)
        };
        if result == 0 {
            guard_reap_entry(&root, token);
            return;
        }
        // ECHILD can mean teardown already reaped it; every other unknown outcome also leaves ownership untouched.
        if io::Error::last_os_error().raw_os_error() != Some(libc::EINTR) {
            return;
        }
    }
}
