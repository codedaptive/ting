//! Interface dispatch into the methods a Go struct's embeddings promote (fork 4fdda779, callback-synthesizer.ts:1792-1799,
//! 1883-1919).

use std::collections::HashSet;

use crate::go_promotions::go_promotions;
use resolve_go_standard::go_method_key;
use resolve_synthesis_graph::SynthesisGraph;
use ::shared_model::{Edge, EdgeKind, Node, Provenance};

/// For each `(struct, unmatched interface methods, budget left)` in `promoted`, a call from each unmatched method to
/// the method an embedding promotes for it, while the budget lasts. The wiring site is the struct's embedding the
/// method comes through (`type blockSeriesSet struct{ blockBaseSeriesSet }`), or the struct itself when that edge has
/// no line. `seen` is the direct pairs' set, so a provider that implements the interface itself keeps its own edge.
pub(crate) fn go_promoted_edges(
    graph: &dyn SynthesisGraph,
    promoted: &[(Node, Vec<Node>, usize)],
    seen: &mut HashSet<String>,
) -> Vec<Edge> {
    let mut promotion = go_promotions(graph);
    let mut edges = Vec::new();
    for (cls, methods, left) in promoted {
        let mut budget = *left;
        for base in methods {
            if budget == 0 {
                break;
            }
            let Some((providers, line)) = promotion(&cls.id, &go_method_key(base)) else {
                continue;
            };
            for method in providers {
                if budget == 0 {
                    break;
                }
                if !seen.insert(format!("{}>{}", base.id, method.id)) {
                    continue;
                }
                let at = if line == 0 { cls.start_line } else { line };
                edges.push(Edge {
                    source: base.id.clone(),
                    target: method.id.clone(),
                    kind: EdgeKind::Calls,
                    line: Some(base.start_line),
                    column: None,
                    provenance: Some(Provenance::Heuristic),
                    metadata: Some(serde_json::Map::from_iter([
                        ("synthesizedBy".into(), "interface-impl".into()),
                        ("via".into(), method.name.clone().into()),
                        ("promotedInto".into(), cls.name.clone().into()),
                        ("registeredAt".into(), format!("{}:{at}", cls.file_path).into()),
                    ])),
                });
                budget -= 1;
            }
        }
    }
    edges
}
