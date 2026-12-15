//! The state members a graph command's JSON answer ends with (SPEC-ting-server rules 45, 53 and 56).

use ::graph_data::LayerState;
use tool_support_completeness::{completeness_json, Completeness};
use tool_support_state::index_state_json;
use serde_json::{json, Map, Value};

/// `completeness` when given (callers answers always; an answer rule 45 does not name only from an incomplete
/// index, rule 56), then `indexState` and, when `stale` is not empty, `staleFiles`: the members an answer ends
/// with, in that order.
pub fn state_members(
    completeness: Option<&Completeness>,
    states: &[LayerState],
    stale: &[String],
) -> Map<String, Value> {
    let mut members = Map::new();
    if let Some(completeness) = completeness {
        members.insert("completeness".into(), completeness_json(completeness));
    }
    members.insert("indexState".into(), index_state_json(states));
    if !stale.is_empty() {
        members.insert("staleFiles".into(), json!(stale));
    }
    members
}
