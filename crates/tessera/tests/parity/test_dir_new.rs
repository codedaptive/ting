//! `TestDir::new`.
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use super::test_dir::TestDir;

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

pub(crate) fn create_with_candidates(mut next: impl FnMut() -> PathBuf) -> TestDir {
    loop {
        let path = next();
        match fs::create_dir(&path) {
            Ok(()) => return TestDir { path },
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => panic!("could not create {}: {error}", path.display()),
        }
    }
}
