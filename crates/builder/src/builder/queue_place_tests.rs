// codechi:test zut
use super::QueuePlace;

#[test]
fn queue_place_round_trips_each_wire_value() {
    for (place, wire) in [
        (
            QueuePlace::Queued { jobs_ahead: 2, cold_builds_ahead: 1 },
            r#"{"place":"queued","jobsAhead":2,"coldBuildsAhead":1}"#,
        ),
        (QueuePlace::Running, r#"{"place":"running"}"#),
        (QueuePlace::NotQueued, r#"{"place":"notQueued"}"#),
        (QueuePlace::OlderFormat, r#"{"place":"olderFormat"}"#),
    ] {
        assert_eq!(serde_json::to_string(&place).unwrap(), wire);
        assert_eq!(serde_json::from_str::<QueuePlace>(wire).unwrap(), place);
    }
}
