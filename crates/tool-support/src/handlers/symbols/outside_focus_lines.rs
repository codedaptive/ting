use super::more_line;
use super::node_list_line;
use ::shared::Node;
use std::collections::HashMap;

pub(crate) fn outside_focus_lines(
    nodes: &[Node],
    labels: &HashMap<String, String>,
    limit: f64,
) -> String {
    let shown = limit.floor() as usize;
    let mut lines = vec![format!("## Outside focus ({})", nodes.len()), String::new()];
    for node in nodes.iter().take(shown) {
        lines.push(node_list_line(
            node,
            labels.get(&node.id).map(String::as_str),
            None,
            false,
        ));
    }
    if nodes.len() > shown {
        lines.push(more_line(shown, nodes.len()));
    }
    lines.join("\n")
}
