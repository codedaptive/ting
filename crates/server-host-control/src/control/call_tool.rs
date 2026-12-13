//! Asking the machine server to run one tool for a CLI command.

use super::control_request_with_progress::control_request;
use super::ControlFailure;
use ::server_core_wire::protocol::ToolResult;
use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};

/// The id of the one request a call sends.
const CALL_ID: &str = "cliToolCall";

/// The failure when the reply's `result` is not a tool answer naming the index root it came from.
const NOT_A_TOOL_RESULT: &str = "the Ting server's answer is not a tool result";

/// Runs the tool `name` with `arguments` on the machine server of `state_dir` (`control_request`, which reaches
/// or starts it), for a command whose index walk starts at `start` in the data folder `folder` names (the CLI's raw
/// `CCTING_DIR`, None when unset): one `ccting/cliToolCall` request, whose params carry `folder` only when it
/// is Some. Ok is the tool's answer and the index root the server answered from (the reply's `indexRoot`). Err is
/// `control_request`'s, or `Failed(NOT_A_TOOL_RESULT)`.
pub fn call_tool(
    state_dir: &Path,
    name: &str,
    arguments: Map<String, Value>,
    start: &Path,
    folder: Option<&str>,
) -> Result<(ToolResult, PathBuf), ControlFailure> {
    let mut params = json!({"name": name, "arguments": arguments, "start": start});
    if let Some(folder) = folder {
        params["folder"] = json!(folder);
    }
    let result = control_request(state_dir, "ccting/cliToolCall", CALL_ID, params, true)?;
    let not_a_result = || ControlFailure::Failed(NOT_A_TOOL_RESULT.to_string());
    let index_root =
        result.get("indexRoot").and_then(Value::as_str).map(PathBuf::from).ok_or_else(not_a_result)?;
    let answer = serde_json::from_value(result).map_err(|_| not_a_result())?;
    Ok((answer, index_root))
}
