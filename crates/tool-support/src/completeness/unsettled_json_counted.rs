use ::store::LayerState;
use serde_json::json;

use super::{completeness_json, index_state_json, unsettled_state_completeness_counted};

pub fn unsettled_json_counted(states: &[LayerState], pending: usize) -> String {
    let value = json!({
        "completeness": completeness_json(&unsettled_state_completeness_counted(states, pending)),
        "indexState": index_state_json(states),
    });
    serde_json::to_string_pretty(&value).unwrap_or_default()
}
