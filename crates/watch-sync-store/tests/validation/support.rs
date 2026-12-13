//! Throwaway folders for the watch-sync validation tests. `temp_tree` and `write` mirror the
//! same helpers in crates/tessera/tests/sync/support.rs.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Once;
use std::time::Duration;

use ::shared::test_support::TempDir;
static GIT_ENV: Once = Once::new();

/// Hang guard for real file events under machine load, not a delivery or sync bound under test. A loaded
/// FSEvents service can deliver nothing for over a minute; waits return as soon as their event arrives.
pub const FILE_EVENT_HANG_GUARD: Duration = Duration::from_secs(600);

/// A temp folder removed on drop.
pub struct TempTree {
    pub root: PathBuf,
    _dir: TempDir,
}

/// A fresh empty folder, canonical (macOS temp folders sit behind a symlink, and the watcher reports real paths).
/// Also points git at the null device once per process: an empty global config without a scratch file to own.
pub fn temp_tree(name: &str) -> TempTree {
    GIT_ENV.call_once(|| {
        std::env::set_var("GIT_CONFIG_GLOBAL", if cfg!(windows) { "NUL" } else { "/dev/null" });
        std::env::set_var("GIT_CONFIG_NOSYSTEM", "1");
    });
    let dir = TempDir::new(&format!("sync-{name}"));
    TempTree { root: dir.path.clone(), _dir: dir }
}

/// Writes `body` to `root/rel`, creating its folders.
pub fn write(root: &Path, rel: &str, body: &str) {
    let path = root.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, body).unwrap();
}
