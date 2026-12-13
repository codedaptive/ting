use super::*;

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

pub(super) fn cleanup_unverified(state: &Path, error: &impl std::fmt::Display) {
    if std::thread::panicking() {
        eprintln!("cleanup is unverified for {}: {error}", state.display());
    } else {
        panic!("cleanup is unverified for {}: {error}", state.display());
    }
}
