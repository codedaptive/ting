//! `push_rendered`: one jsx-render edge, once per endpoint pair (4fdda779 callback-synthesizer.ts:2638-2645,
//! 2783-2790).

use std::collections::HashSet;

use ::shared_model::{Edge, EdgeKind, Node, Provenance};

/// Adds `parent` → `child`, a heuristic call at the parent's first line naming the tag (`via`) and, for a wrapper,
/// `wrapped: true`; false, adding nothing, when the pass already holds an edge between the two.
pub(crate) fn push_rendered(
    edges: &mut Vec<Edge>,
    seen: &mut HashSet<String>,
    parent: &Node,
    child: &Node,
    via: &str,
    wrapped: bool,
) -> bool {
    if !seen.insert(format!("{}>{}", parent.id, child.id)) {
        return false;
    }
    let mut metadata = serde_json::Map::from_iter([
        ("synthesizedBy".into(), "jsx-render".into()),
        ("via".into(), via.into()),
    ]);
    if wrapped {
        metadata.insert("wrapped".into(), true.into());
    }
    edges.push(Edge {
        source: parent.id.clone(),
        target: child.id.clone(),
        kind: EdgeKind::Calls,
        line: Some(parent.start_line),
        column: None,
        provenance: Some(Provenance::Heuristic),
        metadata: Some(metadata),
    });
    true
}
