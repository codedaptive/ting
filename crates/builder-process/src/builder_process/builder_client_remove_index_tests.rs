// codechi:test rit
use super::apply_message::apply_message;
use super::build_ask::BuildAsk;
use super::builder_client_test_support::{script, LIMIT};
use super::when_up::when_up;
use super::BuilderClient;
use ::builder::RemoveAnswer;
use ::watch_sync::WatchSyncError;

/// The failure the stand-in answers to anything but the expected `removeIndex` request.
const NOT_REMOVE_INDEX: &str = "not the removeIndex request";

/// A builder answering its first request with `answer` when it is `removeIndex` of `/x/r` with id 1, after a
/// freshness push for `/x/r`, and with a `NOT_REMOVE_INDEX` failure otherwise.
fn answering(answer: &str) -> BuilderClient {
    let body = format!(
        r#"printf '{{"op":"ready","pid":1}}\n'; read -r line
case "$line" in
  *'"op":"removeIndex","id":1,"root":"/x/r"}}'*)
    printf '{{"op":"freshness","state":{{"root":"/x/r","watching":true,"degradedReason":null,"recovering":false,"pendingFiles":[]}}}}\n'
    printf '%s\n' '{answer}';;
  *) printf '{{"id":1,"ok":false,"error":"{NOT_REMOVE_INDEX}","errorName":"Error"}}\n';;
esac
read -r line"#
    );
    BuilderClient::start(script(&body).0)
}

mod integration {
    use super::*;

    #[test]
    fn remove_index_forgets_the_root_and_answers_removed() {
        let not_an_answer =
            Err(WatchSyncError::Failed("the index builder's removeIndex reply is not a removed answer".into()));
        let rows: [(&str, Result<RemoveAnswer, WatchSyncError>); 7] = [
            (
                r#"{"id":1,"ok":true,"result":{"removed":true,"kept":["keep.txt"],"keptReasons":{"keep.txt":"foreign"},"unlinked":[]}}"#,
                Ok(RemoveAnswer {
                    removed: true,
                    kept: vec!["keep.txt".into()],
                    kept_reasons: [("keep.txt".to_string(), "foreign".to_string())].into(),
                    unlinked: vec![],
                }),
            ),
            (
                r#"{"id":1,"ok":true,"result":{"removed":false,"kept":[],"keptReasons":{},"unlinked":[]}}"#,
                Ok(RemoveAnswer::default()),
            ),
            (r#"{"id":1,"ok":true}"#, not_an_answer.clone()),
            (
                r#"{"id":1,"ok":true,"result":{"removed":1,"kept":[],"keptReasons":{},"unlinked":[]}}"#,
                not_an_answer.clone(),
            ),
            (r#"{"id":1,"ok":true,"result":{"removed":true,"kept":[],"unlinked":[]}}"#, not_an_answer),
            (
                r#"{"id":1,"ok":false,"error":"cannot delete /x/r/.ccting","errorName":"Error"}"#,
                Err(WatchSyncError::Failed("cannot delete /x/r/.ccting".into())),
            ),
            (
                r#"{"id":1,"ok":false,"error":"/x/r is being written","errorName":"LockUnavailableError"}"#,
                Err(WatchSyncError::LockUnavailable("/x/r is being written".into())),
            ),
        ];
        for (reply, expected) in rows {
            let client = answering(reply);
            {
                let (mut state, up) = when_up(&client.shared, client.shared.lock(), LIMIT);
                assert!(up, "{reply}: the stand-in came up");
                state.held.insert(("/x/r".into(), None), ("/x/r".into(), None));
                state.building.push((("/x/r".into(), None), BuildAsk { project_path: "/x/r".into(), anchor_root: None, folder: None }));
                apply_message(
                    &mut state,
                    serde_json::from_str(
                        r#"{"op":"freshness","state":{"root":"/x/r","watching":true,"degradedReason":null,"recovering":false,"pendingFiles":[]}}"#,
                    )
                    .unwrap(),
                );
            }
            assert_eq!(client.remove_index("/x/r"), expected, "{reply}");
            let state = client.shared.lock();
            assert!(
                state.held.is_empty() && state.building.is_empty() && state.fresh.is_empty(),
                "{reply}: held, building and freshness are forgotten"
            );
        }
    }
}
