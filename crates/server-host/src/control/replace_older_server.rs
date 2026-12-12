use super::{stop_server, OlderServer, StopOutcome};
use crate::daemon::ServerPaths;
use std::time::Duration;

const OLDER_SERVER_SHUTDOWN_GRACE: Duration = Duration::from_secs(5);

pub fn replace_older_server(
    paths: &ServerPaths,
    version: &str,
    answered: bool,
    remaining: Duration,
    notice: &dyn Fn(&str),
) -> OlderServer {
    let report = stop_server(paths, Some(version), shutdown_grace(remaining));
    let server = match (&report.pid, &report.version) {
        (Some(pid), Some(old)) => format!("the Ting {old} server (pid {pid})"),
        _ => "an older Ting server".to_string(),
    };
    match report.outcome {
        StopOutcome::NotRunning => return OlderServer::NoServer,
        StopOutcome::Stopped => {
            notice(&format!(
                "[Ting MCP] Stopped {server}; starting one from this install ({version})."
            ));
            return OlderServer::Stopped;
        }
        StopOutcome::StillRunning => {
            notice(&format!(
                "[Ting MCP] Asked {server} to stop, but it has not exited yet."
            ));
        }
        StopOutcome::Kept | StopOutcome::Unverified if answered => notice(&format!(
            "[Ting MCP] Found {server} but could not verify it, so left it running; this session cannot use \
             it until it stops."
        )),
        StopOutcome::Kept | StopOutcome::Unverified => {}
    }
    OlderServer::Kept
}

pub(super) fn shutdown_grace(remaining: Duration) -> Duration {
    OLDER_SERVER_SHUTDOWN_GRACE.min(remaining)
}
