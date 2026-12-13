//! `handle_file_view`: `node`'s file mode, a file read like the Read tool.

use ::server_core::protocol::ToolResult;
use ::tool_support::handlers::answer_in_one_state;
use ::tool_support::project::IndexedProject;

use super::file_view_parts::file_view_parts;

/// The fork's `handleFileView` (`file_view_parts`), read in one state of the index (`answer_in_one_state`;
/// SPEC-codegraph-server rules 53-55): every answer after the read, including no file indexed, several or no
/// matching files and a path outside a partial folder, ends with a blank line, a `Stale:` line for the
/// viewed file when it is stale, and the `Index:` lines. With no catch-up here (`node_answer`'s session route does it first), a stale file's source is left out; its symbol map and
/// dependents come from the state. A store read that failed, other than for a stale layer (`stale_layer_answer`'s guidance), is the fork's tool failure, with no `Index:` line.
pub fn handle_file_view(
    project: &IndexedProject,
    file_arg: &str,
    offset: Option<f64>,
    limit: Option<usize>,
    symbols_only: bool,
) -> ToolResult {
    answer_in_one_state(project, |p| file_view_parts(p, file_arg, offset, limit, symbols_only))
}
