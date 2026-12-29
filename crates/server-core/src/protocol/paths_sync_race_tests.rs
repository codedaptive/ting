// codechi:test zut
use super::{FreshSync, FreshSyncError, PathsSyncRace};
use ::builder::PathsSync;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;

struct RecordingPathsSync(Mutex<Vec<(PathBuf, Vec<String>)>>);

impl FreshSync for RecordingPathsSync {
    fn sync_now(&self, _: &Path) -> Result<usize, FreshSyncError> {
        Ok(0)
    }

    fn sync_paths(&self, root: &Path, paths: &[String]) -> Result<PathsSync, FreshSyncError> {
        self.0.lock().unwrap().push((root.to_path_buf(), paths.to_vec()));
        Ok(PathsSync { accepted: vec!["src/a.rs".into()], refused: vec![], changed: 1 })
    }
}

#[test]
fn zut_sync_paths_racing_defaults_to_waited_sync_paths() {
    let sync = RecordingPathsSync(Mutex::new(Vec::new()));
    let paths = vec!["src/a.rs".to_string()];
    let PathsSyncRace::Done(answer) = sync.sync_paths_racing(Path::new("/project/root"), &paths, Duration::ZERO) else {
        panic!("the default waits for the paths sync");
    };
    assert_eq!(answer, Ok(PathsSync { accepted: vec!["src/a.rs".into()], refused: vec![], changed: 1 }));
    assert_eq!(*sync.0.lock().unwrap(), [(PathBuf::from("/project/root"), paths)]);
}
