//! `read_only_annotations`: the MCP annotations every built-in tool carries.

use serde_json::{json, Value};

/// The fork's `READ_ONLY_ANNOTATIONS`: the tools read the index and change nothing, so a client may call them
/// without asking and repeat a call freely.
pub fn read_only_annotations() -> Value {
    json!({
        "readOnlyHint": true,
        "destructiveHint": false,
        "idempotentHint": true,
        "openWorldHint": false,
    })
}
