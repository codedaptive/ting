use ::tool_protocol::{FreshSync, FreshSyncError};
use tool_protocol::ProjectHandle;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use tool_support_project::test_project::TestProject;
use tool_support_revision::catch_up;

/// Records each root it is asked to sync and answers `fails`' way: an error, or one file synced.
struct RecordingSync {
    roots: Mutex<Vec<PathBuf>>,
    fails: bool,
}

impl FreshSync for RecordingSync {
    fn sync_now(&self, root: &Path) -> Result<usize, FreshSyncError> {
        self.roots.lock().unwrap().push(root.to_path_buf());
        if self.fails {
            Err(FreshSyncError::NoBuilder)
        } else {
            Ok(1)
        }
    }
}

#[test]
fn catch_up_syncs_the_root_once_and_swallows_a_sync_error() {
    let test_project = TestProject::new("catch-up", &[], false);
    let project = test_project.open();
    for (name, fails) in [("sync succeeds", false), ("sync error swallowed", true)] {
        tool_protocol::contracts::fresh_sync::immediate(
            &RecordingSync { roots: Mutex::default(), fails }, project.root(),
            if fails { Err(FreshSyncError::NoBuilder) } else { Ok(1) },
        );
        let sync = RecordingSync { roots: Mutex::new(Vec::new()), fails };
        catch_up(&project, &sync);
        assert_eq!(*sync.roots.lock().unwrap(), vec![project.root().to_path_buf()], "{name}");
    }
}
