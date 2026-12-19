use super::building_write_reply::building_write_reply;
use ::server_core::protocol::QueuedPlace;
use serde_json::json;

#[test]
fn zut_building_write_reply_includes_only_a_known_place() {
    for (place, expected) in [
        (None, json!({"routed":true,"result":{"building":true}})),
        (Some(QueuedPlace::default()), json!({"routed":true,"result":{"building":true,"queuePlace":0}})),
        (
            Some(QueuedPlace { jobs_ahead: 1, cold_builds_ahead: 2 }),
            json!({"routed":true,"result":{"building":true,"queuePlace":1,"coldBuildsAhead":2}}),
        ),
    ] {
        assert_eq!(building_write_reply(place), expected, "{place:?}");
    }
}
