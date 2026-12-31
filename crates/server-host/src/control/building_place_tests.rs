use super::building_place::building_place;
use ::server_core::protocol::QueuedPlace;
use serde_json::json;

#[test]
fn building_place_requires_a_routed_building_reply() {
    let place = |jobs_ahead, cold_builds_ahead| Some(Some(QueuedPlace { jobs_ahead, cold_builds_ahead }));
    for (reply, expected) in [
        (json!({"routed": true, "result": {}}), None),
        (json!({"routed": true, "result": {"building": true}}), Some(None)),
        (json!({"routed": true, "result": {"building": true, "queuePlace": 3}}), place(3, 0)),
        (json!({"routed": true, "result": {"building": true, "queuePlace": 3, "coldBuildsAhead": 2}}), place(3, 2)),
        (json!({"routed": false, "result": {"building": true}}), None),
        (json!({"routed": true, "result": {"building": false}}), None),
    ] {
        assert_eq!(building_place(&reply), expected, "{reply}");
    }
}
