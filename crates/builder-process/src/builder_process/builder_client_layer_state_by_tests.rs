// codechi:test zit
mod integration {
    use std::time::{Duration, Instant};

    use super::super::builder_client_test_support::answering;
    use ::builder::LayerState;
    use ::watch_sync::WatchSyncError;

    #[test]
    fn layer_state_by_respects_the_deadline_and_decodes_the_reply() {
        for (seconds, expected) in [(0, None), (10, Some(LayerState::Running))] {
            let client = answering(r#"{"id":1,"ok":true,"result":{"state":"running"}}"#);
            let answer = client.layer_state_by("/x/r", Some("alt"), Instant::now() + Duration::from_secs(seconds));
            match expected {
                Some(value) => assert_eq!(answer, Ok(Some(value))),
                None => assert!(matches!(answer, Err(WatchSyncError::Failed(m)) if m.contains("did not answer within"))),
            }
        }
    }
}
