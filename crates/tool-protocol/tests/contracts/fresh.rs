use tool_protocol::contracts::fresh_sync;
use project_fake::session::RecordingSync;
use std::path::Path;
use std::time::Duration;
use tool_protocol::{FreshSync, FreshSyncError, FreshSyncRace};

#[test]
fn hold() {
    let sync = RecordingSync::new(|_| Ok(0));
    sync.hold(Path::new("/repo"));
    assert!(sync.roots.lock().unwrap().is_empty());
}

#[test]
fn counts() {
    for count in [0, 7] {
        let sync = RecordingSync::new(|_| Ok(count));
        let root = Path::new("/repo");
        fresh_sync::immediate(&sync, root, Ok(count));
        assert_eq!(sync.sync_within(root, Duration::ZERO), Ok(count));
        assert_eq!(*sync.roots.lock().unwrap(), [root, root, root, root]);
    }
}

#[test]
fn race() {
    struct Bounded;
    impl FreshSync for Bounded {
        fn sync_now(&self, _: &Path) -> Result<usize, FreshSyncError> {
            Ok(0)
        }

        fn sync_within(&self, root: &Path, bound: Duration) -> Result<usize, FreshSyncError> {
            assert_eq!(root, Path::new("/repo"));
            assert_eq!(bound, Duration::from_millis(20));
            Ok(7)
        }
    }
    fresh_sync::done(&Bounded, Path::new("/repo"), Duration::from_millis(20), Ok(7));
}

#[test]
fn errors() {
    let root = Path::new("/repo");
    for error in [
        FreshSyncError::NoBuilder,
        FreshSyncError::LockContended("held".into()),
        FreshSyncError::Failed("down".into()),
    ] {
        let sync = RecordingSync::new(|_| Err(error.clone()));
        assert_eq!(sync.sync_within(root, Duration::ZERO), Err(error.clone()));
        let FreshSyncRace::Done(result) = sync.sync_racing(root, Duration::ZERO) else {
            panic!("default race must complete");
        };
        assert_eq!(result, Err(error.clone()));
        assert_eq!(*sync.roots.lock().unwrap(), [root, root]);
    }
}

#[test]
fn paths() {
    let sync = RecordingSync::new(|_| Ok(0));
    for paths in [vec![], vec!["src/a.rs".into()]] {
        fresh_sync::paths(&sync, Path::new("/repo"), &paths, Err(FreshSyncError::NoBuilder));
    }
    assert!(sync.roots.lock().unwrap().is_empty());
}
