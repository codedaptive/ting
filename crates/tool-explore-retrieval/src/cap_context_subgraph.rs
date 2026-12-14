//! Preserve entry-point priority and diversity while bounding context's selected nodes.
use crate::FindRelevantContextOptions;
use graph_traversal::Subgraph;
use shared_files::is_test_file;
use shared_model::NodeKind;
use std::collections::{HashMap, HashSet};
fn priority(kind: NodeKind) -> usize {
    match kind {
        NodeKind::Class
        | NodeKind::Interface
        | NodeKind::Struct
        | NodeKind::Trait
        | NodeKind::Protocol
        | NodeKind::Enum => 3,
        NodeKind::Method | NodeKind::Function => 1,
        _ => 0,
    }
}
pub(super) fn cap_context_subgraph(sub: Subgraph, opts: &FindRelevantContextOptions) -> Subgraph {
    let mut order = sub.nodes().iter().map(|n| n.id.clone()).collect::<Vec<_>>();
    if order.len() > opts.max_nodes {
        let mut priority_ids = sub.roots.clone();
        for e in &sub.edges {
            if priority_ids.contains(&e.source) && !priority_ids.contains(&e.target) {
                priority_ids.push(e.target.clone());
            }
            if priority_ids.contains(&e.target) && !priority_ids.contains(&e.source) {
                priority_ids.push(e.source.clone());
            }
        }
        for id in order {
            if !priority_ids.contains(&id) {
                priority_ids.push(id);
            }
        }
        order = priority_ids.into_iter().filter(|id| sub.contains(id)).take(opts.max_nodes).collect();
    }
    let max_per_file = 5.max(opts.max_nodes.div_ceil(5));
    let mut by_file: HashMap<&str, Vec<String>> = HashMap::new();
    for id in &order {
        if let Some(n) = sub.get(id) {
            by_file.entry(&n.file_path).or_default().push(id.clone());
        }
    }
    let mut removed = HashSet::new();
    for ids in by_file.values_mut() {
        ids.sort_by_key(|id| {
            std::cmp::Reverse(
                usize::from(sub.roots.contains(id)) * 10 + sub.get(id).map_or(0, |n| priority(n.kind)),
            )
        });
        for id in ids.iter().skip(max_per_file) {
            removed.insert(id.clone());
        }
    }
    order.retain(|id| !removed.contains(id));
    let mut roots = sub.roots.clone();
    if !opts.is_test_query {
        let max_non_prod = 3.max(opts.max_nodes.saturating_mul(15).div_ceil(100));
        let non_prod = order
            .iter()
            .filter(|id| sub.get(id).is_some_and(|n| is_test_file(&n.file_path)))
            .skip(max_non_prod)
            .cloned()
            .collect::<HashSet<_>>();
        order.retain(|id| !non_prod.contains(id));
        roots.retain(|id| !non_prod.contains(id));
    }
    let mut out = Subgraph::default();
    for id in order {
        if let Some(n) = sub.get(&id) {
            out.insert(n.clone());
        }
    }
    out.roots = roots;
    out.edges = sub.edges.iter().filter(|e| out.contains(&e.source) && out.contains(&e.target)).cloned().collect();
    out
}
