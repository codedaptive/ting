//! `node_parts`: the parts of a `node` symbol answer, read in one state.

use ::tool_support::completeness::used_records;
use ::tool_support::handlers::symbols::find_symbol_matches;
use ::tool_support::handlers::tool_failure;
use ::tool_support::handlers::OneStateAnswer;
use ::tool_support::project::IndexedProject;

use tool_node_details::narrow_matches;
use super::node_args::NodeArgs;
use tool_node_details::render_definitions;
use tool_node_details::render_node_section;

/// The symbol mode of the fork's `handleNode`, as `node_answer` runs it inside one state of the index:
/// `symbol`'s definitions (`find_symbol_matches`), when several, narrowed by `read`'s `file` and `line`
/// (`narrow_matches`). One definition is its section (`render_node_section`); several are `render_definitions`.
/// Either is the answer's `body`, with no completeness of its own, and the records (`used_records`) of the files of the
/// definitions the answer shows (all of `render_definitions`' shown ones, not those it folds into a count).
/// No definition is the tail `No symbol "<symbol>" found in the index`, which says what was searched
/// (SPEC-codegraph-server rule 47), with no used files (the fork's node lookup offers no did-you-mean). A lookup that
/// failed is `Failed` (`tool_failure`).
pub(crate) fn node_parts(project: &IndexedProject, read: &NodeArgs, symbol: &str) -> OneStateAnswer {
    let mut matches = find_symbol_matches(project, symbol);
    if let Some(err) = project.graph().take_error() {
        return OneStateAnswer::Failed(tool_failure(&err.to_string()));
    }
    if matches.is_empty() {
        let tail = format!("No symbol \"{symbol}\" found in the index");
        return OneStateAnswer::Answer { body: String::new(), tail, completeness: None, used: Vec::new() };
    }
    if matches.len() > 1 && (read.file.is_some() || read.line.is_some()) {
        matches = narrow_matches(matches, read.file.as_deref(), read.line);
    }
    let (body, shown) = match matches.as_slice() {
        [one] => (render_node_section(project, one, read.include_code), vec![one]),
        several => render_definitions(project, symbol, several, read.include_code),
    };
    let used = used_records(project, shown.iter().map(|node| node.file_path.as_str()));
    OneStateAnswer::Answer { body, tail: String::new(), completeness: None, used }
}
