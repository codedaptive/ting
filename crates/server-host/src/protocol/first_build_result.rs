use ::server_core::protocol::building_answer::building_answer;
use ::server_core::protocol::{ErrorCode, ToolResult};
use serde_json::{json, Value};
use std::path::Path;

pub(super) fn first_build_result(
    root: &Path,
    queue_place: Option<u32>,
) -> Result<Value, (ErrorCode, String, Option<&'static str>)> {
    let (note, _) = building_answer(root, queue_place, false);
    let mut result = serde_json::to_value(ToolResult::text(note))
        .map_err(|e| (ErrorCode::InternalError, format!("Internal error: {e}"), None))?;
    if let Some(object) = result.as_object_mut() {
        object.insert("indexBuild".into(), json!(if queue_place.is_some() { "queued" } else { "building" }));
        if let Some(place) = queue_place {
            object.insert("queuePlace".into(), json!(place));
        }
        object.insert("indexRoot".into(), json!(root));
        object.insert("rebuildInProgress".into(), json!(false));
    }
    Ok(result)
}
