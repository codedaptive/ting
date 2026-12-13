//! An isolated project for graph-backed resolution tests.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

/// A project root and a graph built outside that root. Dropping the project removes the scratch directory.
pub struct TempProject<G> {
    dir: PathBuf,
    pub store: G,
}

impl<G> TempProject<G> {
    /// Create a fresh root and give the graph factory a separate index path.
    pub fn new(label: &str, open: impl FnOnce(&Path) -> G) -> Self {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "tessera-resolve-{label}-{}-{n}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("root")).expect("create the project root");
        let dir = dir.canonicalize().expect("canonicalize the temp folder");
        let store = open(&dir.join("index"));
        Self { dir, store }
    }

    /// The project root.
    pub fn root(&self) -> PathBuf {
        self.dir.join("root")
    }

    /// Writes `content` at the project-relative `path`, creating its folders.
    pub fn write(&self, path: &str, content: &str) {
        let full = self.root().join(path);
        if let Some(parent) = full.parent() {
            std::fs::create_dir_all(parent).expect("create the folders");
        }
        std::fs::write(full, content).expect("write the file");
    }
}

impl<G> Drop for TempProject<G> {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

mod disk_fake;
mod disk_fake_new;
pub use disk_fake::DiskFake;
mod calls;
pub use calls::call_project;
