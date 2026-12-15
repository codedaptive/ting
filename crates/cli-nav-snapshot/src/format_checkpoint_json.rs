//! `format_checkpoint_json`: the checkpoint as one JSON line (fork 4fdda779 checkpoint.ts:398-405), with the index
//! state it was read from (SPEC-ting-server rules 53 and 56).

use ::serde::Serialize;
use ::graph_data::LayerState;
use ::tool_support_checkpoint::{AnswerCheckpoint, Dirty};
use tool_support_completeness::completeness_json;
use tool_support_state::{index_state_json, state_completeness};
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

/// `{"head":..,"dirtyHash":..,"pending":..,"fresh":..,"waitedMs":..,"timedOut":..[,"syncError":..][,"completeness":..],
/// "indexState":[..]}` without a newline. A missing head or pending count is `null`; `dirtyHash` is `null` when the tree is clean (or git
/// could not tell) and the hash of the uncommitted changes otherwise; `syncError` appears only when a sync failed;
/// `completeness` appears only when a layer of `states` is unfinished or unrecorded, holding `incomplete-index` alone
/// (`state_completeness`; SPEC-ting-server rule 56); `indexState` is `states` (`index_state_json`), the last
/// key.
pub fn format_checkpoint_json(cp: &AnswerCheckpoint, states: &[LayerState]) -> String {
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
        completeness: state_completeness(states).as_ref().map(completeness_json),
        index_state: index_state_json(states),
    })
    // Serializing strings, numbers, booleans and a `Value` into a String cannot fail.
    .unwrap_or_default()
}
