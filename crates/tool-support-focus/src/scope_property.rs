//! The public per-call focus override shared by finding-tool schemas.
use serde_json::{json, Value};
pub fn scope_property() -> Value {
    json!({"type":"string","description":"Results stay inside the directories this session was started with (--focus). Pass \"repo\" to search the whole repository for this call. Has no effect when the session has no focus.","enum":["focus","repo"]})
}
