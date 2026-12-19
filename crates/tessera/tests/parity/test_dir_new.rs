//! `TestDir::new`.
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use crate::test_dir::TestDir;

static NEXT: AtomicUsize = AtomicUsize::new(0);

impl TestDir {
    pub fn new(label: &str) -> TestDir {
        let root = std::env::temp_dir().canonicalize().expect("canonicalize the temp folder");
        create_with_candidates(|| {
            let n = NEXT.fetch_add(1, Ordering::SeqCst);
            root.join(format!("tessera-parity-{label}-{}-{n}", std::process::id()))
        })
    }
}

// Inject candidates so collision tests exercise this allocator without depending on the shared NEXT counter's scheduling.
fn create_with_candidates(mut next: impl FnMut() -> PathBuf) -> TestDir {
    loop {
        let path = next();
        // A reused process id can leave a prior run's folder or link here. Only an exclusive
        // create grants this guard ownership; Drop must never inherit somebody else's data.
        match fs::create_dir(&path) {
            Ok(()) => return TestDir { path },
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => panic!("could not create {}: {error}", path.display()),
        }
    }
}

#[cfg(test)]
#[path = "test_dir_new_tests.rs"]
mod test_dir_new_tests;
