use crate::ExploreGather;
use graph::graph::traversal::GraphTraverser;
use std::collections::HashSet;
use tool_support_project::IndexedProject;

pub(crate) fn add_explore_glue(project: &IndexedProject, g: &mut ExploreGather) {
    let files = g.subgraph.nodes().iter().map(|n| n.file_path.clone()).collect::<HashSet<_>>();
    let roots = g.subgraph.roots.clone();
    let traverser = GraphTraverser::new(project.graph());
    for root in roots {
        for hit in traverser.get_callers(&root, 1).into_iter().chain(traverser.get_callees(&root, 1)) {
            if g.glue_ids.len() >= 60 {
                break;
            }
            if !g.subgraph.contains(&hit.node.id) && files.contains(&hit.node.file_path) {
                g.glue_ids.insert(hit.node.id.clone());
                g.subgraph.insert(hit.node);
            }
        }
    }
}
