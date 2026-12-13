//! `node_json`: a graph node's keys as the json report prints them.

use serde_json::{Map, Value};
use tool_support::queries_shared::BlastNode;

/// The keys of `node` in the fork's `BlastNode` order (blast.ts:61-68, as store.ts:78 builds it): `id`, `name`,
/// `kind`, `path`, `span`. Seeds and dependents print these first, then their own keys.
pub(crate) fn node_json(node: &BlastNode) -> Map<String, Value> {
    let mut map = Map::new();
    map.insert("id".into(), node.id.clone().into());
    map.insert("name".into(), node.name.clone().into());
    map.insert("kind".into(), node.kind.clone().into());
    map.insert("path".into(), node.path.clone().into());
    map.insert("span".into(), node.span.clone().into());
    map
}
