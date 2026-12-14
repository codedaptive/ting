//! The callers and callees answer read from the index, before either format prints it.

use tool_protocol::ProjectHandle;
use cli_nav_support::{js_parse_int, NavArgs};
use super::collect_graph_definitions::collect_graph_definitions;
use super::graph_answer::GraphAnswer;
use ::graph::graph::go_package::GoPackageReader;
use ::graph::graph::symbol_lookup::group_definitions;
use ::graph::graph::symbol_lookup::lookup_symbol_nodes;
use ::shared::Node;
use ::store::StoreError;
use ::tool_support::folder::is_outside_folder;
use ::tool_support::handlers::symbols::file_miss_note_text;
use std::path::Path;

/// Looks up the symbol (the first positional) once, grouped by definition and narrowed by `--file`, collects
/// `command`'s call sites, and returns the answer with the definitions the symbol named; `None` when it named none.
/// `number` is `--limit`, 20 when absent or empty as in the fork. A `--file` hint that matched no definition gives the
/// note `file_miss_note_text` words, told whether the hint lies outside the partial folder at `root`. A store error the
/// lookup or the collection met is returned.
pub fn read_graph_answer<'a>(
    project: &dyn ProjectHandle,
    root: &Path,
    command: &'a str,
    options: &'a NavArgs,
) -> Result<Option<(GraphAnswer<'a>, Vec<Node>)>, StoreError> {
    let symbol = options.positionals[0].as_str();
    let packages = GoPackageReader::new(root);
    let targets = lookup_symbol_nodes(&graph_lookup::ProjectLookup(project), symbol, Some(&|path| packages.package_of(path))).nodes;
    if let Some(error) = project.take_error() {
        return Err(error.into());
    }
    if targets.is_empty() {
        return Ok(None);
    }
    let file = options.options.get("--file").map(String::as_str);
    let grouped = group_definitions(&targets, file);
    let limit = options.options.get("--limit").map(String::as_str).filter(|value| !value.is_empty());
    let (collected, union) = collect_graph_definitions(project, grouped.groups, command);
    if let Some(error) = project.take_error() {
        return Err(error.into());
    }
    let answer = GraphAnswer {
        command,
        symbol,
        file,
        filtered_out: grouped.filtered_out,
        // Asked only on a miss, because `is_outside_folder` may run git.
        note: file
            .filter(|_| grouped.filtered_out)
            .map(|file| file_miss_note_text(symbol, file, is_outside_folder(project.vcs().as_ref(), project.sources(), root, file))),
        collected,
        union,
        number: js_parse_int(limit.unwrap_or("20")),
    };
    Ok(Some((answer, targets)))
}
