//! `merge_extra_json`: a node row's extra-properties JSON laid over the decoded node.

use ::shared_model::Node;
use crate::control::KernelError;

/// `node` with each key of the JSON object `extra` set on it, as the fork's `Object.assign(node, JSON.parse(extra))`
/// does. The fork's `Node` is an open object; ours is a closed struct, so a key it has no field for is dropped. JSON
/// that is not an object, or a value of the wrong type for its field, is a decode error.
pub(crate) fn merge_extra_json(node: Node, extra: &str) -> Result<Node, KernelError> {
    let decode_error = |e: serde_json::Error| KernelError::Decode(format!("node extra JSON: {e}"));
    let extra: serde_json::Map<String, serde_json::Value> = serde_json::from_str(extra).map_err(decode_error)?;
    let mut merged = serde_json::to_value(node).map_err(decode_error)?;
    if let serde_json::Value::Object(fields) = &mut merged {
        fields.extend(extra);
    }
    serde_json::from_value(merged).map_err(decode_error)
}
