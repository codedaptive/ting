//! `ask_tool_form`: the index pick and server call the blast, orphans and Xiu forms
//! (symbol, symbols-in, changed, references, reachable, orphaned-by, module-path, imports, inline-check and
//! parse-check) share.
//!
//! It needs the real machine server, so it is owed no unit test (rule 11). Tests through the built binary and a real
//! server cover it: its no-index line and the blast and orphans forms in
//! crates/tessera/tests/cli/tool_form_commands.rs, the orphans form also in
//! crates/tessera/tests/server/orphans_cli.rs; the Xiu forms symbol, symbols-in, changed and parse-check in
//! crates/tessera/tests/cli/xiu_commands.rs, references, reachable and orphaned-by in
//! crates/tessera/tests/server/xiu_part_b.rs, and module-path, imports and inline-check in
//! crates/tessera/tests/server/xiu_part_c.rs.

use ::cli_support::{ask_server_tool, ControlFailure};
use ::server_core::protocol::ToolResult;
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
    tool: &str,
    mut arguments: Map<String, Value>,
    start: &Path,
    err: &mut dyn Write,
) -> Result<ToolResult, String> {
    let no_index = || format!("✗ no Ting index at {} — run `{PROGRAM_NAME} init` first", start.display());
    arguments.insert("projectPath".to_string(), Value::String(start.to_string_lossy().into_owned()));
    let env = |name: &str| std::env::var(name).ok();
    ask_server_tool(&env, tool, arguments, start, err).map(|(result, _)| result).map_err(|failure| match failure {
        ControlFailure::NotInitialized => no_index(),
        ControlFailure::Failed(why) => format!("✗ {why}"),
    })
}
