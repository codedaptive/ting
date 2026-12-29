// codechi:test rit
use super::test_builder::RecordingBuilder;
use super::{BuilderFreshSync, ProjectBuilder, ProjectEnsureOutcome};
use ::builder::{BuildAnswer, PathsSync, RefusalReason, RefusedPath, SyncAnswer};
use ::server_core::protocol::{FreshSync, FreshSyncError, FreshSyncRace, PathsSyncRace, QueuePlace};
use ::watch_sync::WatchSyncError;
use std::path::{Path, PathBuf};
use std::sync::{mpsc, Arc, Mutex};
use std::time::Duration;

/// A sync that added `added` files, modified one and removed one; its other counts are set so a wrong sum shows.
fn synced(added: usize) -> SyncAnswer {
    SyncAnswer {
        success: true,
        cancelled: false,
        files_checked: 9,
        added: (0..added).map(|i| format!("src/a{i}.rs")).collect(),
        modified: vec!["src/m.rs".into()],
        removed: vec!["src/r.rs".into()],
        unchanged: 5,
        failed: vec!["src/f.rs".into()],
        nodes_removed: 3,
        edges_reattached: 2,
        references_resurrected: 1,
        extraction: BuildAnswer {
            success: true,
            cancelled: false,
            files_discovered: 3,
            files_indexed: 3,
            files_unsupported: 0,
            files_skipped: 0,
            files_errored: 0,
            nodes_created: 7,
            edges_created: 6,
            references_stored: 4,
            errors: vec![],
            resolution_error: None,
            total_ms: 1.0,
            warnings: vec![],
        },
        warnings: vec![],
    }
}

struct FakeBuilder {
    queue_place: Option<QueuePlace>,
    ask: std::sync::OnceLock<bool>,
    answer: Option<Result<SyncAnswer, WatchSyncError>>,
    roots: Mutex<Vec<PathBuf>>,
}

impl ProjectBuilder for FakeBuilder {
    fn queue_place_in(&self, _: &Path, _: Option<&str>, ask: bool) -> Option<QueuePlace> {
        assert!(matches!(self.answer, Some(Err(WatchSyncError::NotHeld(_)))));
        self.ask.set(ask).unwrap();
        self.queue_place.clone()
    }

    fn ensure(&self, _: &Path, _: &Path) -> ProjectEnsureOutcome {
        ProjectEnsureOutcome::default()
    }

    fn sync(&self, root: &Path) -> Option<Result<SyncAnswer, WatchSyncError>> {
        self.roots.lock().unwrap().push(root.to_path_buf());
        self.answer.clone()
    }

    fn release(&self, _: &Path) {}
    fn stop(&self) {}
}

fn builder(answer: Option<Result<SyncAnswer, WatchSyncError>>) -> Arc<FakeBuilder> {
    Arc::new(FakeBuilder { answer, queue_place: None, ask: Default::default(), roots: Mutex::new(Vec::new()) })
}

#[test]
fn zut_hold_asks_the_builder_to_ensure_the_root_anchored_at_itself() {
    let builder = Arc::new(RecordingBuilder::default());
    BuilderFreshSync::new(builder.clone()).hold(Path::new("/fresh/root"));
    assert_eq!(builder.asked(), ["ensure /fresh/root /fresh/root"]);
}

#[test]
fn zut_sync_now_counts_the_files_the_sync_added_modified_or_removed() {
    let failed = Err(FreshSyncError::Failed("the sync did not finish".into()));
    for (case, answer, expected) in [
        ("2 added, 1 modified, 1 removed", synced(2), Ok(4)),
        ("no changes", super::synced(&[], &[], &[]), Ok(0)),
        ("unfinished", SyncAnswer { success: false, ..synced(2) }, failed.clone()),
        ("cancelled", SyncAnswer { cancelled: true, ..synced(2) }, failed),
    ] {
        let handle = BuilderFreshSync::new(builder(Some(Ok(answer))));
        assert_eq!(handle.sync_now(Path::new("/fresh/root")), expected, "{case}");
    }
}

#[test]
fn zut_sync_now_records_a_queue_place_only_for_not_held() {
    let queued = Some(QueuePlace::Queued { jobs_ahead: 2, cold_builds_ahead: 0 });
    for (case, error, queue_place, expected) in [
        ("queued", WatchSyncError::NotHeld("x".into()), queued.clone(), Some(QueuePlace::Queued { jobs_ahead: 2, cold_builds_ahead: 0 })),
        ("running", WatchSyncError::NotHeld("x".into()), Some(QueuePlace::Running), Some(QueuePlace::Running)),
        ("absent", WatchSyncError::NotHeld("x".into()), Some(QueuePlace::NotQueued), None),
        ("not queued", WatchSyncError::NotHeld("x".into()), None, None),
        ("failed", WatchSyncError::Failed("x".into()), queued, None),
    ] {
        let builder = Arc::new(FakeBuilder {
            ask: Default::default(),
            answer: Some(Err(error)),
            queue_place,
            roots: Mutex::default(),
        });
        let handle = BuilderFreshSync::new(builder.clone());
        assert_eq!(handle.sync_now(Path::new("/fresh/root")), Err(FreshSyncError::Failed("x".into())), "{case}");
        assert_eq!(handle.queued_place(), expected, "{case}");
        assert_eq!(builder.ask.get(), if case == "failed" { None } else { Some(&true) }, "{case}");
    }
}

#[test]
fn missing_builder_maps_to_no_builder() {
    let builder = builder(None);
    assert_eq!(BuilderFreshSync::new(builder.clone()).sync_now(Path::new("/fresh/root")), Err(FreshSyncError::NoBuilder));
}

#[test]
fn lock_unavailable_maps_to_lock_contended_with_the_message() {
    let builder = builder(Some(Err(WatchSyncError::LockUnavailable("writer holds lock: Ω".into()))));
    assert_eq!(BuilderFreshSync::new(builder.clone()).sync_now(Path::new("/fresh/root")), Err(FreshSyncError::LockContended("writer holds lock: Ω".into())));
}

#[test]
fn failure_maps_to_failed_with_the_message() {
    let builder = builder(Some(Err(WatchSyncError::Failed("sync failed: Ω".into()))));
    assert_eq!(BuilderFreshSync::new(builder.clone()).sync_now(Path::new("/fresh/root")), Err(FreshSyncError::Failed("sync failed: Ω".into())));
}

#[test]
fn sync_passes_the_root_unchanged_to_the_builder() {
    let builder = builder(Some(Ok(synced(0))));
    let _ = BuilderFreshSync::new(builder.clone()).sync_now(Path::new("/fresh/root/../other"));
    assert_eq!(*builder.roots.lock().unwrap(), [PathBuf::from("/fresh/root/../other")]);
}

struct BlockingBuilder(Mutex<mpsc::Receiver<()>>);

impl ProjectBuilder for BlockingBuilder {
    fn ensure(&self, _: &Path, _: &Path) -> ProjectEnsureOutcome {
        ProjectEnsureOutcome::default()
    }

    fn sync(&self, _: &Path) -> Option<Result<SyncAnswer, WatchSyncError>> {
        let _ = self.0.lock().unwrap().recv();
        Some(Ok(synced(0)))
    }

    fn release(&self, _: &Path) {}
    fn stop(&self) {}
}

struct BlockingPathsBuilder {
    blocked: Mutex<mpsc::Receiver<()>>,
    asked: Mutex<Vec<(PathBuf, Vec<String>)>>,
}

impl ProjectBuilder for BlockingPathsBuilder {
    fn ensure(&self, _: &Path, _: &Path) -> ProjectEnsureOutcome {
        ProjectEnsureOutcome::default()
    }

    fn sync_paths(&self, root: &Path, paths: &[String]) -> Option<Result<PathsSync, WatchSyncError>> {
        self.asked.lock().unwrap().push((root.to_path_buf(), paths.to_vec()));
        let _ = self.blocked.lock().unwrap().recv();
        Some(Ok(PathsSync { accepted: vec!["src/a.rs".into()], refused: vec![], changed: 1 }))
    }

    fn release(&self, _: &Path) {}
    fn stop(&self) {}
}

struct PanickingBuilder;

impl ProjectBuilder for PanickingBuilder {
    fn ensure(&self, _: &Path, _: &Path) -> ProjectEnsureOutcome {
        ProjectEnsureOutcome::default()
    }

    fn sync(&self, _: &Path) -> Option<Result<SyncAnswer, WatchSyncError>> {
        panic!("builder panic");
    }

    fn release(&self, _: &Path) {}
    fn stop(&self) {}
}

#[test]
fn zut_sync_within_reports_timeout_when_builder_does_not_answer() {
    let (sender, receiver) = mpsc::channel();
    let handle = BuilderFreshSync::new(Arc::new(BlockingBuilder(Mutex::new(receiver))));

    assert_eq!(
        handle.sync_within(Path::new("/fresh/root"), Duration::from_millis(20)),
        Err(FreshSyncError::Failed("the index builder did not answer within 20 ms".into()))
    );
    drop(sender);
}

#[test]
fn zut_sync_within_returns_changed_file_count() {
    let handle = BuilderFreshSync::new(builder(Some(Ok(synced(2)))));

    assert_eq!(handle.sync_within(Path::new("/fresh/root"), Duration::from_secs(30)), Ok(4));
}

#[test]
fn zut_sync_within_maps_missing_builder_to_no_builder() {
    let handle = BuilderFreshSync::new(builder(None));

    assert_eq!(handle.sync_within(Path::new("/fresh/root"), Duration::from_secs(30)), Err(FreshSyncError::NoBuilder));
}

#[test]
fn zut_sync_within_maps_lock_unavailable_to_lock_contended() {
    let handle = BuilderFreshSync::new(builder(Some(Err(WatchSyncError::LockUnavailable("writer holds lock: Ω".into())))));

    assert_eq!(
        handle.sync_within(Path::new("/fresh/root"), Duration::from_secs(30)),
        Err(FreshSyncError::LockContended("writer holds lock: Ω".into()))
    );
}

#[test]
fn zut_sync_within_maps_other_errors_to_failed() {
    let handle = BuilderFreshSync::new(builder(Some(Err(WatchSyncError::Failed("sync failed: Ω".into())))));

    assert_eq!(
        handle.sync_within(Path::new("/fresh/root"), Duration::from_secs(30)),
        Err(FreshSyncError::Failed("sync failed: Ω".into()))
    );
}

#[test]
fn zut_sync_within_maps_builder_panic_to_failed() {
    let handle = BuilderFreshSync::new(Arc::new(PanickingBuilder));

    assert_eq!(
        handle.sync_within(Path::new("/fresh/root"), Duration::from_secs(30)),
        Err(FreshSyncError::Failed("sync failed".into()))
    );
}

#[test]
fn zut_sync_racing_answers_done_with_the_translated_answer() {
    let rows: [(&str, Option<Result<SyncAnswer, WatchSyncError>>, Result<usize, FreshSyncError>); 3] = [
        ("an answer", Some(Ok(synced(2))), Ok(4)),
        ("no builder", None, Err(FreshSyncError::NoBuilder)),
        ("a held lock", Some(Err(WatchSyncError::LockUnavailable("m".into()))), Err(FreshSyncError::LockContended("m".into()))),
    ];
    for (case, answer, expected) in rows {
        let FreshSyncRace::Done(got) = BuilderFreshSync::new(builder(answer)).sync_racing(Path::new("/fresh/root"), Duration::from_secs(30)) else {
            panic!("{case}: the builder answered within the bound");
        };
        assert_eq!(got, expected, "{case}");
    }
}

#[test]
fn zut_sync_racing_maps_builder_panic_to_failed() {
    let FreshSyncRace::Done(got) = BuilderFreshSync::new(Arc::new(PanickingBuilder)).sync_racing(Path::new("/fresh/root"), Duration::from_secs(30)) else {
        panic!("a sync thread that ends without an answer is done");
    };
    assert_eq!(got, Err(FreshSyncError::Failed("sync failed".into())));
}

mod integration {
    use super::*;

    #[test]
    fn zit_sync_racing_hands_back_the_still_running_sync() {
        let (release, blocked) = mpsc::channel();
        let handle = BuilderFreshSync::new(Arc::new(BlockingBuilder(Mutex::new(blocked))));

        let FreshSyncRace::StillRunning(settled) = handle.sync_racing(Path::new("/fresh/root"), Duration::from_millis(20)) else {
            panic!("the builder has not answered by the bound");
        };
        release.send(()).unwrap();
        assert_eq!(settled.recv(), Ok(Ok(2)));
    }

    #[test]
    fn zit_sync_paths_racing_hands_back_the_still_running_sync() {
        let (release, blocked) = mpsc::channel();
        let builder = Arc::new(BlockingPathsBuilder { blocked: Mutex::new(blocked), asked: Mutex::new(Vec::new()) });
        let handle = BuilderFreshSync::new(builder.clone());
        let (returned, outcome) = mpsc::channel();
        std::thread::spawn(move || {
            let race = handle.sync_paths_racing(Path::new("/fresh/root"), &["src/a.rs".into()], Duration::from_millis(20));
            let _ = returned.send(race);
        });

        let PathsSyncRace::StillRunning(settled) = outcome.recv_timeout(Duration::from_secs(5)).unwrap() else {
            panic!("the builder has not answered by the bound");
        };
        release.send(()).unwrap();
        assert_eq!(
            settled.recv_timeout(Duration::from_secs(5)),
            Ok(Ok(PathsSync { accepted: vec!["src/a.rs".into()], refused: vec![], changed: 1 }))
        );
        assert_eq!(*builder.asked.lock().unwrap(), [(PathBuf::from("/fresh/root"), vec!["src/a.rs".to_string()])]);
    }

    #[test]
    fn zit_sync_paths_racing_answers_done_when_builder_finishes_in_time() {
        let builder = Arc::new(PathsBuilder {
            answer: Some(Ok(PathsSync { accepted: vec!["src/a.rs".into()], refused: vec![], changed: 1 })),
            asked: Mutex::new(Vec::new()),
        });
        let handle = BuilderFreshSync::new(builder.clone());
        let (returned, outcome) = mpsc::channel();
        std::thread::spawn(move || {
            let race = handle.sync_paths_racing(Path::new("/fresh/root"), &["src/a.rs".into()], Duration::from_secs(30));
            let _ = returned.send(race);
        });
        let PathsSyncRace::Done(answer) = outcome.recv_timeout(Duration::from_secs(35)).unwrap() else {
            panic!("the builder answered within the bound");
        };
        assert_eq!(answer, Ok(PathsSync { accepted: vec!["src/a.rs".into()], refused: vec![], changed: 1 }));
        assert_eq!(*builder.asked.lock().unwrap(), [(PathBuf::from("/fresh/root"), vec!["src/a.rs".to_string()])]);
    }
}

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
fn zut_sync_paths_translates_the_builders_answer() {
    let synced = PathsSync {
        accepted: vec!["src/a.rs".into()],
        refused: vec![RefusedPath { path: "../x.rs".into(), reason: RefusalReason::OutsideRoot }],
        changed: 1,
    };
    let rows: [(&str, Option<Result<PathsSync, WatchSyncError>>, Result<PathsSync, FreshSyncError>); 5] = [
        ("no builder", None, Err(FreshSyncError::NoBuilder)),
        ("an answer", Some(Ok(synced.clone())), Ok(synced)),
        ("a held lock", Some(Err(WatchSyncError::LockUnavailable("m".into()))), Err(FreshSyncError::LockContended("m".into()))),
        ("a failure", Some(Err(WatchSyncError::Failed("sync failed: Ω".into()))), Err(FreshSyncError::Failed("sync failed: Ω".into()))),
        ("a root not held", Some(Err(WatchSyncError::NotHeld("not held: Ω".into()))), Err(FreshSyncError::Failed("not held: Ω".into()))),
    ];
    let paths = vec!["src/a.rs".to_string(), "../x.rs".to_string()];
    for (case, answer, expected) in rows {
        let builder = Arc::new(PathsBuilder { answer, asked: Mutex::new(Vec::new()) });
        assert_eq!(BuilderFreshSync::new(builder.clone()).sync_paths(Path::new("/fresh/root/../other"), &paths), expected, "{case}");
        assert_eq!(*builder.asked.lock().unwrap(), [(PathBuf::from("/fresh/root/../other"), paths.clone())], "{case}");
    }
}
