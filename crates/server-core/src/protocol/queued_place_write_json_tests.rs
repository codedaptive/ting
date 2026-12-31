// codechi:test zut
use super::QueuedPlace;
use serde_json::{json, Value};

#[test]
fn zut_write_json_includes_only_nonzero_cold_counts() {
    for (jobs_ahead, cold_builds_ahead, input, expected) in [
        (0, 0, json!({}), json!({"queuePlace": 0})),
        (2, 0, json!({"queuePlace": "old"}), json!({"queuePlace": 2})),
        (0, 1, json!({"building": true}), json!({"building": true, "queuePlace": 0, "coldBuildsAhead": 1})),
        (2, 3, json!({"coldBuildsAhead": 0}), json!({"queuePlace": 2, "coldBuildsAhead": 3})),
    ] {
        let Value::Object(mut object) = input else { unreachable!() };
        QueuedPlace { jobs_ahead, cold_builds_ahead }.write_json(&mut object);
        assert_eq!(Value::Object(object), expected, "{jobs_ahead}, {cold_builds_ahead}");
    }
}
