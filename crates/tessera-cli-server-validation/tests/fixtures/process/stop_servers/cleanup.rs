use super::*;

pub fn stop_servers_of(state: &Path, since: SystemTime) {
    if let Err(error) = stop_matching_servers(state, since) {
        cleanup_unverified(state, &error);
    }
}

fn stop_matching_servers(state: &Path, since: SystemTime) -> io::Result<()> {
    // Rescan after each generation. A daemon can launch a replacement builder during shutdown.
    let deadline = Instant::now() + HANG_GUARD;
    let force = Instant::now() + Duration::from_millis(500);
    let mut signalled = false;
    let mut quiet = false;
    loop {
        let servers: Vec<_> = find_servers(state)?.into_iter()
            .filter(|server| started_since(server.start, since)).collect();
        if servers.is_empty() {
            if quiet { return Ok(()); }
            quiet = true;
        } else {
            quiet = false;
            if !signalled {
                refresh_targets(&servers, state, libc::SIGTERM)?;
                signalled = true;
            } else if Instant::now() >= force {
                refresh_targets(&servers, state, libc::SIGKILL)?;
            }
        }
        if Instant::now() >= deadline {
            return Err(io::Error::new(io::ErrorKind::TimedOut, format!("still running: {servers:?}")));
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn refresh_targets(
    servers: &[ServerIdentity],
    state: &Path,
    signal: i32,
) -> io::Result<()> {
    for server in servers {
        if inspect_server(server.pid, state)?.as_ref() != Some(server) {
            continue;
        }
        // The uid, state and start time were just checked. macOS has no stable handle
        // for a non-child, so pid reuse between that check and kill remains possible.
        // SAFETY: kill() takes plain integers and touches no memory.
        if unsafe { libc::kill(server.pid, signal) } != 0 {
            let error = io::Error::last_os_error();
            if error.raw_os_error() == Some(libc::ESRCH) {
                continue;
            }
            return Err(error);
        }
    }
    Ok(())
}

pub(super) fn cleanup_unverified(state: &Path, error: &impl std::fmt::Display) {
    if std::thread::panicking() {
        eprintln!("cleanup is unverified for {}: {error}", state.display());
    } else {
        panic!("cleanup is unverified for {}: {error}", state.display());
    }
}
