//! Reads rule 50's reference list from a suspects JSON answer.
use serde_json::Value;

use super::SuspectEdges;
use crate::answer_json::answer_json;

/// The edges of a `suspects` JSON answer (`{"suspects": [{"targetId", "targetName", "edges": [{"callerId",
/// "callerName", ...}]}]}`); None when the stdout is not such an object.
pub fn read_suspect_edges(text: &str) -> Option<SuspectEdges> {
    let json = answer_json(text)?;
    let mut edges = SuspectEdges::default();
    for target in json.get("suspects")?.as_array()? {
        let field = |value: &Value, key: &str| value.get(key).and_then(Value::as_str).map(str::to_string);
        let (target_id, target_name) = (field(target, "targetId")?, field(target, "targetName")?);
        for edge in target.get("edges")?.as_array()? {
            edges.ids.insert((field(edge, "callerId")?, target_id.clone()));
            edges.names.insert((field(edge, "callerName")?, target_name.clone()));
        }
    }
    Some(edges)
}
