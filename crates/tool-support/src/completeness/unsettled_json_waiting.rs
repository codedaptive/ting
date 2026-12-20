use ::store::LayerState;
use serde_json::json;

use super::{completeness_json, index_state_json, unsettled_state_completeness};



pub fn unsettled_json_waiting(states: &[LayerState], waiting: usize) -> String {
    let value = json!({
        "completeness": completeness_json(&unsettled_state_completeness(states, waiting)),
        "indexState": index_state_json(states),
    });

    serde_json::to_string_pretty(&value).unwrap_or_default()
}
