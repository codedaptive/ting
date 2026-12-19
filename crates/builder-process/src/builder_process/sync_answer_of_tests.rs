// codechi:test zut
use super::sync_answer_of::sync_answer_of;
use ::watch_sync::WatchSyncError;
use serde_json::json;

#[test]
fn a_sync_reply_answers_its_sync_and_anything_else_is_not_a_sync() {
    let sync = json!({"success":true,"cancelled":false,"filesChecked":4,"added":["src/b.rs"],"modified":[],"removed":[],
        "unchanged":3,"failed":[],"nodesRemoved":0,"edgesReattached":0,"referencesResurrected":0,
        "extraction":{"success":true,"cancelled":false,"filesDiscovered":1,"filesIndexed":1,"filesUnsupported":0,
            "filesSkipped":0,"filesErrored":0,"nodesCreated":2,"edgesCreated":0,"referencesStored":0,"errors":[],
            "resolutionError":null,"totalMs":1.0,"warnings":[]},"warnings":[]});
    let not_a_sync = Err(WatchSyncError::Failed("the index builder's sync reply is not a sync result".into()));
    let rows = [
        ("a sync", Some(json!({"filesChanged": 1, "sync": sync})), None),
        ("files changed 0 with no sync", Some(json!({"filesChanged": 0})), Some(not_a_sync.clone())),
        ("no result", None, Some(not_a_sync.clone())),
        ("a sync that is not one", Some(json!({"filesChanged": 1, "sync": {"added": 3}})), Some(not_a_sync)),
    ];
    for (name, result, failure) in rows {
        let answer = sync_answer_of(result);
        match failure {
            Some(expected) => assert_eq!(answer, expected, "{name}"),
            None => {
                let synced = answer.expect(name).expect(name);
                assert_eq!((synced.files_checked, synced.added), (4, vec!["src/b.rs".to_string()]), "{name}");
            }
        }
    }
}
