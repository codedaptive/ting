// codechi:test rit
use super::builder_client_test_support::script;
use super::BuilderClient;
use ::watch_sync::WatchSyncError;

/// The failure a builder answers any first request other than `cleanUpQueue` with.
const NOT_CLEAN_UP: &str = "not a cleanUpQueue request";

/// A builder answering its first request with `answer` when that request is `cleanUpQueue` with id 1, and with a
/// `NOT_CLEAN_UP` failure otherwise.
fn answering(answer: &str) -> BuilderClient {
    let body = format!(
        r#"printf '{{"op":"ready","pid":1}}\n'; read -r line
case "$line" in
  *'"op":"cleanUpQueue"'*'"id":1'*|*'"id":1'*'"op":"cleanUpQueue"'*) printf '%s\n' '{answer}';;
  *) printf '{{"id":1,"ok":false,"error":"{NOT_CLEAN_UP}","errorName":"Error"}}\n';;
esac
read -r line"#
    );
    BuilderClient::start(script(&body).0)
}

mod integration {
    use super::*;

    #[test]
    fn clean_up_queue_sends_the_request_and_returns_the_removed_count() {
        assert_eq!(answering(r#"{"id":1,"ok":true,"result":{"removed":0}}"#).clean_up_queue(), Ok(0));
    }

    #[test]
    fn a_clean_up_reply_without_a_numeric_removed_is_a_failure() {
        for answer in [r#"{"id":1,"ok":true}"#, r#"{"id":1,"ok":true,"result":{"removed":"none"}}"#] {
            match answering(answer).clean_up_queue() {
                Err(WatchSyncError::Failed(message)) => assert_ne!(message, NOT_CLEAN_UP, "the request reached the builder"),
                other => panic!("{answer}: expected a failure, got {other:?}"),
            }
        }
    }
}
