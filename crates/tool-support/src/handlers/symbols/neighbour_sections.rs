use super::definition_heading::definition_heading;
use super::keep_shown;
use super::limit_hint;
use super::neighbour_nodes;
use super::neighbour_side::NeighbourSide;
use super::node_list_line::node_list_line;
use super::outside_focus_lines;
use crate::handlers::focus::split_by_focus;
use crate::project::IndexedProject;
use ::shared::{Edge, Node};

pub(crate) fn neighbour_sections(
    project: &IndexedProject,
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
    let mut lines = vec![format!("**{title} of {symbol} — {} distinct definitions (narrow with `file`)**", groups.len())];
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
        if inside.len() > take {
            cut_short = true;
            lines.push(format!("- … +{} more; {}", inside.len() - take, limit_hint(inside.len())));
        }
        if !outside.is_empty() {
            lines.push(String::new());
            lines.push(outside_focus_lines(&outside, &found.labels, limit));
        }
    }
    (lines.join("\n"), bare, cut_short)
}

