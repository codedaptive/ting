use ::serde::Serialize;
use ::store::LayerState;
use ::tool_support::checkpoint::{AnswerCheckpoint, Dirty};
use ::tool_support::completeness::{completeness_json, index_state_json, state_completeness_waiting};
use serde_json::Value;

/// The fork's key order, then `completeness` (only from an unfinished or unrecorded index) and `indexState`; struct fields serialize in declaration order.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct CheckpointJson<'a> {
    head: Option<&'a str>,
    dirty_hash: Option<&'a str>,
    pending: Option<usize>,
    fresh: bool,
    waited_ms: u64,
    timed_out: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    sync_error: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    completeness: Option<Value>,
    index_state: Value,
}

pub fn format_checkpoint_json(cp: &AnswerCheckpoint, states: &[LayerState], waiting: usize) -> String {
    serde_json::to_string(&CheckpointJson {
        head: cp.head.as_deref(),
        dirty_hash: match &cp.dirty {
            Dirty::None => None,
            Dirty::Hash(hash) => Some(hash.as_str()),
        },
        pending: cp.pending,
        fresh: cp.fresh,
        waited_ms: cp.waited_ms,
        timed_out: cp.timed_out,
        sync_error: cp.sync_error.as_deref(),
        completeness: state_completeness_waiting(states, waiting).as_ref().map(completeness_json),
        index_state: index_state_json(states),
    })
    .unwrap_or_default()
}
