//! `node --file <path> --symbols-only --json`: look the file up in the index and print its symbols as JSON.
//! It reads a real index, so its tests are the integration tests in `node_symbols_command_tests.rs`.

use super::node_symbols_json::node_symbols_json;
use ::tool_node::handlers::node::resolve_indexed_file;
use ::tool_support::project::IndexedProject;
use std::io::Write;

/// Resolves `file_arg` the way the node tool does and prints the one file it names with its symbols in store order
/// (start line, id), status 0. No match or an empty index prints `{"path": <file_arg>, "indexed": false,
/// "symbols": []}`, status 0. An argument that matches several indexed files prints nothing and returns the error
/// `"<arg>" matches <n> indexed files — pass a longer path`, as the node tool words it. A store read or write error
/// is returned as its text.
pub fn node_symbols_command(
    project: &IndexedProject,
    file_arg: &str,
    out: &mut dyn Write,
) -> Result<i32, String> {
    let store = project.graph().store();
    let files = store.all_files().map_err(|error| error.to_string())?;
    let lookup = resolve_indexed_file(&files, file_arg);
    let written = match lookup.file {
        Some(record) => {
            let nodes = store
                .nodes_by_file(&record.path)
                .map_err(|error| error.to_string())?;
            node_symbols_json(&record.path, Some(&nodes), out)
        }
        None if lookup.candidates.len() > 1 => {
            return Err(format!(
                "\"{}\" matches {} indexed files — pass a longer path",
                lookup.shown,
                lookup.candidates.len()
            ));
        }
        None => node_symbols_json(file_arg, None, out),
    };
    written.map_err(|error| error.to_string())?;
    Ok(0)
}
