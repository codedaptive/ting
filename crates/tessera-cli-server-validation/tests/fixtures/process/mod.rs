//! Test-owned processes. Drop children before removing the state directory they share.
use std::path::{Path, PathBuf};
use std::process::{Child, ExitStatus};
use std::time::{Duration, Instant, SystemTime};

#[cfg(unix)]
pub(crate) mod stop_servers;

/// Own the handle from spawn through every timeout, panic or normal return.
pub(crate) struct ManagedChild(pub Child);

impl ManagedChild {
    pub(crate) fn wait_for_exit(&mut self, timeout: Duration) -> Option<ExitStatus> {
        let deadline = Instant::now() + timeout;
        loop {
            if let Some(status) = self.0.try_wait().expect("poll child") {
                return Some(status);
            }
            if Instant::now() >= deadline {
                return None;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    }
}

impl Drop for ManagedChild {
    fn drop(&mut self) {
        // Child caches the exit status after wait and won't signal a reused pid.
        let _ = self.0.kill();
        if let Err(error) = self.0.wait() {
            report(&format!("reaping child {}: {error}", self.0.id()));
        }
    }
}

fn report(message: &str) {
    if std::thread::panicking() {
        eprintln!("{message}");
    } else {
        panic!("{message}");
    }
}

/// Match detached servers and builders by the private state directory assigned to this fixture.
pub(crate) struct State(pub PathBuf, SystemTime);

impl State {
    /// Run the acceptance binary against this private state with parent monitoring disabled.
    pub(crate) fn command(&self, cwd: &Path) -> std::process::Command {
        let mut command = std::process::Command::new(env!("CARGO_BIN_EXE_ccting-accept"));
        command.current_dir(cwd)
            .env("CCTING_STATE_DIR", &self.0)
            .env("CCTING_NO_WATCHDOG", "1")
            .env("CCTING_PPID_POLL_MS", "0")
            .env_remove("CCTING_NO_DAEMON");
        command
    }

    pub(crate) fn new(path: &Path) -> Self {
        Self(path.to_owned(), SystemTime::now())
    }
}

impl Drop for State {
    fn drop(&mut self) {
        stop(&self.0, self.1);
    }
}

/// Stop the processes of a unique temporary directory before it is removed.
pub(crate) fn stop(state: &Path, since: SystemTime) {
    #[cfg(unix)]
    stop_servers::stop_servers_of(state, since);
    #[cfg(not(unix))]
    {
        use std::process::{Command, Stdio};
        let _ = since;
        if !state.join("server.pid").exists() { return; }
        let result = Command::new(env!("CARGO_BIN_EXE_ccting-accept"))
            .args(["daemon", "--stop"]).env("CCTING_STATE_DIR", state)
            .stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn();
        match result {
            Ok(child) => {
                if !ManagedChild(child).wait_for_exit(Duration::from_secs(60)).is_some_and(|s| s.success()) {
                    report("daemon --stop failed or timed out");
                }
            }
            Err(error) => report(&format!("starting daemon --stop: {error}")),
        }
    }
}

/// Stop this test's in-process listener, including its workers and all client connections.
pub(crate) struct RunningDaemon(pub server_host_daemon::daemon::Daemon);

impl Drop for RunningDaemon {
    fn drop(&mut self) { self.0.stop(); }
}
