// codechi:test zit
use super::builder_test_support::idle_shared;
use super::builder_test_support::default_key;
use super::seed_job::seed_job;
use crate::{JobKind, QueuedJob};
use ::watch_sync::WatchSyncError;

#[test]
fn zit_missing_source_is_refused() {
    let (shared, _) = idle_shared("seed_job-missing-source");
    let job = QueuedJob {
        id: "seed".into(), kind: JobKind::Seed, root: "/t".into(), folder: None, paths: vec![],
        also_roots: vec![], attempt: 0, not_before_ms: 0, size: Default::default(),
    };
    shared.lock().building.insert(default_key("/t"));
    assert_eq!(seed_job(&shared, &job), Err(WatchSyncError::Failed("a seed job names no source".into())));
    assert!(!shared.lock().building.contains(&default_key("/t")));
}
