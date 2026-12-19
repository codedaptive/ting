use super::building_write_reply::building_write_reply;
use serde_json::json;

#[test]
fn zut_building_write_reply_includes_only_a_known_place() {
    for (place, expected) in [
        (None, json!({"routed":true,"result":{"building":true}})),
        (Some(0), json!({"routed":true,"result":{"building":true,"queuePlace":0}})),
    ] {
        assert_eq!(building_write_reply(place), expected, "{place:?}");
    }
}
