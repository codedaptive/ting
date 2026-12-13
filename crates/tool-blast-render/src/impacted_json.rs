//! `impacted_json`: a dependent as the json report prints it.

use super::node_json::node_json;
use tool_blast_radius::Impacted;
use serde_json::Value;

/// `hit` in the fork's object order (blast.ts:388, 401): the node's keys, `relation`, `depth`, then
/// `questionable: true` only when it is marked.
pub(crate) fn impacted_json(hit: &Impacted) -> Value {
    let mut map = node_json(&hit.node);
    map.insert("relation".into(), hit.relation.clone().into());
    map.insert("depth".into(), hit.depth.into());
    if hit.questionable {
        map.insert("questionable".into(), true.into());
    }
    map.into()
}
