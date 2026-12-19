// codechi:test zit
mod integration {
    use std::time::{Duration, Instant};

    use super::super::builder_client_test_support::answering;
    use ::builder::QueuePlace;
    use ::watch_sync::WatchSyncError;

    #[test]
    fn queue_place_by_respects_the_deadline_and_decodes_the_reply() {
        for (seconds, expected) in [(0, None), (10, Some(QueuePlace::Queued { jobs_ahead: 3, cold_builds_ahead: 0 }))] {
            let client = answering(r#"{"id":1,"ok":true,"result":{"place":"queued","jobsAhead":3}}"#);
            let answer = client.queue_place_by("/x/r", Some("alt"), Instant::now() + Duration::from_secs(seconds));
            match expected {
                Some(value) => assert_eq!(answer, Ok(value)),
                None => assert!(matches!(answer, Err(WatchSyncError::Failed(m)) if m.contains("did not answer within"))),
            }
        }
    }
}
