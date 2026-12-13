use server_core_fresh::protocol::{FreshSync, FreshSyncError, FreshSyncRace};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;

struct RecordingSync {
    roots: Mutex<Vec<PathBuf>>,
}

impl FreshSync for RecordingSync {
    fn sync_now(&self, root: &Path) -> Result<usize, FreshSyncError> {
        self.roots.lock().unwrap().push(root.to_path_buf());
        Ok(7)
    }
}

#[test]
fn sync_racing_defaults_to_the_sync_done_with_sync_within_s_answer() {
    let recording = RecordingSync { roots: Mutex::new(Vec::new()) };

    let FreshSyncRace::Done(answer) = recording.sync_racing(Path::new("/project/root"), Duration::from_millis(20))
    else {
        panic!("the default race is done when it returns");
    };
    assert_eq!(answer, Ok(7));
    assert_eq!(*recording.roots.lock().unwrap(), [PathBuf::from("/project/root")]);
}

#[test]
fn sync_paths_defaults_to_no_builder() {
    let recording = RecordingSync { roots: Mutex::new(Vec::new()) };

    assert_eq!(
        recording.sync_paths(Path::new("/project/root"), &["src/a.rs".into()]),
        Err(FreshSyncError::NoBuilder)
    );
}
