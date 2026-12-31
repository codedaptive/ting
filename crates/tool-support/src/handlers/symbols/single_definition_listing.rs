use super::format_node_list::format_node_list;
use super::keep_shown;
use super::neighbour_cut_line;
use super::neighbour_nodes;
use super::neighbour_side::NeighbourSide;
use super::outside_focus_lines;
use super::unlinked_suffix;
use super::SymbolMatches;
use crate::handlers::focus::split_by_focus;
use crate::project::IndexedProject;
use ::shared::{Edge, Node};

pub(crate) fn single_definition_listing(
    project: &IndexedProject,
    side: NeighbourSide,
    symbol: &str,
    group: &[Node],
    matches: &SymbolMatches,
    narrowed: bool,
    filter_note: &str,
    prefixes: Option<&[String]>,
    limit: f64,
    shown: &mut (Vec<Node>, Vec<Edge>),
) -> (String, String, bool) {
    let take = limit.floor() as usize;
    let (title, none) = match side {
        NeighbourSide::Callers => ("Callers", "No callers found in the index"),
        NeighbourSide::Callees => ("Callees", "No callees found"),
    };
    let found = neighbour_nodes(project, group, side);
    if found.nodes.is_empty() {
        let unlinked = unlinked_suffix(project, side, true, &matches.nodes);
        return (String::new(), format!("{none} for \"{symbol}\"{}{filter_note}{unlinked}", matches.note), false);
    }
    let note = if narrowed { "" } else { matches.note.as_str() };
    let (inside, outside) = split_by_focus(&found.nodes, prefixes);
    keep_shown(&found, &inside, &outside, take, shown);
    let inside_cut = inside.len() as f64 > limit;
    let cut_short = inside_cut || outside.len() > take;
    let cut = if inside_cut {
        neighbour_cut_line(side, limit, inside.len())
    } else {
        String::new()
    };
    let list = format_node_list(
        &inside[..inside.len().min(take)], &format!("{title} of {symbol}"),
        &found.labels, &found.locations, &found.recursive,
    );
    let outside = if outside.is_empty() {
        String::new()
    } else {
        format!("\n\n{}", outside_focus_lines(&outside, &found.labels, limit))
    };
    (format!("{list}{cut}{outside}{note}{filter_note}"), String::new(), cut_short)
}
