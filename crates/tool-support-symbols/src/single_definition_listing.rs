//! `single_definition_listing`: the listing of a `callers` or `callees` answer for a symbol with
//! one definition.
//! No sibling test: it reads a real store. `neighbour_answer_tests.rs` proves it through `neighbour_answer`.

use tool_protocol::ProjectHandle;
use crate::format_node_list::format_node_list;
use crate::neighbour_side::NeighbourSide;
use crate::{keep_shown, neighbour_nodes, outside_focus_lines, unlinked_suffix};
use ::shared_model::{Edge, Node};
use tool_support_focus::split_by_focus;
use tool_support_lookup::SymbolMatches;

/// The answer for `symbol`'s one definition `group`, found among `matches`. With no neighbours: an empty body and the
/// tail `No callers found in the index for "X"` (or `No callees found ...`) with the matches' note, `filter_note`
/// and the unlinked-callers note (`unlinked_suffix`). Otherwise the body is the neighbours inside the focus
/// (`prefixes`, callers only), at most `limit` of them (its integer part) with a `> Showing ...` line past it, then
/// those outside the focus, the matches' note unless the `file` argument `narrowed` the answer to this definition,
/// and `filter_note`; the tail is empty. The neighbours printed go into `shown` (`keep_shown`). Gives the body, the
/// tail, and whether the listing was cut at `limit`.
pub(crate) fn single_definition_listing(
    project: &dyn ProjectHandle,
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
    let (word, title, none) = match side {
        NeighbourSide::Callers => ("callers", "Callers", "No callers found in the index"),
        NeighbourSide::Callees => ("callees", "Callees", "No callees found"),
    };
    let found = neighbour_nodes(project, group, side);
    if found.nodes.is_empty() {
        let unlinked = unlinked_suffix(project, side, true, &matches.nodes);
        return (String::new(), format!("{none} for \"{symbol}\"{}{filter_note}{unlinked}", matches.note), false);
    }
    let note = if narrowed { "" } else { matches.note.as_str() };
    let (inside, outside) = split_by_focus(&found.nodes, prefixes);
    keep_shown(&found, &inside, &outside, take, shown);
    let cut_short = inside.len() as f64 > limit;
    let cut = if cut_short {
        format!("\n\n> Showing {limit} of {} {word}; pass `limit` (up to 100) to widen.", inside.len())
    } else {
        String::new()
    };
    let list = format_node_list(
        &inside[..inside.len().min(take)],
        &format!("{title} of {symbol}"),
        &found.labels,
        &found.locations,
        &found.recursive,
    );
    let outside = if outside.is_empty() {
        String::new()
    } else {
        format!("\n\n{}", outside_focus_lines(&outside, &found.labels, limit))
    };
    (format!("{list}{cut}{outside}{note}{filter_note}"), String::new(), cut_short)
}
