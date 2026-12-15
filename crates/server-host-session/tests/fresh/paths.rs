use server_builder_fake::RecordingBuilder;
use ::tool_protocol::{PathsSync, RefusalReason, RefusedPath};
use tool_protocol::{contracts::fresh_sync, FreshSyncError};
use ::watch_sync_errors::WatchSyncError;
use server_host_session::builder::BuilderFreshSync;
use std::path::{Path, PathBuf};
use std::sync::Arc;

#[test]
fn sync_paths_translates_the_builders_answer() {
    let synced = PathsSync {
        accepted: vec!["src/a.rs".into()],
        refused: vec![RefusedPath { path: "../x.rs".into(), reason: RefusalReason::OutsideRoot }],
        changed: 1,
    };
    let rows: [(&str, Option<Result<PathsSync, WatchSyncError>>, Result<PathsSync, FreshSyncError>); 5] = [
        ("no builder", None, Err(FreshSyncError::NoBuilder)),
        ("an answer", Some(Ok(synced.clone())), Ok(synced)),
        (
            "a held lock",
            Some(Err(WatchSyncError::LockUnavailable("m".into()))),
            Err(FreshSyncError::LockContended("m".into())),
        ),
        (
            "a failure",
            Some(Err(WatchSyncError::Failed("sync failed: Ω".into()))),
            Err(FreshSyncError::Failed("sync failed: Ω".into())),
        ),
        (
            "a root not held",
            Some(Err(WatchSyncError::NotHeld("not held: Ω".into()))),
            Err(FreshSyncError::Failed("not held: Ω".into())),
        ),
    ];
    let paths = vec!["src/a.rs".to_string(), "../x.rs".to_string()];
    for (case, answer, expected) in rows {
        let mut fake = RecordingBuilder::default();
        fake.paths = answer;
        let builder = Arc::new(fake);
        fresh_sync::paths(&BuilderFreshSync::new(builder.clone()), Path::new("/fresh/root/../other"), &paths, expected);
        assert_eq!(
            *builder.path_requests.lock().unwrap(),
            [(PathBuf::from("/fresh/root/../other"), paths.clone())],
            "{case}"
        );
    }
}
