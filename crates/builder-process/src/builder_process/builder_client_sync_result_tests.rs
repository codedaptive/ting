// codechi:test rit
use super::builder_client_test_support::script;
use super::BuilderClient;
use ::builder::{BuildAnswer, SyncAnswer};
use ::watch_sync::WatchSyncError;

/// The failure the stand-in answers to anything but the expected `sync` request.
const NOT_SYNC: &str = "not the sync request";

/// A builder answering its first request with `answer` when it is `sync` of `/x/r` with id 1, and with a `NOT_SYNC`
/// failure otherwise.
fn answering(answer: &str) -> BuilderClient {
    let body = format!(
        r#"printf '{{"op":"ready","pid":1}}\n'; read -r line
case "$line" in
  *'"op":"sync","id":1,"root":"/x/r"}}'*) printf '%s\n' '{answer}';;
  *) printf '{{"id":1,"ok":false,"error":"{NOT_SYNC}","errorName":"Error"}}\n';;
esac
read -r line"#
    );
    BuilderClient::start(script(&body).0)
}

mod integration {
    use super::*;

    #[test]
    fn sync_result_answers_the_replys_sync_and_never_a_reply_without_one() {
        let synced = SyncAnswer {
            success: true,
            cancelled: false,
            files_checked: 4,
            added: vec!["src/b.rs".into()],
            modified: vec!["src/a.rs".into()],
            removed: vec!["src/c.rs".into()],
            unchanged: 1,
            failed: Vec::new(),
            not_read: vec!["src/d.rs".into()],
            nodes_removed: 2,
            edges_reattached: 1,
            references_resurrected: 0,
            extraction: BuildAnswer {
                success: true,
                cancelled: false,
                files_discovered: 2,
                files_indexed: 2,
                files_unsupported: 0,
                files_skipped: 0,
                files_errored: 0,
                nodes_created: 5,
                edges_created: 3,
                references_stored: 1,
                errors: Vec::new(),
                resolution_error: None,
                total_ms: 8.0,
                warnings: Vec::new(),
            },
            warnings: Vec::new(),
        };
        let not_a_sync = Err(WatchSyncError::Failed("the index builder's sync reply is not a sync result".into()));
        let rows: [(&str, Result<SyncAnswer, WatchSyncError>); 7] = [
            (
                r#"{"id":1,"ok":true,"result":{"filesChanged":3,"sync":{"success":true,"cancelled":false,"filesChecked":4,"added":["src/b.rs"],"modified":["src/a.rs"],"removed":["src/c.rs"],"unchanged":1,"failed":[],"notRead":["src/d.rs"],"nodesRemoved":2,"edgesReattached":1,"referencesResurrected":0,"extraction":{"success":true,"cancelled":false,"filesDiscovered":2,"filesIndexed":2,"filesUnsupported":0,"filesSkipped":0,"filesErrored":0,"nodesCreated":5,"edgesCreated":3,"referencesStored":1,"errors":[],"resolutionError":null,"totalMs":8.0,"warnings":[]},"warnings":[]}}}"#,
                Ok(synced),
            ),
            (r#"{"id":1,"ok":true,"result":{"filesChanged":0}}"#, not_a_sync.clone()),
            (r#"{"id":1,"ok":true}"#, not_a_sync.clone()),
            (r#"{"id":1,"ok":true,"result":4}"#, not_a_sync.clone()),
            (r#"{"id":1,"ok":true,"result":{"filesChanged":1,"sync":{"added":3}}}"#, not_a_sync),
            (
                r#"{"id":1,"ok":false,"error":"/x/r is not held by the index builder","errorName":"NotHeldError"}"#,
                Err(WatchSyncError::NotHeld("/x/r is not held by the index builder".into())),
            ),
            (
                r#"{"id":1,"ok":false,"error":"held elsewhere","errorName":"LockUnavailableError"}"#,
                Err(WatchSyncError::LockUnavailable("held elsewhere".into())),
            ),
        ];
        for (reply, expected) in rows {
            assert_eq!(answering(reply).sync_result("/x/r"), expected, "{reply}");
        }
    }
}
