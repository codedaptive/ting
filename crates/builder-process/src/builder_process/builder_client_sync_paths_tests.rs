// codechi:test rit
use super::builder_client_test_support::answering;
use ::builder::{PathsSync, RefusalReason, RefusedPath};
use ::watch_sync::WatchSyncError;

mod integration {
    use super::*;

    #[test]
    fn sync_paths_answers_the_builders_paths_sync_or_its_failure() {
        let rows: [(&str, &str, Result<PathsSync, WatchSyncError>); 2] = [
            (
                "a paths-sync answer",
                r#"{"id":1,"ok":true,"result":{"accepted":["src/a.rs","src/b.rs"],"refused":[{"path":"../x.rs","reason":"outsideRoot"},{"path":"notes.bin","reason":"notIndexable"},{"path":"target/c.rs","reason":"ignored"}],"changed":2}}"#,
                Ok(PathsSync {
                    accepted: vec!["src/a.rs".into(), "src/b.rs".into()],
                    refused: vec![
                        RefusedPath { path: "../x.rs".into(), reason: RefusalReason::OutsideRoot },
                        RefusedPath { path: "notes.bin".into(), reason: RefusalReason::NotIndexable },
                        RefusedPath { path: "target/c.rs".into(), reason: RefusalReason::Ignored },
                    ],
                    changed: 2,
                }),
            ),
            (
                "a reply with no result",
                r#"{"id":1,"ok":true}"#,
                Err(WatchSyncError::Failed("the index builder's syncPaths reply is not a paths-sync answer".into())),
            ),
        ];
        let paths = ["src/a.rs".to_string(), "../x.rs".to_string()];
        for (case, answer, expected) in rows {
            assert_eq!(answering(answer).sync_paths("/x/r", &paths), expected, "{case}");
        }
    }
}
