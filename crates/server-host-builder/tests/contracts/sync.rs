use index_data::{IndexResult, IndexTimings, ResolutionOutcome, SyncResult};
use tool_protocol::{contracts::fresh_sync, FreshSyncError};
use ::watch_sync::WatchSyncError;
use server_host_builder::builder::{BuilderFreshSync, ProjectBuilder, ProjectEnsureOutcome};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// A sync that added `added` files, modified one and removed one; its other counts are set so a wrong sum shows.
pub(super) fn synced(added: usize) -> SyncResult {
    SyncResult {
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
        extraction: IndexResult {
            files_skipped_unsupported: None, top_unsupported_extensions: None,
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
            resolution: ResolutionOutcome::NotRun { reason: String::new() },
            timings: IndexTimings { total_ms: 1.0, ..Default::default() },
            warnings: vec![],
        },
        warnings: vec![],
    }
}

struct FakeBuilder {
    answer: Option<Result<Option<SyncResult>, WatchSyncError>>,
    roots: Mutex<Vec<PathBuf>>,
}

impl ProjectBuilder for FakeBuilder {
    fn ensure(&self, _: &Path, _: &Path) -> ProjectEnsureOutcome {
        ProjectEnsureOutcome::default()
    }

    fn sync(&self, root: &Path) -> Option<Result<Option<SyncResult>, WatchSyncError>> {
        self.roots.lock().unwrap().push(root.to_path_buf());
        self.answer.clone()
    }

    fn release(&self, _: &Path) {}
    fn stop(&self) {}
}

fn builder(answer: Option<Result<Option<SyncResult>, WatchSyncError>>) -> Arc<FakeBuilder> {
    Arc::new(FakeBuilder { answer, roots: Mutex::new(Vec::new()) })
}

#[test]
fn sync_now_counts_the_files_the_sync_added_modified_or_removed() {
    let rows: [(&str, Option<SyncResult>, usize); 2] =
        [("2 added, 1 modified, 1 removed", Some(synced(2)), 4), ("a root another process owns", None, 0)];
    for (_case, answer, expected) in rows {
        let handle = BuilderFreshSync::new(builder(Some(Ok(answer))));
        fresh_sync::immediate(&handle, Path::new("/fresh/root"), Ok(expected));
    }
}

#[test]
fn sync_racing_answers_done_with_the_translated_answer() {
    let rows: [(&str, Option<Result<Option<SyncResult>, WatchSyncError>>, Result<usize, FreshSyncError>); 3] = [
        ("an answer", Some(Ok(Some(synced(2)))), Ok(4)),
        ("no builder", None, Err(FreshSyncError::NoBuilder)),
        (
            "a held lock",
            Some(Err(WatchSyncError::LockUnavailable("m".into()))),
            Err(FreshSyncError::LockContended("m".into())),
        ),
    ];
    for (_case, answer, expected) in rows {
        fresh_sync::done(&BuilderFreshSync::new(builder(answer)), Path::new("/fresh/root"),
                         Duration::from_secs(30), expected);
    }
}
