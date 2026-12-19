use super::building_queue_place::building_queue_place;
use ::server_core::protocol::building_answer::building_answer;
use super::session_cli_command::BuilderReads;
use crate::engine::Engine;
use ::server_core::protocol::{CliCommandAnswer, CliCommandRequest, ErrorCode, QueuePlace, QueuedPlace};
use serde_json::Value;
use std::path::Path;

pub(super) fn first_build_answer(
    engine: &Engine,
    request: &CliCommandRequest,
    root: &Path,
    reads: Option<BuilderReads>,
    json: bool,
) -> Result<Value, (ErrorCode, String, Option<&'static str>)> {
    let queue_place = match reads {
        None => building_queue_place(engine, root, request.folder.as_deref()),
        Some((_, Some(QueuePlace::Queued { jobs_ahead, cold_builds_ahead }), _)) => {
            Some(QueuedPlace { jobs_ahead, cold_builds_ahead })
        }
        Some(_) => None,
    };
    let (line, exit_code) = building_answer(root, queue_place, json);
    let answer = CliCommandAnswer { stdout: format!("{line}\n"), stderr: String::new(), exit_code };
    serde_json::to_value(answer).map_err(|e| (ErrorCode::InternalError, format!("Internal error: {e}"), None))
}
