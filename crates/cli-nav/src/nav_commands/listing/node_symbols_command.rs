use super::node_symbols_json;
use ::tool_node::handlers::node::resolve_indexed_file;
use ::tool_support::project::IndexedProject;
use std::io::Write;

pub(crate) fn node_symbols_command(
    project: &IndexedProject,
    file_arg: &str,
    files: &mut Vec<String>,
    out: &mut dyn Write,
) -> Result<i32, String> {
    let store = project.graph().store();
    let records = store.all_files().map_err(|error| error.to_string())?;
    let lookup = resolve_indexed_file(&records, file_arg);
    match lookup.file {
        Some(record) => {
            let nodes = store
                .nodes_by_file(&record.path)
                .map_err(|error| error.to_string())?;
            node_symbols_json(&record.path, Some(&nodes), out).map_err(|error| error.to_string())?;
            files.push(record.path.clone());
        }
        None if lookup.candidates.len() > 1 => {
            return Err(format!(
                "\"{}\" matches {} indexed files — pass a longer path",
                lookup.shown,
                lookup.candidates.len()
            ));
        }
        None => node_symbols_json(file_arg, None, out).map_err(|error| error.to_string())?,
    }
    Ok(0)
}
