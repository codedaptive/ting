use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;
use tool_protocol::{FreshSync, FreshSyncError, FreshSyncRace};

struct RecordingSync {
    roots: Mutex<Vec<PathBuf>>,
    answer: Result<usize, FreshSyncError>,
}

impl RecordingSync {
    fn new(answer: Result<usize, FreshSyncError>) -> Self {
        Self {
            roots: Mutex::default(),
            answer,
        }
    }
}

impl FreshSync for RecordingSync {
    fn sync_now(&self, root: &Path) -> Result<usize, FreshSyncError> {
        self.roots.lock().unwrap().push(root.to_owned());
        self.answer.clone()
    }
}

#[test]
fn hold() {
    let sync = RecordingSync::new(Ok(0));
    sync.hold(Path::new("/repo"));
    assert!(sync.roots.lock().unwrap().is_empty());
}

#[test]
fn counts() {
    for count in [0, 7] {
        let sync = RecordingSync::new(Ok(count));
        let root = Path::new("/repo");
        assert_eq!(sync.sync_now(root), Ok(count));
        assert_eq!(sync.sync_within(root, Duration::ZERO), Ok(count));
        assert!(matches!(
            sync.sync_racing(root, Duration::from_millis(20)),
            FreshSyncRace::Done(Ok(n)) if n == count
        ));
        assert_eq!(*sync.roots.lock().unwrap(), [root, root, root]);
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
    let answer = Bounded.sync_racing(Path::new("/repo"), Duration::from_millis(20));
    assert!(matches!(answer, FreshSyncRace::Done(Ok(7))));
}

#[test]
fn errors() {
    let root = Path::new("/repo");
    for error in [
        FreshSyncError::NoBuilder,
        FreshSyncError::LockContended("held".into()),
        FreshSyncError::Failed("down".into()),
    ] {
        let sync = RecordingSync::new(Err(error.clone()));
        assert_eq!(sync.sync_within(root, Duration::ZERO), Err(error.clone()));
        let FreshSyncRace::Done(result) = sync.sync_racing(root, Duration::ZERO) else {
            panic!("default race must complete");
        };
        assert_eq!(result, Err(error));
        assert_eq!(*sync.roots.lock().unwrap(), [root, root]);
    }
}

#[test]
fn paths() {
    let sync = RecordingSync::new(Ok(0));
    for paths in [vec![], vec!["src/a.rs".into()]] {
        assert_eq!(
            sync.sync_paths(Path::new("/repo"), &paths),
            Err(FreshSyncError::NoBuilder)
        );
    }
    assert!(sync.roots.lock().unwrap().is_empty());
}
