// codechi:test rit
use super::build_ask::BuildAsk;
use super::builder_client_test_support::{script, HANG};
use super::when_up::when_up;
use super::BuilderClient;
use ::watch_sync::WatchSyncError;

const NOT_QUEUE_EMPTY: &str = "not a queueEmpty request";

fn answering(answer: &str) -> BuilderClient {
    let body = format!(
        r#"printf '{{"op":"ready","pid":1}}\n'; read -r line
case "$line" in
  *'"op":"queueEmpty"'*'"id":1}}'|*'"id":1,'*'"op":"queueEmpty"'*) printf '%s\n' '{answer}';;
  *) printf '{{"id":1,"ok":false,"error":"{NOT_QUEUE_EMPTY}","errorName":"Error"}}\n';;
esac
read -r line"#
    );
    BuilderClient::start(script(&body).0)
}

mod integration {
    use super::*;

    #[test]
    fn queue_empty_sends_the_request_and_returns_the_empty_flag() {
        for (answer, expected) in [
            (r#"{"id":1,"ok":true,"result":{"empty":true}}"#, true),
            (r#"{"id":1,"ok":true,"result":{"empty":false}}"#, false),
        ] {
            assert_eq!(answering(answer).queue_empty(), Ok(expected), "{answer}");
        }
    }

    #[test]
    fn pending_resends_count_as_work_only_between_builders() {
        for (name, up, held, expected, next_id) in [
            ("down, held", false, true, false, 1),
            ("down, building", false, false, false, 1),
            ("up, held", true, true, true, 2),
        ] {
            let client = answering(r#"{"id":1,"ok":true,"result":{"empty":true}}"#);
            let (mut state, ready) = when_up(&client.shared, client.shared.lock(), HANG);
            assert!(ready, "{name}");
            state.up = up;
            let root = ("/x/r".into(), None);
            if held {
                state.held.insert(root.clone(), root);
            } else {
                state.building.push((root, BuildAsk { project_path: "/x/r".into(), anchor_root: None, folder: None, open: false }));
            }
            drop(state);
            assert_eq!(client.queue_empty(), Ok(expected), "{name}");
            assert_eq!(client.shared.lock().next_id, next_id, "{name}");
        }
    }

    #[test]
    fn a_queue_empty_reply_without_a_boolean_empty_is_a_failure() {
        for answer in [r#"{"id":1,"ok":true}"#, r#"{"id":1,"ok":true,"result":{"empty":"no"}}"#] {
            match answering(answer).queue_empty() {
                Err(WatchSyncError::Failed(message)) => assert_ne!(message, NOT_QUEUE_EMPTY, "{answer}"),
                other => panic!("{answer}: expected a failure, got {other:?}"),
            }
        }
    }
}
