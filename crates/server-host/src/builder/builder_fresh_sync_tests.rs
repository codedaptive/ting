// codechi:test rit
use super::{BuilderFreshSync, ProjectBuilder, ProjectEnsureOutcome};
use ::builder::SyncAnswer;
use ::server_core::protocol::FreshSync;
use ::watch_sync::WatchSyncError;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

struct RecordingBuilder {
    roots: Mutex<Vec<PathBuf>>,
}

impl ProjectBuilder for RecordingBuilder {
    fn ensure(&self, _: &Path, _: &Path) -> ProjectEnsureOutcome {
        ProjectEnsureOutcome::default()
    }

    fn sync(&self, root: &Path) -> Option<Result<Option<SyncAnswer>, WatchSyncError>> {
        self.roots.lock().unwrap().push(root.to_path_buf());
        Some(Ok(None))
    }

    fn release(&self, _: &Path) {}
    fn stop(&self) {}
}

#[test]
fn borrowed_handle_is_a_shareable_fresh_sync_trait_object() {
    let builder = Arc::new(RecordingBuilder { roots: Mutex::new(Vec::new()) });
    let handle = BuilderFreshSync { builder: builder.clone(), folder: None, queued: Default::default() };
    let sync: &dyn FreshSync = &handle;

    let answer = std::thread::scope(|scope| {
        scope.spawn(|| sync.sync_now(Path::new("/project/root"))).join().unwrap()
    });

    assert_eq!(answer, Ok(0));
    assert_eq!(*builder.roots.lock().unwrap(), [PathBuf::from("/project/root")]);
}
