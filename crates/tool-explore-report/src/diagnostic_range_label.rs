//! Line endpoints are ungrouped: commas separate spans, not thousands within one line number.
use serde_json::Value;
pub(super) fn diagnostic_range_label(range: &Value) -> String {
    let a = range[0].as_u64().unwrap_or(0);
    let b = range[1].as_u64().unwrap_or(0);
    if a == b {
        a.to_string()
    } else {
        format!("{a}-{b}")
    }
}
