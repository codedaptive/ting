//! `ProcessInstallSystem`: the real `InstallSystem`. `pick_http_port` is `pick_free_port`, which binds a port, so it
//! is proven by server-host's `pick_free_port` ZIT (`tests/http/pick_free_port.rs`); `run` (on `echo` and `false`) and
//! `stop_server` (on an empty state dir) are proven in the sibling test.

use super::install_system::InstallSystem;
use ::server_host::control::{stop_server, StopOutcome};
use ::server_host::daemon::ServerPaths;
use ::server_host::http::pick_free_port;
use std::path::Path;
use std::process::Command;
use std::time::Duration;

/// How long install waits for the signalled server to exit: the wait `daemon --stop` gives it. The server's own stop
/// backstop (`SERVER_STOP_BACKSTOP`, `server_stop_backstop.rs`) ends its process 8 s into a stop, under this wait.
const SERVER_STOP_WAIT: Duration = Duration::from_secs(10);

/// Binds a port, signals the server and spawns commands for real.
pub(crate) struct ProcessInstallSystem;

impl InstallSystem for ProcessInstallSystem {
    /// `pick_free_port` on `port_file`.
    fn pick_http_port(&self, port_file: &Path) -> std::io::Result<u16> {
        pick_free_port(port_file)
    }

    /// `stop_server` on the state dir's paths with no release condition; a state dir that does not exist has no
    /// server. A server that did not exit, or a lock holder that did not answer as the server, is Err naming its pid.
    fn stop_server(&self, state_dir: &Path) -> Result<Option<u32>, String> {
        let Some(paths) = ServerPaths::for_state_dir(&::server_host::daemon::TING, state_dir) else {
            return Ok(None);
        };
        let report = stop_server(&paths, None, SERVER_STOP_WAIT);
        let pid = report.pid.unwrap_or(0);
        match report.outcome {
            StopOutcome::Stopped => Ok(Some(pid)),
            StopOutcome::NotRunning => Ok(None),
            StopOutcome::StillRunning => Err(format!(
                "the server (pid {pid}) did not exit when asked to stop; stop it with `kill -9 {pid}`"
            )),
            // `Kept` comes only from an only-if-older stop, which this never asks for.
            StopOutcome::Unverified | StopOutcome::Kept => Err(format!(
                "process {pid} holds the server lock but did not answer as the server, so it was left running"
            )),
        }
    }

    /// `program` with `args`, no shell: its stdout on success, else Err with the command line and its trimmed
    /// stderr, or the spawn error, or the exit status when stderr is empty.
    fn run(&self, program: &str, args: &[&str]) -> Result<String, String> {
        let line = std::iter::once(program).chain(args.iter().copied()).collect::<Vec<_>>().join(" ");
        let output = Command::new(program).args(args).output().map_err(|e| format!("{line}: {e}"))?;
        if output.status.success() {
            return Ok(String::from_utf8_lossy(&output.stdout).into_owned());
        }
        let stderr = String::from_utf8_lossy(&output.stderr);
        let why = match stderr.trim() {
            "" => output.status.to_string(),
            trimmed => trimmed.to_owned(),
        };
        Err(format!("{line}: {why}"))
    }
}
