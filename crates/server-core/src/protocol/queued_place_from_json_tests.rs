// codechi:test zut
use super::QueuedPlace;
use serde_json::json;

#[test]
fn zut_queue_place_requires_a_job_count_and_defaults_the_cold_count() {
    for (object, expected) in [
        (json!({"coldBuildsAhead": 1}), None),
        (json!({"queuePlace": "1"}), None),
        (json!({"queuePlace": 4294967296_u64}), None),
        (json!({"queuePlace": 0}), Some((0, 0))),
        (json!({"queuePlace": 2, "coldBuildsAhead": 0}), Some((2, 0))),
        (json!({"queuePlace": 2, "coldBuildsAhead": 3}), Some((2, 3))),
        (json!({"queuePlace": 2, "coldBuildsAhead": "3"}), Some((2, 0))),
    ] {
        assert_eq!(QueuedPlace::from_json(&object).map(|p| (p.jobs_ahead, p.cold_builds_ahead)), expected, "{object}");
    }
}
