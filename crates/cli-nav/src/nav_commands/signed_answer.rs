//! The answer of `node --json`, `query`, `implementations` or a graph command, followed by a partial folder's sign,
//! computed in the machine server (`NavCliCommand`).
//! Owed no unit test (it needs a real index and git); the integration tests in
//! crates/tessera/tests/cli/partial_answer_sign.rs cover it.

use super::graph::graph_command;
use super::implementations::answer_implementations;
use super::listing::{node_args, node_symbols_command};
use super::query::query_command;
use super::support::NavArgs;
use ::cli_support::{write_partial_index_sign, Glyphs};
use ::tool_support::folder::is_partial_index;
use ::tool_support::project::IndexedProject;
use serde_json::Value;
use std::io::Write;
use std::path::Path;

/// Renders the answer of `node --json` (the file's symbol list), `query`, `implementations` or a graph command,
/// and writes it to `out` as rendered (failures included). `project` is the server's open handle and stays open. Only
/// after a clean write with status 0 does a partial folder's sign follow, so an exit-1 answer never carries it.
pub(in crate::nav_commands) fn signed_answer(
    command: &str,
    project: &IndexedProject,
    root: &Path,
    options: &NavArgs,
    glyphs: &Glyphs,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<i32, String> {
    let json = options.options.contains_key("--json");
    let mut answer = Vec::new();
    let result = match command {
        "node" => {
            let args = node_args(options);
            let file = args.get("file").and_then(Value::as_str).unwrap_or_default();
            node_symbols_command(project, file, &mut answer)
        }
        "tests" => super::listing::tests_command(project, options, &mut answer),
        "query" => query_command(project, options, glyphs, &mut answer, err),
        "implementations" => answer_implementations(project, root, options, glyphs, &mut answer),
        _ => graph_command(command, project, root, options, glyphs, &mut answer),
    };
    let written = out.write_all(&answer).map_err(|error| error.to_string());
    let status = result.and_then(|status| written.map(|()| status))?;
    if status == 0 && is_partial_index(project) {
        write_partial_index_sign(&String::from_utf8_lossy(&answer), json, out, err)
            .map_err(|error| error.to_string())?;
    }
    Ok(status)
}
