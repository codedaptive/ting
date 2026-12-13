//! The launcher's replace-an-older-server step.

use super::{stop_server, OlderServer, StopOutcome};
use crate::daemon::ServerPaths;
use std::time::Duration;

/// How long the launcher waits for an older server to finish shutting down. Short, because the session's tool
/// calls wait meanwhile: a server that takes longer leaves the session without a server, its calls answered
/// with an error, until a later retry.
const OLDER_SERVER_SHUTDOWN_GRACE: Duration = Duration::from_secs(5);

/// Stops the server of `paths`' state dir when it runs a release older than `version`, so the launcher can
/// start one from this install, as the fork's `replaceOlderServer`: a server keeps the code it started with,
/// and one that outlived an upgrade keeps serving the old one. `stop_server` proves the server by its hello and
/// never stops one of the same, a newer or an unknown release. `answered` says an older server answered this
/// launcher's own probe; only then is an unproven holder worth a word. Each line of the step goes to `notice`,
/// the caller's sink: stderr for `serve --mcp` and the CLI commands but the prompt hook, silent for `botlink` and
/// the prompt hook.
pub fn replace_older_server(
    paths: &ServerPaths,
    version: &str,
    answered: bool,
    notice: &dyn Fn(&str),
) -> OlderServer {
    let report = stop_server(paths, Some(version), OLDER_SERVER_SHUTDOWN_GRACE);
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
