//! `neighbour_sections`: the listing of a `callers` or `callees` answer for a symbol with several
//! definitions, one section each.
//! No sibling test: it reads a real store. `neighbour_answer_tests.rs` proves it through `neighbour_answer`.

use tool_protocol::ProjectHandle;
use crate::definition_heading::definition_heading;
use crate::neighbour_side::NeighbourSide;
use crate::node_list_line::node_list_line;
use crate::{keep_shown, neighbour_nodes, outside_focus_lines};
use ::shared_model::{Edge, Node};
use tool_support_focus::split_by_focus;

/// The sectioned listing for `symbol`'s definition `groups`: the fork's heading naming how many definitions there
/// are, then per group its `definition_heading` and its neighbours inside the focus (`prefixes`, callers only), at
/// most `limit` of them (its integer part) with a `+N more` line past it, then those outside the focus. A group with
/// no neighbours prints `- (no callers found in the index)` or `- (no callees)`. The neighbours printed go into
/// `shown` (`keep_shown`), and the files the listing shows, as printed, go into `files`: per group its definition's
/// file, then the files of the neighbours it printed. Gives the listing, whether some group printed no neighbours
/// (`bare`), and whether a group was cut at `limit`.
pub(crate) fn neighbour_sections(
    project: &dyn ProjectHandle,
    side: NeighbourSide,
    symbol: &str,
    groups: &[Vec<Node>],
    prefixes: Option<&[String]>,
    limit: f64,
    shown: &mut (Vec<Node>, Vec<Edge>),
    files: &mut Vec<String>,
) -> (String, bool, bool) {
    let take = limit.floor() as usize;
    let (word, title, no_rows) = match side {
        NeighbourSide::Callers => ("callers", "Callers", "- (no callers found in the index)"),
        NeighbourSide::Callees => ("callees", "Callees", "- (no callees)"),
    };
    let mut lines =
        vec![format!("**{title} of {symbol} — {} distinct definitions (narrow with `file`)**", groups.len())];
    let mut bare = false;
    let mut cut_short = false;
    for group in groups {
        let found = neighbour_nodes(project, group, side);
        lines.push(String::new());
        lines.push(definition_heading(group));
        files.extend(group.first().map(|head| head.file_path.clone()));
        if found.nodes.is_empty() {
            lines.push(no_rows.to_string());
            bare = true;
            continue;
        }
        let (inside, outside) = split_by_focus(&found.nodes, prefixes);
        let kept = shown.0.len();
        keep_shown(&found, &inside, &outside, take, shown);
        files.extend(shown.0[kept..].iter().map(|node| node.file_path.clone()));
        if inside.is_empty() {
            lines.push(format!("- (no {word} found inside the focus)"));
        }
        for node in inside.iter().take(take) {
            lines.push(node_list_line(
                node,
                found.labels.get(&node.id).map(String::as_str),
                found.locations.get(&node.id).map(String::as_str),
                found.recursive.contains(&node.id),
            ));
        }
        if inside.len() as f64 > limit {
            cut_short = true;
            lines.push(format!("- … +{} more (pass `limit` to widen)", inside.len() as f64 - limit));
        }
        if !outside.is_empty() {
            lines.push(String::new());
            lines.push(outside_focus_lines(&outside, &found.labels, limit));
        }
    }
    (lines.join("\n"), bare, cut_short)
}
