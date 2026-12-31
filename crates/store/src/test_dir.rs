//! `TestDir`: a fresh folder for one test, removed when the test is done. Test-only.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

/// A new empty folder under the system temp folder, named after the test, the process and a counter so parallel
/// tests never share one. The path is canonical (macOS's `/var` is a link to `/private/var`), so it compares equal
/// to paths SQLite and the file system report. Dropping it removes the folder and everything in it.
pub(crate) struct TestDir {
    path: PathBuf,
}

impl TestDir {
    /// Create the folder; `label` names the test in the folder name.
    pub(crate) fn new(label: &str) -> TestDir {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let name = format!("ting-store-{label}-{}-{n}", std::process::id());
        let path = std::env::temp_dir().join(name);
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).expect("create the test folder");
        let path = path.canonicalize().expect("canonicalize the test folder");
        TestDir { path }
    }

    /// The folder.
    pub(crate) fn path(&self) -> &Path {
        &self.path
    }

    /// A path inside the folder.
    pub(crate) fn join(&self, name: &str) -> PathBuf {
        self.path.join(name)
    }
}

impl Drop for TestDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}
