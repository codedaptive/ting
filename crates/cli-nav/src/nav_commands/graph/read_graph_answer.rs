//! The callers and callees answer read from the index, before either format prints it.

use super::super::support::{js_parse_int, NavArgs};
use super::{collect_graph_definitions, GraphAnswer};
use ::graph::graph::go_package::GoPackageReader;
use ::graph::graph::symbol_lookup::group_definitions;
use ::graph::graph::symbol_lookup::lookup_symbol_nodes;
use ::shared::Node;
use ::store::StoreError;
use ::tool_support::folder::is_outside_index;
use ::tool_support::handlers::symbols::file_miss_note_text;
use ::tool_support::project::IndexedProject;
use std::path::Path;

pub(super) fn read_graph_answer<'a>(
    project: &IndexedProject,
    root: &Path,
    command: &'a str,
    options: &'a NavArgs,
) -> Result<Option<(GraphAnswer<'a>, Vec<Node>)>, StoreError> {
    let symbol = options.positionals[0].as_str();
    let packages = GoPackageReader::new(root);
    let targets = lookup_symbol_nodes(project, symbol, Some(&|path| packages.package_of(path))).nodes;
    if let Some(error) = project.graph().take_error() {
        return Err(error);
    }
    if targets.is_empty() {
        return Ok(None);
    }
    let file = options.options.get("--file").map(String::as_str);
    let grouped = group_definitions(&targets, file);
    let limit = options.options.get("--limit").map(String::as_str).filter(|value| !value.is_empty());
    let (collected, union) = collect_graph_definitions(project, grouped.groups, command);
    if let Some(error) = project.graph().take_error() {
        return Err(error);
    }
    let answer = GraphAnswer {
        command,
        symbol,
        file,
        filtered_out: grouped.filtered_out,
        note: file
            .filter(|_| grouped.filtered_out)
            .map(|file| file_miss_note_text(symbol, file, is_outside_index(project, file))),
        collected,
        union,
        number: js_parse_int(limit.unwrap_or("20")),
    };
    Ok(Some((answer, targets)))
}
