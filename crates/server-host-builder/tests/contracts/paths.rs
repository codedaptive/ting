use ::builder::{PathsSync, RefusalReason, RefusedPath};
use ::server_core_fresh::protocol::{FreshSync, FreshSyncError};
use ::watch_sync::WatchSyncError;
use server_host_builder::builder::{BuilderFreshSync, ProjectBuilder, ProjectEnsureOutcome};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

struct PathsBuilder {
    answer: Option<Result<PathsSync, WatchSyncError>>,
    asked: Mutex<Vec<(PathBuf, Vec<String>)>>,
}

impl ProjectBuilder for PathsBuilder {
    fn ensure(&self, _: &Path, _: &Path) -> ProjectEnsureOutcome {
        ProjectEnsureOutcome::default()
    }

    fn sync_paths(&self, root: &Path, paths: &[String]) -> Option<Result<PathsSync, WatchSyncError>> {
        self.asked.lock().unwrap().push((root.to_path_buf(), paths.to_vec()));
        self.answer.clone()
    }

    fn release(&self, _: &Path) {}
    fn stop(&self) {}
}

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
        let builder = Arc::new(PathsBuilder { answer, asked: Mutex::new(Vec::new()) });
        assert_eq!(
            BuilderFreshSync::new(builder.clone()).sync_paths(Path::new("/fresh/root/../other"), &paths),
            expected,
            "{case}"
        );
        assert_eq!(
            *builder.asked.lock().unwrap(),
            [(PathBuf::from("/fresh/root/../other"), paths.clone())],
            "{case}"
        );
    }
}
