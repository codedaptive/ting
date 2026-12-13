use crate::ExploreGather;
use graph::graph::traversal::Subgraph;
use tool_support_focus::in_focus;

pub(crate) fn focus_explore_gather(g: &mut ExploreGather, prefixes: Option<&[String]>) {
    let mut inside = Subgraph::default();
    for n in g.subgraph.nodes() {
        if in_focus(&n.file_path, prefixes) {
            inside.insert(n.clone());
        } else {
            g.focus_dropped = true;
        }
    }
    inside.roots = g.subgraph.roots.iter().filter(|id| inside.contains(id)).cloned().collect();
    inside.edges = g
        .subgraph
        .edges
        .iter()
        .filter(|e| inside.contains(&e.source) && inside.contains(&e.target))
        .cloned()
        .collect();
    g.subgraph = inside;
}
