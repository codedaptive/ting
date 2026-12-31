// codechi:test rit
use super::builder_client_test_support::script;
use super::BuilderClient;
use ::builder::{BuildAnswer, InitAnswer};
use ::watch_sync::WatchSyncError;

/// The failure the stand-in answers to anything but the expected `init` request.
const NOT_INIT: &str = "not the init request";

/// A builder answering its first request with `answer` when it is `init` of `/x/r` with id 1, and with a `NOT_INIT`
/// failure otherwise.
fn answering(answer: &str) -> BuilderClient {
    let body = format!(
        r#"printf '{{"op":"ready","pid":1}}\n'; read -r line
case "$line" in
  *'"op":"init","id":1,"root":"/x/r"}}'*) printf '%s\n' '{answer}';;
  *) printf '{{"id":1,"ok":false,"error":"{NOT_INIT}","errorName":"Error"}}\n';;
esac
read -r line"#
    );
    BuilderClient::start(script(&body).0)
}

mod integration {
    use super::*;

    #[test]
    fn init_answers_the_builders_init_answer() {
        let build = BuildAnswer {
            success: true,
            cancelled: false,
            files_discovered: 3,
            files_indexed: 2,
            files_unsupported: 1,
            files_skipped: 0,
            files_errored: 0,
            nodes_created: 7,
            edges_created: 4,
            references_stored: 5,
            errors: Vec::new(),
            resolution_error: None,
            total_ms: 12.5,
            warnings: vec!["slow disk".into()],
        };
        let not_an_answer = Err(WatchSyncError::Failed("the index builder's init reply is not an init answer".into()));
        let rows: [(&str, Result<InitAnswer, WatchSyncError>); 7] = [
            (
                r#"{"id":1,"ok":true,"result":{"outcome":"built","build":{"success":true,"cancelled":false,"filesDiscovered":3,"filesIndexed":2,"filesUnsupported":1,"filesSkipped":0,"filesErrored":0,"nodesCreated":7,"edgesCreated":4,"referencesStored":5,"errors":[],"resolutionError":null,"totalMs":12.5,"warnings":["slow disk"]}}}"#,
                Ok(InitAnswer::Built { build: build.clone(), schemaless_rebuilt: false }),
            ),
            (
                r#"{"id":1,"ok":true,"result":{"outcome":"built","build":{"success":true,"cancelled":false,"filesDiscovered":3,"filesIndexed":2,"filesUnsupported":1,"filesSkipped":0,"filesErrored":0,"nodesCreated":7,"edgesCreated":4,"referencesStored":5,"errors":[],"resolutionError":null,"totalMs":12.5,"warnings":["slow disk"]},"schemalessRebuilt":true}}"#,
                Ok(InitAnswer::Built { build, schemaless_rebuilt: true }),
            ),
            (
                r#"{"id":1,"ok":true,"result":{"outcome":"alreadyInitialized","root":"/x/r"}}"#,
                Ok(InitAnswer::AlreadyInitialized { root: "/x/r".into() }),
            ),
            (r#"{"id":1,"ok":true}"#, not_an_answer.clone()),
            (r#"{"id":1,"ok":true,"result":{"removed":true}}"#, not_an_answer),
            (
                r#"{"id":1,"ok":false,"error":"/x/r cannot be indexed","errorName":"Error"}"#,
                Err(WatchSyncError::Failed("/x/r cannot be indexed".into())),
            ),
            (
                r#"{"id":1,"ok":false,"error":"/x/r is being written","errorName":"LockUnavailableError"}"#,
                Err(WatchSyncError::LockUnavailable("/x/r is being written".into())),
            ),
        ];
        for (reply, expected) in rows {
            assert_eq!(answering(reply).init("/x/r"), expected, "{reply}");
        }
    }
}
