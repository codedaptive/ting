use super::building_place::building_place;
use super::write_guidance::write_guidance;
use super::{ControlFailure, WriteAnswer};
use ::builder::SyncAnswer;
use serde_json::{json, Value};

const NOT_AN_ANSWER: &str = "the Ting server's sync reply is not a sync answer";

pub(super) fn sync_reply_answer(mut result: Value) -> Result<WriteAnswer<SyncAnswer>, ControlFailure> {
    if let Some(guidance) = write_guidance(&result) {
        return Ok(WriteAnswer::Guidance(guidance));
    }
    if result["routed"] == json!(false) {
        return Err(ControlFailure::Failed(result["reason"].as_str().unwrap_or_default().to_string()));
    }
    if let Some(place) = building_place(&result) {
        return Ok(WriteAnswer::Building(place));
    }
    let routed = result["routed"] == json!(true);
    let sync = result.get_mut("result").and_then(|inner| inner.get_mut("sync")).filter(|_| routed).map(Value::take);
    sync.and_then(|sync| serde_json::from_value(sync).ok())
        .map(WriteAnswer::Done)
        .ok_or_else(|| ControlFailure::Failed(NOT_AN_ANSWER.to_string()))
}
