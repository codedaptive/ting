//! `ask_tool_form`: the index pick and server call the blast, orphans and Xiu forms
//! (symbol, symbols-in, changed, references, reachable, orphaned-by, module-path, imports, inline-check and
//! parse-check) share.

use cli_support_requests::ask_server_tool;
use server_host_exchange::ControlFailure;
use ::tool_protocol::ToolResult;
use ::shared::PROGRAM_NAME;
use serde_json::{Map, Value};
use std::io::Write;
use std::path::Path;

/// The machine server's answer of `tool` run with `arguments` and `projectPath` set to `start`, from the nearest
/// initialized index at or above `start`, which the server picks; that root is also the call's launch dir, so the
/// session's repository check admits the index it names. The server runs the nested-repo check
/// (`ToolFormIndexGate`). Err is the whole stderr line without its newline: `✗ no Ting index at <start> —
/// run `<program> init` first` with no initialized index at or above `start` and no first build in progress there (that gets the
/// building note as the answer), or a nested repository it does not cover; else `✗ ` and why the server could not answer.
pub fn ask_tool_form(
    server: &cli_support_requests::Server,
    tool: &str,
    mut arguments: Map<String, Value>,
    start: &Path,
    err: &mut dyn Write,
) -> Result<ToolResult, String> {
    let no_index = || format!("✗ no Ting index at {} — run `{PROGRAM_NAME} init` first", start.display());
    arguments.insert("projectPath".to_string(), Value::String(start.to_string_lossy().into_owned()));
    let env = |name: &str| std::env::var(name).ok();
    ask_server_tool(server, &env, tool, arguments, start, err).map(|(result, _)| result).map_err(|failure| match failure {
        ControlFailure::NotInitialized => no_index(),
        ControlFailure::Failed(why) => format!("✗ {why}"),
    })
}
