//! How each navigation command is parsed and how its failures read, shared by the CLI side and the server side.

use super::cycles::CYCLES_OPTIONS;
use super::graph::graph_options;
use super::implementations::IMPLEMENTATIONS_OPTIONS;
use super::query::QUERY_OPTIONS;

const NODE_OPTIONS: &[&str] = &[
    "-p, --path <path>",
    "-f, --file <file>",
    "--offset <number>",
    "--limit <number>",
    "--symbols-only",
    "-j, --json",
];
const TESTS_OPTIONS: &[&str] = &["-p, --path <path>", "--level <word>", "-j, --json"];
const FILES_OPTIONS: &[&str] = &[
    "-p, --path <path>",
    "--filter <dir>",
    "--pattern <glob>",
    "--format <format>",
    "--max-depth <number>",
    "--no-metadata",
    "-j, --json",
];

/// The option declarations, the most positionals and the failure prefix (`<prefix>: <why>`) of `command`, or `None`
/// for a word that is not one of `node`, `files`, `query`, `callers`, `callees`, `impact`, `implementations` or
/// `cycles`. The CLI parses with them before it asks the server, and the server parses the same words again with them.
pub(in crate::nav_commands) fn nav_command_form(
    command: &str,
) -> Option<(&'static [&'static str], usize, &'static str)> {
    Some(match command {
        "node" => (NODE_OPTIONS, 1, "Node lookup failed"),
        "tests" => (TESTS_OPTIONS, 0, "Failed to list tests"),
        "files" => (FILES_OPTIONS, 0, "Failed to list files"),
        "query" => (QUERY_OPTIONS, 1, "Search failed"),
        "callers" => (graph_options(command), 1, "callers failed"),
        "callees" => (graph_options(command), 1, "callees failed"),
        "impact" => (graph_options(command), 1, "impact failed"),
        "implementations" => (IMPLEMENTATIONS_OPTIONS, 1, "implementations failed"),
        "cycles" => (CYCLES_OPTIONS, 1, "cycles failed"),
        _ => return None,
    })
}
