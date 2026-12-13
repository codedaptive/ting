use crate::ExploreFileGroup;
use graph::graph::reader::GraphReader;
use shared::{EdgeKind, NodeKind};
use std::collections::{HashMap, HashSet};
use tool_explore_gather::{is_type_kind, ExploreGather};
use tool_support_focus::in_focus;
use tool_support_project::IndexedProject;

pub(crate) fn rescue_explore_signature_types(
    project: &IndexedProject,
    g: &mut ExploreGather,
    relevant: &mut Vec<ExploreFileGroup>,
    all: &[ExploreFileGroup],
    masses: &HashMap<String, f64>,
    max_graph: f64,
    named_files: &mut HashSet<String>,
    prefixes: Option<&[String]>,
) -> HashSet<String> {
    let mut rescued = HashSet::new();
    let mut seen = HashSet::new();
    for seed in g.tier_order.clone() {
        let Some(n) = g.subgraph.get(&seed) else {
            continue;
        };
        if !matches!(n.kind, NodeKind::Function | NodeKind::Method | NodeKind::Component) {
            continue;
        }
        for e in
            project.graph().outgoing_edges(&seed, &[EdgeKind::References, EdgeKind::TypeOf, EdgeKind::Returns])
        {
            let Some(t) = project.graph().node_by_id(&e.target) else {
                continue;
            };
            if !is_type_kind(t.kind)
                || g.named_ids.contains(&t.id)
                || !in_focus(&t.file_path, prefixes)
                || !seen.insert(t.id.clone())
            {
                continue;
            }
            let hits = relevant.iter().find(|f| f.path == t.file_path).map_or(0, |f| f.meta.term_hits);
            if masses.get(&t.file_path).copied().unwrap_or(0.0) >= max_graph * 0.06 || hits >= 2 {
                continue;
            }
            rescued.insert(t.file_path.clone());
            named_files.insert(t.file_path.clone());
            g.subgraph.insert(t.clone());
            if let Some(f) = relevant.iter_mut().find(|f| f.path == t.file_path) {
                if !f.nodes.iter().any(|n| n.id == t.id) {
                    f.nodes.push(t.clone());
                }
                f.meta.score = f.meta.score.max(45.0);
            } else {
                let mut f =
                    all.iter().find(|f| f.path == t.file_path).cloned().unwrap_or_else(|| ExploreFileGroup {
                        path: t.file_path.clone(),
                        nodes: Vec::new(),
                        meta: tool_explore_diagnostics::ExploreCandidateMeta {
                            penalty: 1.0,
                            ..Default::default()
                        },
                    });
                if !f.nodes.iter().any(|n| n.id == t.id) {
                    f.nodes.push(t);
                }
                f.meta.score = f.meta.score.max(45.0);
                relevant.push(f);
            }
        }
    }
    rescued
}
