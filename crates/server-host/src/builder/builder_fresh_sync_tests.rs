// codechi:test rit
use super::{BuilderFreshSync, ProjectBuilder, ProjectEnsureOutcome};
use ::builder::SyncAnswer;
use ::server_core::protocol::{FreshSync, FreshSyncError, QueuePlace};
use ::watch_sync::WatchSyncError;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

struct RecordingBuilder {
    running: bool,
    roots: Mutex<Vec<PathBuf>>,
}

impl ProjectBuilder for RecordingBuilder {
    fn ensure(&self, _: &Path, _: &Path) -> ProjectEnsureOutcome {
        ProjectEnsureOutcome::default()
    }

    fn sync(&self, root: &Path) -> Option<Result<SyncAnswer, WatchSyncError>> {
        self.roots.lock().unwrap().push(root.to_path_buf());
        if self.running {
            return Some(Err(WatchSyncError::NotHeld("busy".into())));
        }
        Some(Ok(crate::builder::synced(&[], &[], &[])))
    }

    fn queue_place_in(&self, _: &Path, _: Option<&str>, _ask: bool) -> Option<QueuePlace> {
        Some(QueuePlace::Running)
    }

    fn release(&self, _: &Path) {}
    fn stop(&self) {}
}

#[test]
fn borrowed_handle_is_a_shareable_fresh_sync_trait_object() {
    for (running, expected, place) in [
        (false, Ok(0), None),
        (true, Err(FreshSyncError::Failed("busy".into())), Some(QueuePlace::Running)),
    ] {
        let builder = Arc::new(RecordingBuilder { running, roots: Mutex::default() });
        let handle = BuilderFreshSync { builder: builder.clone(), folder: None, queued: Default::default() };
        let sync: &dyn FreshSync = &handle;
        let answer = std::thread::scope(|scope| {
            scope.spawn(|| sync.sync_now(Path::new("/project/root"))).join().unwrap()
        });
        assert_eq!((answer, sync.queued_place()), (expected, place), "running: {running}");
        assert_eq!(*builder.roots.lock().unwrap(), [PathBuf::from("/project/root")]);
    }
}
