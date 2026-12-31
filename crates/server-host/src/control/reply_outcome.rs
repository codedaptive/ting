use super::ControlFailure;
use ::server_core::protocol::NOT_INITIALIZED;
use serde_json::Value;

pub(super) fn reply_outcome(mut reply: Value) -> Result<Value, ControlFailure> {
    let Some(error) = reply.get("error") else {
        return Ok(reply["result"].take());
    };
    let data = &error["data"];
    if data["errorName"] == NOT_INITIALIZED {
        if data["notReadInTime"].as_array().is_some_and(|parts| parts.iter().any(|part| part == "lineage")) {
            return Err(ControlFailure::NotInitializedWithUnreadLineage);
        }
        return Err(ControlFailure::NotInitialized);
    }
    Err(ControlFailure::Failed(error["message"].as_str().unwrap_or_default().to_string()))
}
