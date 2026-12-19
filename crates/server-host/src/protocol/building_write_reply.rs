use serde_json::{json, Value};

pub(super) fn building_write_reply(queue_place: Option<u32>) -> Value {
    let mut result = json!({"building": true});
    if let Some(place) = queue_place {
        result["queuePlace"] = place.into();
    }
    json!({"routed": true, "result": result})
}
