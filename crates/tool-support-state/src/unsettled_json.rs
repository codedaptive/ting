//! `unsettled_json`: the JSON answer of a read whose every try saw the index change.

use serde_json::json;
use graph_data::LayerState;

use crate::{index_state_json, unsettled_state_completeness};
use tool_support_completeness::completeness_json;

/// A pretty-printed object of `completeness` (`unsettled_state_completeness(states)`: `cut-short`, and
/// `incomplete-index` when a layer is not complete; SPEC-ting-server rules 46 and 56) and `indexState` (`states`, the
/// last states seen), with no closing newline.
pub fn unsettled_json(states: &[LayerState]) -> String {
    let value = json!({
        "completeness": completeness_json(&unsettled_state_completeness(states)),
        "indexState": index_state_json(states),
    });
    // Serializing a `Value` cannot fail: every key is a string.
    serde_json::to_string_pretty(&value).unwrap_or_default()
}
