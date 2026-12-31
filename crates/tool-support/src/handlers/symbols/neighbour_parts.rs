//! `neighbour_parts`: the parts of a `callers` or `callees` answer, read in one state.

use super::file_filter_note::file_filter_note;
use super::find_all_symbols::find_all_symbols;
use super::neighbour_sections::neighbour_sections;
use super::neighbour_side::NeighbourSide;
use super::single_definition_listing::single_definition_listing;
use super::unlinked_suffix;
use ::shared::{Edge, Node};
use ::graph::graph::symbol_lookup::group_definitions;
use crate::completeness::{callers_completeness, not_found_completeness, used_records};
use crate::folder::is_outside_index;
use crate::handlers::focus::focus_prefixes_of_call;
use crate::handlers::clamped_number;
use crate::handlers::tool_failure;
use crate::handlers::OneStateAnswer;
use crate::project::IndexedProject;
use serde_json::{Map, Value};

pub(crate) fn neighbour_parts(
    project: &IndexedProject,
    args: &Map<String, Value>,
    side: NeighbourSide,
    symbol: &str,
    files: &mut Vec<String>,
) -> OneStateAnswer {
    let limit = clamped_number(args, "limit", 20.0, 1.0, 100.0);
    let file = args.get("file").and_then(Value::as_str);
    let prefixes = if side == NeighbourSide::Callers {
        focus_prefixes_of_call(project, args, false)
    } else {
        None
    };
    let matches = find_all_symbols(project, symbol);
    if let Some(err) = project.graph().take_error() {
        return OneStateAnswer::Failed(tool_failure(&err.to_string()));
    }
    if matches.nodes.is_empty() {
        let tail = format!("No symbol \"{symbol}\" found in the index{}", matches.note);
        let completeness = match side {
            NeighbourSide::Callers => match not_found_completeness(project, symbol) {
                Ok(judged) => Some(judged),
                Err(error) => return OneStateAnswer::Failed(tool_failure(&error.to_string())),
            },
            NeighbourSide::Callees => None,
        };
        return OneStateAnswer::Answer { body: String::new(), tail, completeness, used: Vec::new() };
    }
    let grouped = group_definitions(&matches.nodes, file);
    let outside = grouped.filtered_out
        && file.is_some_and(|f| is_outside_index(project, f));
    let filter_note = file_filter_note(symbol, file, grouped.filtered_out, outside);
    let mut shown: (Vec<Node>, Vec<Edge>) = (Vec::new(), Vec::new());
    let (body, tail, cut_short) = if let [group] = grouped.groups.as_slice() {
        let narrowed = file.is_some_and(|f| !f.is_empty()) && !grouped.filtered_out;
        let listing = single_definition_listing(
            project, side, symbol, group, &matches, narrowed, &filter_note, prefixes.as_deref(), limit, &mut shown,
        );
        files.extend(shown.0.iter().map(|node| node.file_path.clone()));
        listing
    } else {
        let (sections, bare, cut_short) = neighbour_sections(
            project, side, symbol, &grouped.groups, prefixes.as_deref(), limit, &mut shown, files,
        );
        (format!("{sections}{filter_note}"), unlinked_suffix(project, side, bare, &matches.nodes), cut_short)
    };
    let definitions: Vec<&Node> = grouped.groups.iter().flatten().collect();
    let completeness = (side == NeighbourSide::Callers).then(|| {
        callers_completeness(project, definitions.iter().copied(), &shown.0, &shown.1, cut_short.then_some(limit))
    });
    let used = used_records(project, definitions.iter().copied().chain(&shown.0).map(|node| node.file_path.as_str()));
    if let Some(err) = project.graph().take_error() {
        return OneStateAnswer::Failed(tool_failure(&err.to_string()));
    }
    OneStateAnswer::Answer { body, tail, completeness, used }
}

