//! Real extraction, resolution and Store persistence for declared supertypes and config sync.
//! Supertypes use six cold-index oracles from fork 4fdda779; config covers cases 1 and 3–5.
//! Outside-root case 4 joins the nine promoted cases.
//! Case 7 adds the JS super-call step using fork-pinned fixture rows.

use crate::promoted_rits::fixture;

pub(crate) mod js_super_calls;
pub(crate) mod module_config;
pub(crate) mod supertypes;

use ::shared_model::{EdgeKind, Node};
use fixture::Indexed;

fn symbol(index: &Indexed, file: &str, qualified: &str) -> Node {
    let mut nodes: Vec<_> = index
        .store
        .nodes_by_file(file)
        .unwrap()
        .into_iter()
        .filter(|node| node.qualified_name == qualified)
        .collect();
    assert_eq!(nodes.len(), 1, "one {qualified} in {file}: {nodes:?}");
    nodes.pop().unwrap()
}

fn relationship(index: &Indexed, from: (&str, &str), to: (&str, &str), kind: EdgeKind) {
    let source = symbol(index, from.0, from.1);
    let target = symbol(index, to.0, to.1);
    let edges = index.store.edges_out(&source.id, &[kind]).unwrap();
    assert_eq!(edges.len(), 1, "one {kind:?} from {}: {edges:?}", from.1);
    assert_eq!(edges[0].target, target.id);
}

fn call(
    index: &Indexed,
    from: (&str, &str),
    to: (&str, &str),
    site: (u32, u32),
    confidence: f64,
    by: &str,
) {
    let source = symbol(index, from.0, from.1);
    let target = symbol(index, to.0, to.1);
    let edges = index
        .store
        .edges_out(&source.id, &[EdgeKind::Calls])
        .unwrap();
    let at_site: Vec<_> = edges
        .iter()
        .filter(|edge| (edge.line, edge.column) == (Some(site.0), Some(site.1)))
        .collect();
    assert_eq!(at_site.len(), 1, "one call at {site:?}: {edges:?}");
    let edge = at_site[0];
    assert_eq!(edge.kind, EdgeKind::Calls);
    assert_eq!(edge.target, target.id, "{} -> {}", from.1, to.1);
    let metadata = edge
        .metadata
        .as_ref()
        .expect("persisted resolution metadata");
    assert_eq!(
        metadata.get("confidence").and_then(|v| v.as_f64()),
        Some(confidence)
    );
    assert_eq!(
        metadata.get("resolvedBy").and_then(|v| v.as_str()),
        Some(by)
    );
}
