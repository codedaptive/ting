use super::building_place::building_place;
use serde_json::json;

#[test]
fn building_place_requires_a_routed_building_reply() {
    for (reply, expected) in [
        (json!({"routed": true, "result": {}}), None),
        (json!({"routed": true, "result": {"building": true}}), Some(None)),
        (json!({"routed": true, "result": {"building": true, "queuePlace": 3}}), Some(Some(3))),
        (json!({"routed": false, "result": {"building": true}}), None),
        (json!({"routed": true, "result": {"building": false}}), None),
    ] {
        assert_eq!(building_place(&reply), expected, "{reply}");
    }
}
