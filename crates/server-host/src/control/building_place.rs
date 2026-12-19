use ::server_core::protocol::QueuedPlace;
use serde_json::Value;

pub(super) fn building_place(reply: &Value) -> Option<Option<QueuedPlace>> {
    let result = &reply["result"];
    (reply["routed"] == true && result["building"] == true).then(|| QueuedPlace::from_json(result))
}
