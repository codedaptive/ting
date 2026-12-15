//! Asking the running server's builder to seed one worktree.

use super::first_server_connection::first_server_connection;
use server_host_exchange::index_write_reply;
use crate::daemon::ServerPaths;
use ::builder_protocol::SeedOutcome;
use serde_json::{json, Value};
use std::io::BufReader;
use std::path::Path;
use std::time::Duration;

/// The answer when the connection ends, or sends what is not JSON, before the seed's reply: the seed may have run
/// or still be running, so it is a failure, never a reason to seed again in process.
const CLOSED_EARLY: &str = "the Ting server closed the connection before the seed finished";

/// The answer when the server routed the seed but its result is not a `SeedOutcome`.
const NOT_AN_OUTCOME: &str = "the Ting server's seed reply is not a seed outcome";

/// Asks the server of `paths`' state dir to seed `root` in its data folder `folder` (the CLI's raw `CCTING_DIR`,
/// the key left out when None) through its builder: the first candidate socket whose protocol-1 hello comes within
/// `hello_timeout` (`first_server_connection`) carries one `ccting/indexWrite` `{op: "seed", root, folder}`
/// request (`index_write_reply`); the seed itself has no timeout. None when no candidate answered or the server did not route the seed (`routed: false`): the caller
/// seeds in process. Otherwise the builder's `SeedOutcome`, or `Failed` with the error's message, `NOT_AN_OUTCOME`
/// or `CLOSED_EARLY`.
pub fn request_project_seed(
    paths: &ServerPaths,
    root: &Path,
    folder: Option<&str>,
    hello_timeout: Duration,
) -> Option<SeedOutcome> {
    let stream = first_server_connection(paths, hello_timeout)?;
    match index_write_reply(BufReader::new(&stream), &stream, "seed", root, folder) {
        Some(reply) => outcome_of(reply),
        None => Some(failed(CLOSED_EARLY)),
    }
}

fn outcome_of(mut reply: Value) -> Option<SeedOutcome> {
    if let Some(error) = reply.get("error") {
        return Some(failed(error["message"].as_str().unwrap_or_default()));
    }
    if reply["result"]["routed"] != json!(true) {
        return None;
    }
    let outcome = serde_json::from_value(reply["result"]["result"].take());
    Some(outcome.unwrap_or_else(|_| failed(NOT_AN_OUTCOME)))
}

fn failed(message: &str) -> SeedOutcome {
    SeedOutcome::Failed { message: message.to_string() }
}
