//! `with_answer_checkpoint_properties`: a tool definition with the optional `fresh` and `checkpoint` properties
//! (fork 4fdda779 src/mcp/tools.ts:2067-2094).

use serde_json::{json, Value};

/// Appends `fresh` then `checkpoint` to `inputSchema.properties`, creating the object when missing; `required` and
/// everything else are untouched. The properties carry the fork's names and types (fork 4fdda779
/// src/mcp/tools.ts:2067-2094). Both descriptions are the fork's: `fresh`'s (tools.ts:2074) and `checkpoint`'s
/// (tools.ts:2078).
pub fn with_answer_checkpoint_properties(mut definition: Value) -> Value {
    let Some(schema) = definition.get_mut("inputSchema").and_then(Value::as_object_mut) else {
        return definition;
    };
    let properties = schema.entry("properties").or_insert_with(|| json!({}));
    if let Some(properties) = properties.as_object_mut() {
        properties.insert("fresh".into(), json!({
            "type": "boolean",
            "description": "Wait (bounded) until the index matches the working tree, then answer; ends a successful answer with a Checkpoint line.",
        }));
        properties.insert("checkpoint".into(), json!({
            "type": "boolean",
            "description": "End the answer with a Checkpoint line (git HEAD, hash of uncommitted changes, files the index has not caught up with) without waiting.",
        }));
    }
    definition
}
