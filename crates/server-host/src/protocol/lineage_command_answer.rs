use ::server_core::protocol::{lineage_guidance, CliCommandAnswer, ErrorCode};
use serde_json::{json, Value};
use std::path::Path;

pub(super) fn lineage_command_answer(
    root: &Path,
    levels: usize,
    json: bool,
    exits_zero: bool,
) -> Result<Value, (ErrorCode, String, Option<&'static str>)> {
    let guidance = lineage_guidance(root, levels);
    let stdout = if json { json!({"message": guidance}).to_string() } else { guidance };
    let answer = CliCommandAnswer { stdout: format!("{stdout}\n"), exit_code: if exits_zero { 0 } else { 1 }, ..Default::default() };
    serde_json::to_value(answer).map_err(|e| (ErrorCode::InternalError, format!("Internal error: {e}"), None))
}
