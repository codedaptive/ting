//! Fixture cleanup kills and reaps launchers, then waits for discoverable servers before Repo deletes the
//! state directory, even without a published lock. It reports unverified cleanup if the scan or wait fails.
//! A server forked but not yet exec'd when its launcher is killed is a named leftover: `spawn_detached_server`
//! calls setsid between fork and exec, and that child has no daemon environment for this scan to see.
//!
//! Uses unsafe for macOS process inspection, geteuid and POSIX signals: std cannot inspect or stop detached
//! servers. Platform modules supply the process snapshot and environment.

mod cleanup;
pub(crate) use cleanup::stop_servers_of;
use cleanup::cleanup_unverified;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
use macos::*;
#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
use linux::*;

use std::io;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;
use std::time::{Duration, Instant, SystemTime};

// A hang guard under machine load, not a bound under test.
const HANG_GUARD: Duration = Duration::from_secs(60);

// Kernel command names omit the terminating NUL: macOS MAXCOMLEN and Linux TASK_COMM_LEN - 1.
#[cfg(target_os = "macos")]
const COMMAND_NAME_LIMIT: usize = 16;
#[cfg(target_os = "linux")]
const COMMAND_NAME_LIMIT: usize = 15;

mod procargs;
pub use procargs::environment_bytes_from_procargs2;

#[derive(Debug, PartialEq, Eq)]
struct ServerIdentity {
    pid: i32,
    start: u64,
}

struct ProcessInfo {
    uid: u32,
    start: u64,
    command: Vec<u8>,
}

pub fn servers_of(state: &Path) -> Vec<i32> {
    match find_servers(state) {
        Ok(servers) => servers.into_iter().map(|server| server.pid).collect(),
        Err(error) => {
            cleanup_unverified(state, &error);
            Vec::new()
        }
    }
}

fn find_servers(state: &Path) -> io::Result<Vec<ServerIdentity>> {
    let mut servers = Vec::new();
    for pid in process_ids()? {
        if u32::try_from(pid).ok() == Some(std::process::id()) {
            continue;
        }
        if let Some(server) = inspect_server(pid, state)? {
            servers.push(server);
        }
    }
    Ok(servers)
}

fn inspect_server(pid: i32, state: &Path) -> io::Result<Option<ServerIdentity>> {
    let Some(info) = process_info(pid)? else {
        return Ok(None);
    };
    // SAFETY: geteuid only reads this process's effective uid.
    if info.uid != unsafe { libc::geteuid() } {
        return Ok(None);
    }
    let Some(environment) = read_environment_for_identity(pid, &info)? else {
        return Ok(None);
    };
    let mut state_entry = b"CCTING_STATE_DIR=".to_vec();
    state_entry.extend_from_slice(state.as_os_str().as_bytes());
    if !environment.iter().any(|entry| entry == b"CCTING_DAEMON_INTERNAL=1")
        || !environment.iter().any(|entry| entry == &state_entry)
    {
        return Ok(None);
    }
    match process_info(pid)? {
        Some(current) if current.start == info.start && current.uid == info.uid => {
            Ok(Some(ServerIdentity {
                pid,
                start: info.start,
            }))
        }
        _ => Ok(None),
    }
}

fn read_environment_for_identity(pid: i32, info: &ProcessInfo) -> io::Result<Option<Vec<Vec<u8>>>> {
    let binary_name = Path::new(env!("CARGO_BIN_EXE_ccting-accept"))
        .file_name()
        .unwrap()
        .as_bytes();
    let binary_name = &binary_name[..binary_name.len().min(COMMAND_NAME_LIMIT)];
    let deadline = Instant::now() + HANG_GUARD;
    loop {
        let error = match process_environment(pid) {
            Ok(environment) => return Ok(Some(environment)),
            Err(error) if matches!(error.raw_os_error(), Some(libc::ESRCH | libc::ENOENT)) => {
                return Ok(None);
            }
            Err(error) => error,
        };
        // macOS refuses KERN_PROCARGS2 for some processes of the same user. Only a live process
        // named like this test's binary could be its server; other unreadable processes do not matter.
        match process_info(pid)? {
            Some(current)
                if current.start == info.start
                    && current.uid == info.uid
                    && current.command == binary_name => (),
            _ => return Ok(None),
        }
        // A dying task can lose its arguments before its status becomes SZOMB. Retry until it becomes
        // readable or exits; a persistent unreadable server candidate still fails cleanup.
        if Instant::now() >= deadline {
            return Err(io::Error::new(error.kind(), format!("inspect pid {pid}: {error}")));
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn process_info(pid: i32) -> io::Result<Option<ProcessInfo>> {
    match read_process_info(pid) {
        Err(error) if matches!(error.raw_os_error(), Some(libc::ESRCH | libc::ENOENT)) => Ok(None),
        result => result,
    }
}
