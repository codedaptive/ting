// codechi:test rit
use super::apply_message::apply_message;
use super::build_ask::BuildAsk;
use super::builder_client_test_support::{script, LIMIT};
use super::when_up::when_up;
use super::BuilderClient;
use ::builder::BuildAnswer;
use ::watch_sync::WatchSyncError;

/// The failure the stand-in answers to anything but the expected `index` request.
const NOT_INDEX: &str = "not the index request";

/// A builder answering its first request with `answer` when it is `index` of `/x/r` with id 1, and with a
/// `NOT_INDEX` failure otherwise.
fn answering(answer: &str) -> BuilderClient {
    let body = format!(
        r#"printf '{{"op":"ready","pid":1}}\n'; read -r line
case "$line" in
  *'"op":"index","id":1,"root":"/x/r"}}'*)
    printf '{{"op":"freshness","state":{{"root":"/x/r","watching":true,"degradedReason":null,"recovering":false,"pendingFiles":[]}}}}\n'
    printf '%s\n' '{answer}';;
  *) printf '{{"id":1,"ok":false,"error":"{NOT_INDEX}","errorName":"Error"}}\n';;
esac
read -r line"#
    );
    BuilderClient::start(script(&body).0)
}

mod integration {
    use super::*;

    #[test]
    fn index_answers_the_rebuilds_build_answer() {
        let failed_build = BuildAnswer {
            success: false,
            cancelled: false,
            files_discovered: 2,
            files_indexed: 1,
            files_unsupported: 0,
            files_skipped: 0,
            files_errored: 1,
            nodes_created: 3,
            edges_created: 0,
            references_stored: 0,
            errors: Vec::new(),
            resolution_error: Some("resolution stopped".into()),
            total_ms: 40.0,
            warnings: Vec::new(),
        };
        let not_an_answer = Err(WatchSyncError::Failed("the index builder's index reply is not a build answer".into()));
        let rows: [(&str, Result<BuildAnswer, WatchSyncError>); 5] = [
            (
                r#"{"id":1,"ok":true,"result":{"success":false,"cancelled":false,"filesDiscovered":2,"filesIndexed":1,"filesUnsupported":0,"filesSkipped":0,"filesErrored":1,"nodesCreated":3,"edgesCreated":0,"referencesStored":0,"errors":[],"resolutionError":"resolution stopped","totalMs":40.0,"warnings":[]}}"#,
                Ok(failed_build),
            ),
            (r#"{"id":1,"ok":true}"#, not_an_answer.clone()),
            (r#"{"id":1,"ok":true,"result":{"outcome":"alreadyInitialized","root":"/x/r"}}"#, not_an_answer),
            (
                r#"{"id":1,"ok":false,"error":"/x/r is not initialized","errorName":"Error"}"#,
                Err(WatchSyncError::Failed("/x/r is not initialized".into())),
            ),
            (
                r#"{"id":1,"ok":false,"error":"/x/r is not held by the index builder","errorName":"NotHeldError"}"#,
                Err(WatchSyncError::NotHeld("/x/r is not held by the index builder".into())),
            ),
        ];
        for (reply, expected) in rows {
            let client = answering(reply);
            {
                let (mut state, up) = when_up(&client.shared, client.shared.lock(), LIMIT);
                assert!(up, "{reply}: the stand-in came up");
                state.held.insert(("/x/r".into(), None), ("/x/r".into(), None));
                state.building.push((("/x/r".into(), None), BuildAsk { open: false, project_path: "/x/r".into(), anchor_root: None, folder: None }));
                apply_message(
                    &mut state,
                    serde_json::from_str(
                        r#"{"op":"freshness","state":{"root":"/x/r","watching":true,"degradedReason":null,"recovering":false,"pendingFiles":[]}}"#,
                    ).unwrap(),
                );
            }
            assert_eq!(client.index("/x/r", false), expected, "{reply}");
            let state = client.shared.lock();
            assert!(
                state.held.is_empty() && state.building.is_empty() && state.fresh.is_empty(),
                "{reply}: held, building and freshness are forgotten"
            );
        }
    }
}
