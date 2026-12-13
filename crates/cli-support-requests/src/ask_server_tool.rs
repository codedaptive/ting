//! A command's tool call through the machine server.
//!
//! Owed no unit test of its own beyond `command_state_dir_tests` and `open_failure_reason_tests`: everything else
//! it does needs a real server, which the ZITs in crates/tessera/tests/cli/routed_tool_commands.rs run.

use cli_support_server::cli_data_folder;
use cli_support_server::command_state_dir;
use cli_support_server::open_failure_reason;
use ::server_core::protocol::ToolResult;
use ::server_host::control::{call_tool, ControlFailure};
use serde_json::{Map, Value};
use std::io::Write;
use std::path::{Path, PathBuf};

/// The answer of `tool` run with `arguments` by the machine server, for a command whose index walk starts at
/// `start`, and the index root the server answered from: the state dir from `env` (`command_state_dir`, which
/// also writes the ignored-`CCTING_NO_DAEMON` line on `err`), then `call_tool` with the data folder `env` names
/// (`cli_data_folder`, rule 39), which reaches or starts the server. Err is `NotInitialized` when the server finds
/// no initialized index in that folder at or above `start` (or the command's start uncovered by it) and no first
/// build in progress there (that is Ok, the building note), else
/// `Failed` with the sentence the command prints before it exits 1: the bad state dir value (server spec rule 43),
/// why the server could not be reached, started or asked (rule 44), or the server's message on why it could not
/// open the index, with its `Error: ` prefix and its MCP retry guidance removed (`open_failure_reason`, rule 39).
pub fn ask_server_tool(
    env: &dyn Fn(&str) -> Option<String>,
    tool: &str,
    arguments: Map<String, Value>,
    start: &Path,
    err: &mut dyn Write,
) -> Result<(ToolResult, PathBuf), ControlFailure> {
    let state = command_state_dir(env, err).map_err(ControlFailure::Failed)?;
    let (result, index_root) = call_tool(&state, tool, arguments, start, cli_data_folder(env).as_deref())?;
    if let Some(reason) = open_failure_reason(&result) {
        return Err(ControlFailure::Failed(reason));
    }
    Ok((result, index_root))
}
