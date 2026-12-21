use ::server_core::serve_env::{DAEMON_INTERNAL_ENV, HOST_PPID_ENV, LOGIN_SERVICE_ENV};
use crate::daemon::ServerPaths;
#[cfg(unix)]
use std::os::unix::process::CommandExt;
#[cfg(windows)]
use std::os::windows::process::CommandExt;
use std::process::{Command, Stdio};

#[cfg(windows)]
const DETACHED_PROCESS: u32 = 0x0000_0008;
#[cfg(windows)]
const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

pub fn spawn_detached_server(paths: &ServerPaths) -> std::io::Result<()> {
    let exe = std::env::current_exe()?;
    let exe = std::fs::canonicalize(&exe).unwrap_or(exe);
    let log = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&paths.log_file);
    let (out, err) = match log.and_then(|f| f.try_clone().map(|g| (f, g))) {
        Ok((f, g)) => (Stdio::from(f), Stdio::from(g)),
        Err(_) => (Stdio::null(), Stdio::null()),
    };
    let mut command = Command::new(exe);
    command
        .args(["serve", "--mcp"])
        .current_dir(&paths.state_dir)
        .env(DAEMON_INTERNAL_ENV, "1")
        .env_remove(HOST_PPID_ENV)
        .env_remove(LOGIN_SERVICE_ENV)
        .stdin(Stdio::null())
        .stdout(out)
        .stderr(err);
    #[cfg(unix)]
    let below = open_files_ceiling();
    #[cfg(unix)]
    // SAFETY: Between fork and exec the child calls only async-signal-safe setsid and fcntl, without allocation.
    // With null stdin and logged output, CLOEXEC on fds 3 and up leaves no caller handles in the server.
    // Rust's exec-error pipe already has CLOEXEC and stays open to report a failed exec.
    unsafe {
        command.pre_exec(move || {
            libc::setsid();
            super::close_fds_on_exec(3, below);
            Ok(())
        });
    }
    #[cfg(windows)]
    command.creation_flags(DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP | CREATE_NO_WINDOW);
    let mut child = command.spawn()?;
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}

#[cfg(unix)]
fn open_files_ceiling() -> libc::c_int {
    const CAP: libc::rlim_t = 1 << 20;
    let mut limit = libc::rlimit {
        rlim_cur: 0,
        rlim_max: 0,
    };
    // SAFETY: limit is writable storage for the rlimit returned by getrlimit.
    if unsafe { libc::getrlimit(libc::RLIMIT_NOFILE, &mut limit) } != 0
        || limit.rlim_cur == libc::RLIM_INFINITY
        || limit.rlim_cur > CAP
    {
        return CAP as libc::c_int;
    }
    limit.rlim_cur as libc::c_int
}
