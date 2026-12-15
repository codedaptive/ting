//! Choose a port, stop the local server and run service commands.

use cli_install_api::InstallSystem;
use ::server_host_control::control::{stop_server, StopOutcome};
use ::server_host_proxy::daemon::ServerPaths;
use ::server_host_transport::http::pick_free_port;
use std::path::Path;
use std::process::Command;
use crate::SERVER_STOP_WAIT;

/// Binds a port, signals the server and spawns commands for real.
pub struct ProcessInstallSystem;

impl InstallSystem for ProcessInstallSystem {
    /// `pick_free_port` on `port_file`.
    fn pick_http_port(&self, port_file: &Path) -> std::io::Result<u16> {
        pick_free_port(port_file)
    }

    /// `stop_server` on the state dir's paths with no release condition; a state dir that does not exist has no
    /// server. A server that did not exit, or a lock holder that did not answer as the server, is Err naming its pid.
    fn stop_server(&self, state_dir: &Path) -> Result<Option<u32>, String> {
        let Some(paths) = ServerPaths::for_state_dir(&::server_host_proxy::daemon::TING, state_dir) else {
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
