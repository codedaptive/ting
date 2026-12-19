use super::graph::graph_command;
use super::implementations::answer_implementations;
use super::listing::{node_args, node_symbols_command};
use super::query::query_command;
use super::support::NavArgs;
use super::with_cli_tokens_saved::with_cli_tokens_saved;
use ::server_core::savings::SavingsSession;
use ::cli_support::{write_partial_index_sign, Answered, Glyphs};
use ::tool_support::folder::is_partial_index;
use ::tool_support::project::IndexedProject;
use serde_json::Value;
use std::io::Write;
use std::path::Path;

pub(in crate::nav_commands) fn signed_answer(
    command: &str,
    project: &IndexedProject,
    root: &Path,
    options: &NavArgs,
    glyphs: &Glyphs,
    savings: Option<&dyn SavingsSession>,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<Answered, String> {
    let json = options.options.contains_key("--json");
    let mut answer = Vec::new();
    let mut files = Vec::new();
    let result = match command {
        "node" => {
            let args = node_args(options);
            let file = args.get("file").and_then(Value::as_str).unwrap_or_default();
            node_symbols_command(project, file, &mut files, &mut answer).map(Answered::from)
        }
        "tests" => super::listing::tests_command(project, options, &mut answer),
        "query" => query_command(project, options, glyphs, &mut files, &mut answer, err).map(Answered::from),
        "implementations" => answer_implementations(project, root, options, glyphs, &mut answer),
        _ => graph_command(command, project, root, options, glyphs, &mut files, &mut answer),
    };
    if matches!(result, Ok(Answered { exit_code: 0, .. })) && matches!(command, "query" | "callers" | "node") {
        answer = with_cli_tokens_saved(answer, json, root, &files, command, savings);
    }
    let written = out.write_all(&answer).map_err(|error| error.to_string());
    let status = result.and_then(|status| written.map(|()| status))?;
    if status.exit_code == 0 && is_partial_index(project) {
        write_partial_index_sign(&String::from_utf8_lossy(&answer), json, out, err)
            .map_err(|error| error.to_string())?;
    }
    Ok(status)
}
