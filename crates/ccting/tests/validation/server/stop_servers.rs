//! Fixture cleanup kills and reaps launchers, then waits for discoverable servers before Repo deletes the
//! state directory, even without a published lock. It reports unverified cleanup if the scan or wait fails.
//! A server forked but not yet exec'd when its launcher is killed is a named leftover: `spawn_detached_server`
//! calls setsid between fork and exec, and that child has no daemon environment for this scan to see.
//!
//! Uses unsafe for macOS process inspection, geteuid and POSIX signals: std cannot inspect or stop detached
//! servers. This test-support fixture keeps both platforms and the procargs parser together.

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

pub fn environment_bytes_from_procargs2(buf: &[u8]) -> Option<Vec<Vec<u8>>> {
    let argc = i32::from_ne_bytes(buf.get(..4)?.try_into().ok()?);
    let argc = usize::try_from(argc).ok()?;
    let mut rest = buf.get(4..)?;
    take_c_string(&mut rest)?;
    while rest.first() == Some(&0) {
        rest = &rest[1..];
    }
    for _ in 0..argc {
        take_c_string(&mut rest)?;
    }
    let mut environment = Vec::new();
    while !rest.is_empty() {
        let entry = take_c_string(&mut rest)?;
        if entry.is_empty() {
            break;
        }
        environment.push(entry.to_vec());
    }
    Some(environment)
}

fn take_c_string<'a>(rest: &mut &'a [u8]) -> Option<&'a [u8]> {
    let end = rest.iter().position(|byte| *byte == 0)?;
    let entry = &rest[..end];
    *rest = &rest[end + 1..];
    Some(entry)
}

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
    let binary_name = Path::new(env!("CARGO_BIN_EXE_ccting"))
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

pub fn stop_servers_of(state: &Path, since: SystemTime) {
    if let Err(error) = stop_matching_servers(state, since) {
        cleanup_unverified(state, &error);
    }
}

fn stop_matching_servers(state: &Path, since: SystemTime) -> io::Result<()> {
    let mut servers: Vec<_> = find_servers(state)?
        .into_iter()
        .filter(|server| started_since(server.start, since))
        .collect();
    for signal in [libc::SIGTERM, libc::SIGKILL] {
        refresh_targets(&mut servers, state, Some(signal))?;
        let deadline = Instant::now() + HANG_GUARD;
        loop {
            refresh_targets(&mut servers, state, None)?;
            if servers.is_empty() {
                return Ok(());
            }
            if Instant::now() >= deadline {
                break;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
    }
    Err(io::Error::new(
        io::ErrorKind::TimedOut,
        format!("servers still alive after SIGKILL: {servers:?}"),
    ))
}

fn refresh_targets(
    servers: &mut Vec<ServerIdentity>,
    state: &Path,
    signal: Option<i32>,
) -> io::Result<()> {
    let mut live = Vec::new();
    for server in servers.drain(..) {
        if inspect_server(server.pid, state)?.as_ref() != Some(&server) {
            continue;
        }
        if let Some(signal) = signal {
            // inspect_server above revalidated this target (same start time, both exact environment
            // entries, same uid) immediately before this signal. If the server exits, is reaped and its
            // pid is reused by a same-uid process between that check and kill(), the new process gets
            // the signal: macOS has no identity-stable signal for a non-child, so that window stays open.
            // macOS allocates pids sequentially, wrapping at 99999, so reuse within that gap needs about
            // 100k forks. When the test runs unprivileged, another user's process answers EPERM, which is
            // returned as an error; a privileged (root) test run has no such check.
            // SAFETY: kill() takes plain integers and touches no memory.
            if unsafe { libc::kill(server.pid, signal) } != 0 {
                let error = io::Error::last_os_error();
                if error.raw_os_error() == Some(libc::ESRCH) {
                    continue;
                }
                return Err(error);
            }
        }
        live.push(server);
    }
    *servers = live;
    Ok(())
}

fn cleanup_unverified(state: &Path, error: &impl std::fmt::Display) {
    if std::thread::panicking() {
        eprintln!("cleanup is unverified for {}: {error}", state.display());
    } else {
        panic!("cleanup is unverified for {}: {error}", state.display());
    }
}

fn process_info(pid: i32) -> io::Result<Option<ProcessInfo>> {
    match read_process_info(pid) {
        Err(error) if matches!(error.raw_os_error(), Some(libc::ESRCH | libc::ENOENT)) => Ok(None),
        result => result,
    }
}

#[cfg(target_os = "macos")]
fn process_ids() -> io::Result<Vec<i32>> {
    // SAFETY: a null buffer requests the number of process slots without writing memory.
    let count = unsafe { libc::proc_listallpids(std::ptr::null_mut(), 0) };
    if count <= 0 {
        return Err(io::Error::last_os_error());
    }
    // Spare slots cover processes born between sizing and listing; retry if the buffer fills.
    let mut capacity = usize::try_from(count).unwrap() * 2;
    loop {
        let mut pids = vec![0_i32; capacity];
        let bytes = i32::try_from(std::mem::size_of_val(pids.as_slice())).unwrap();
        // SAFETY: the initialized allocation holds exactly `bytes` bytes of writable pid slots.
        let count = unsafe { libc::proc_listallpids(pids.as_mut_ptr().cast(), bytes) };
        if count <= 0 {
            return Err(io::Error::last_os_error());
        }
        let count = usize::try_from(count).unwrap();
        if count < capacity {
            pids.truncate(count);
            pids.retain(|pid| *pid > 0);
            return Ok(pids);
        }
        capacity *= 2;
    }
}

#[cfg(target_os = "macos")]
fn sysctl_bytes(mib: &mut [i32]) -> io::Result<Vec<u8>> {
    let mut length = 0;
    // SAFETY: mib is readable, length is writable, and a null output requests the required size.
    let result = unsafe {
        libc::sysctl(
            mib.as_mut_ptr(),
            u32::try_from(mib.len()).unwrap(),
            std::ptr::null_mut(),
            &mut length,
            std::ptr::null_mut(),
            0,
        )
    };
    if result != 0 {
        return Err(io::Error::last_os_error());
    }
    let mut bytes = vec![0; length];
    // SAFETY: the kernel receives the allocated output length and cannot write beyond this buffer.
    let result = unsafe {
        libc::sysctl(
            mib.as_mut_ptr(),
            u32::try_from(mib.len()).unwrap(),
            bytes.as_mut_ptr().cast(),
            &mut length,
            std::ptr::null_mut(),
            0,
        )
    };
    if result != 0 {
        return Err(io::Error::last_os_error());
    }
    bytes.truncate(length);
    Ok(bytes)
}

#[cfg(target_os = "macos")]
fn process_environment(pid: i32) -> io::Result<Vec<Vec<u8>>> {
    let bytes = sysctl_bytes(&mut [libc::CTL_KERN, libc::KERN_PROCARGS2, pid])?;
    environment_bytes_from_procargs2(&bytes)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "truncated KERN_PROCARGS2"))
}

#[cfg(target_os = "macos")]
fn read_process_info(pid: i32) -> io::Result<Option<ProcessInfo>> {
    let bytes = sysctl_bytes(&mut [libc::CTL_KERN, libc::KERN_PROC, libc::KERN_PROC_PID, pid])?;
    if bytes.is_empty() {
        return Ok(None);
    }
    // libc omits kinfo_proc. In the 64-bit sys/sysctl.h ABI, kp_proc.p_starttime is at zero,
    // kp_proc.p_stat at 36, p_comm at 243, and kp_eproc.e_ucred.cr_uid at 420 (extern_proc + 124).
    // Decode only those fields, without casting an unaligned buffer to an absent libc structure.
    if bytes.len() < 424 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "truncated kinfo_proc",
        ));
    }
    if bytes[36] == 5 {
        // SZOMB: the process has exited, so arguments are no longer readable or needed.
        return Ok(None);
    }
    let seconds = u64::try_from(i64::from_ne_bytes(bytes[..8].try_into().unwrap()))
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    let micros = u64::try_from(i32::from_ne_bytes(bytes[8..12].try_into().unwrap()))
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    Ok(Some(ProcessInfo {
        uid: u32::from_ne_bytes(bytes[420..424].try_into().unwrap()),
        start: seconds * 1_000_000 + micros,
        command: bytes[243..259]
            .iter()
            .copied()
            .take_while(|byte| *byte != 0)
            .collect(),
    }))
}

#[cfg(target_os = "macos")]
fn started_since(start: u64, since: SystemTime) -> bool {
    SystemTime::UNIX_EPOCH + Duration::from_micros(start) >= since
}

#[cfg(target_os = "linux")]
fn process_ids() -> io::Result<Vec<i32>> {
    std::fs::read_dir("/proc")?
        .map(|entry| Ok(entry?.file_name().to_str().and_then(|name| name.parse().ok())))
        .filter_map(|result| result.transpose())
        .collect()
}

#[cfg(target_os = "linux")]
fn process_environment(pid: i32) -> io::Result<Vec<Vec<u8>>> {
    Ok(std::fs::read(format!("/proc/{pid}/environ"))?
        .split(|byte| *byte == 0)
        .map(<[u8]>::to_vec)
        .collect())
}

#[cfg(target_os = "linux")]
fn read_process_info(pid: i32) -> io::Result<Option<ProcessInfo>> {
    use std::os::unix::fs::MetadataExt;
    let uid = std::fs::metadata(format!("/proc/{pid}"))?.uid();
    let stat = std::fs::read_to_string(format!("/proc/{pid}/stat"))?;
    // comm can contain spaces and parentheses; fields after its final closing parenthesis begin at 3.
    let (_, fields) = stat
        .rsplit_once(") ")
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "truncated /proc stat"))?;
    let mut fields = fields.split_whitespace();
    match fields.next() {
        Some("Z" | "X") => return Ok(None),
        Some(_) => (),
        None => return Err(io::Error::new(io::ErrorKind::InvalidData, "missing process status")),
    }
    let start = fields
        .nth(18)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "missing process start time"))?
        .parse::<u64>()
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    let command = std::fs::read(format!("/proc/{pid}/comm"))?;
    Ok(Some(ProcessInfo {
        uid,
        start,
        command: command.strip_suffix(b"\n").unwrap_or(&command).to_vec(),
    }))
}

#[cfg(target_os = "linux")]
fn started_since(_start: u64, _since: SystemTime) -> bool {
    // Linux may omit the creation-time filter; start ticks still identify pid reuse.
    true
}
