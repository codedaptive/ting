//! Asking the running server's builder to seed one worktree.

use super::first_server_connection::first_server_connection;
use super::index_write_reply::index_write_reply;
use super::write_guidance::write_guidance;
use crate::daemon::ServerPaths;
use ::builder::SeedOutcome;
use serde_json::{json, Value};
use std::io::BufReader;
use std::path::Path;
use std::time::Duration;

/// The answer when the connection ends, or sends what is not JSON, before the seed's reply: the seed may have run
/// or still be running, so it is a failure, never a reason to seed again in process.
const CLOSED_EARLY: &str = "the Ting server closed the connection before the seed finished";

/// The answer when the server routed the seed but its result is not a `SeedOutcome`.
const NOT_AN_OUTCOME: &str = "the Ting server's seed reply is not a seed outcome";

pub fn request_project_seed(
    paths: &ServerPaths,
    root: &Path,
    folder: Option<&str>,
    hello_timeout: Duration,
) -> Option<Result<SeedOutcome, String>> {
    let stream = first_server_connection(paths, hello_timeout)?;
    match index_write_reply(BufReader::new(&stream), &stream, "seed", root, folder) {
        Some(reply) => outcome_of(reply),
        None => Some(Ok(failed(CLOSED_EARLY))),
    }
}

fn outcome_of(mut reply: Value) -> Option<Result<SeedOutcome, String>> {
    if let Some(error) = reply.get("error") {
        return Some(Ok(failed(error["message"].as_str().unwrap_or_default())));
    }
    if let Some(guidance) = write_guidance(&reply["result"]) {
        return Some(Err(guidance));
    }
    if reply["result"]["routed"] != json!(true) {
        return None;
    }
    let outcome = serde_json::from_value(reply["result"]["result"].take());
    Some(Ok(outcome.unwrap_or_else(|_| failed(NOT_AN_OUTCOME))))
}

fn failed(message: &str) -> SeedOutcome {
    SeedOutcome::Failed { message: message.to_string() }
}
