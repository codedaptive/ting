//! `TestDir::new`.
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use crate::test_dir::TestDir;

static NEXT: AtomicUsize = AtomicUsize::new(0);

impl TestDir {
    /// A new empty folder named after `label`, the process id and a counter, so tests running side by side, or two
    /// test runs at once, never share one.
    pub fn new(label: &str) -> TestDir {
        create_with_candidates(|| {
            let n = NEXT.fetch_add(1, Ordering::SeqCst);
            std::env::temp_dir().join(format!("tessera-parity-{label}-{}-{n}", std::process::id()))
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
pub(super) mod test_dir_new_tests;
