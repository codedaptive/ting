use ::server_core::projects::ProjectHandle;
use ::shared::git::default_vcs;
use ::tool_support::completeness::used_records;
use ::tool_support::folder::sparse_top_of;
use ::tool_support::handlers::symbols::find_symbol_matches;
use ::tool_support::handlers::tool_failure;
use ::tool_support::handlers::OneStateAnswer;
use ::tool_support::project::IndexedProject;

use super::narrow_matches::narrow_matches;
use super::node_args::NodeArgs;
use super::render_definitions::render_definitions;
use super::render_node_section::render_node_section;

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
    let top = sparse_top_of(&default_vcs(), project.root());
    let (body, shown) = match matches.as_slice() {
        [one] => (render_node_section(project, &top, one, read.include_code), vec![one]),
        several => render_definitions(project, &top, symbol, several, read.include_code),
    };
    let used = used_records(project, shown.iter().map(|node| node.file_path.as_str()));
    OneStateAnswer::Answer { body, tail: String::new(), completeness: None, used }
}
