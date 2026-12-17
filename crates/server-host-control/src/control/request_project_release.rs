//! Asking the running server to let go of one project.

use ::host_lock_rebuild::control::ReleaseOutcome;
use ccsrv_daemon::ServerPaths;
use crate::local_ipc::LocalStream;
use ccsrv_relay::read_server_hello;
use ccsrv_relay::server_candidates;
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::time::Duration;

/// Asks the server of `paths`' state dir to close what it holds for `root`, as the fork's
/// `requestProjectRelease` (for a caller that rebuilds the index): on each candidate socket in turn, read the
/// server's hello, send a client hello with no launch directory (this is not a session), then one
/// `ccting/releaseProject` request with id `"release"`, and wait for its reply. The server keeps serving
/// every other project and reopens this one on its next call. `timeout` bounds each wait for the server.
pub fn request_project_release(
    paths: &ServerPaths,
    root: &Path,
    timeout: Duration,
) -> ReleaseOutcome {
    for socket in server_candidates(paths) {
        let outcome = release_over(&socket, root, timeout);
        if outcome != ReleaseOutcome::NoServer {
            return outcome;
        }
    }
    ReleaseOutcome::NoServer
}

fn release_over(socket: &Path, root: &Path, timeout: Duration) -> ReleaseOutcome {
    let Ok(mut stream) = LocalStream::connect(socket) else {
        return ReleaseOutcome::NoServer;
    };
    match read_server_hello(&server_host_proxy::daemon::TING, &mut stream, timeout) {
        Some(hello) if hello.protocol == 1 => {}
        _ => return ReleaseOutcome::Failed,
    }
    let hello = json!({"ccting_client": 1, "pid": std::process::id(), "hostPid": null});
    let params = json!({"root": root});
    let request = json!({"jsonrpc": "2.0", "id": "release", "method": "ccting/releaseProject", "params": params});
    if writeln!(stream, "{hello}\n{request}").is_err()
        || stream.set_read_timeout(Some(timeout)).is_err()
    {
        return ReleaseOutcome::Failed;
    }
    for line in BufReader::new(stream).lines() {
        let Ok(Ok(reply)) = line.map(|l| serde_json::from_str::<Value>(&l)) else {
            return ReleaseOutcome::Failed;
        };
        if reply.get("id") != Some(&json!("release")) {
            continue;
        }
        let released = reply.get("error").is_none() && reply["result"]["released"] == json!(true);
        return if released {
            ReleaseOutcome::Released
        } else {
            ReleaseOutcome::Failed
        };
    }
    ReleaseOutcome::Failed
}
