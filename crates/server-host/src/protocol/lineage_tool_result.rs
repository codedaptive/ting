use ::server_core::protocol::lineage_guidance;
use serde_json::{json, Value};
use std::path::Path;

pub(super) fn lineage_tool_result(root: &Path, levels: usize) -> Value {
    json!({"message": lineage_guidance(root, levels)})
}
