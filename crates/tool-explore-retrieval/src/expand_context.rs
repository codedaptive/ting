//! Expand already-ranked entry points with the fork's hierarchy, BFS, diversity and edge-recovery stages.
use crate::{append_context_edges, cap_context_subgraph, FindRelevantContextOptions};
use graph::graph::reader::GraphReader;
use graph::graph::traversal::{GraphTraverser, Subgraph, TraversalDirection, TraversalOptions};
use shared::{EdgeKind, Node, NodeKind};
fn is_type(kind: NodeKind) -> bool {
    matches!(
        kind,
        NodeKind::Class
            | NodeKind::Interface
            | NodeKind::Struct
            | NodeKind::Union
            | NodeKind::Trait
            | NodeKind::Protocol
    )
}
pub fn expand_context(
    graph: &dyn GraphReader,
    entries: &[Node],
    leaf_ids: &[String],
    opts: &FindRelevantContextOptions,
) -> Subgraph {
    if opts.max_nodes == 0 {
        return Subgraph::default();
    }
    let entries = entries.iter().take(opts.search_limit).collect::<Vec<_>>();
    let mut sub = Subgraph::default();
    for n in &entries {
        sub.insert((*n).clone());
        sub.roots.push(n.id.clone());
    }
    let traverser = GraphTraverser::new(graph);
    let max_hierarchy = opts.max_nodes.div_ceil(4);
    let mut added = 0;
    // The second pass expands newly found parents so sibling implementations can surface.
    for pass in 0..2 {
        let candidates = if pass == 0 {
            entries.iter().map(|n| (*n).clone()).collect::<Vec<_>>()
        } else {
            sub.nodes().iter().filter(|n| !sub.roots.contains(&n.id)).cloned().collect()
        };
        for n in candidates.into_iter().filter(|n| is_type(n.kind)) {
            if added >= max_hierarchy {
                break;
            }
            let hierarchy = traverser.get_type_hierarchy(&n.id);
            for n in hierarchy.nodes() {
                if !sub.contains(&n.id) && added < max_hierarchy {
                    sub.insert(n.clone());
                    added += 1;
                }
            }
            let edges = hierarchy
                .edges
                .iter()
                .filter(|e| sub.contains(&e.source) && sub.contains(&e.target))
                .cloned()
                .collect::<Vec<_>>();
            append_context_edges(&mut sub.edges, &edges);
        }
    }
    for n in &entries {
        if leaf_ids.contains(&n.id) {
            continue;
        }
        let walked = traverser.traverse_bfs(
            &n.id,
            &TraversalOptions {
                max_depth: Some(opts.traversal_depth),
                edge_kinds: opts.edge_kinds.clone(),
                node_kinds: opts.ordinary_node_kinds().to_vec(),
                direction: TraversalDirection::Both,
                limit: opts.max_nodes.div_ceil(entries.len().max(1)),
                ..Default::default()
            },
        );
        for n in walked.nodes() {
            if !sub.contains(&n.id) {
                sub.insert(n.clone());
            }
        }
        append_context_edges(&mut sub.edges, &walked.edges);
    }
    let mut sub = cap_context_subgraph(sub, opts);
    let ids = sub.nodes().iter().map(|n| n.id.clone()).collect::<Vec<_>>();
    let kinds = [
        EdgeKind::Calls,
        EdgeKind::Extends,
        EdgeKind::Implements,
        EdgeKind::References,
        EdgeKind::Overrides,
        EdgeKind::Navigates,
    ];
    let recovered = graph
        .outgoing_edges_from(&ids, &kinds)
        .into_iter()
        .filter(|e| sub.contains(&e.target))
        .collect::<Vec<_>>();
    append_context_edges(&mut sub.edges, &recovered);
    sub
}
