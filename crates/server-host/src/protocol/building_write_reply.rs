use ::server_core::protocol::QueuedPlace;
use serde_json::{json, Map, Value};

pub(super) fn building_write_reply(queue_place: Option<QueuedPlace>) -> Value {
    let mut result = Map::new();
    result.insert("building".into(), true.into());
    if let Some(place) = queue_place {
        place.write_json(&mut result);
    }
    json!({"routed": true, "result": result})
}
