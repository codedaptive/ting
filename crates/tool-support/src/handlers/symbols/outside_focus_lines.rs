use super::{limit_hint, node_list_line};
use ::shared::Node;
use std::collections::HashMap;

pub(crate) fn outside_focus_lines(
    nodes: &[Node],
    labels: &HashMap<String, String>,
    limit: f64,
) -> String {
    let mut lines = vec![format!("## Outside focus ({})", nodes.len()), String::new()];
    let take = limit.floor() as usize;
    for node in nodes.iter().take(take) {
        lines.push(node_list_line(
            node,
            labels.get(&node.id).map(String::as_str),
            None,
            false,
        ));
    }
    if nodes.len() > take {
        lines.push(format!("- … +{} more; {}", nodes.len() - take, limit_hint(nodes.len())));
    }
    lines.join("\n")
}
