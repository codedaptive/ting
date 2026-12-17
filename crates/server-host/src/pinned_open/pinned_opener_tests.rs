// codechi:test rit
use std::sync::Arc;
use std::thread;

use ::shared::test_repo::TempDir;
use super::{PinnedOpener, PinnedOpenerDeps};

#[path = "fake_deps_tests.rs"]
mod fake;
use fake::{indexed, FakeDeps};

#[test]
fn zut_an_opener_shared_with_another_thread_runs_its_pass_there() {
    let dir = TempDir::new("pinned-opener-shared");
    let root = dir.join("root");
    indexed(&root);
    let deps = Arc::new(FakeDeps::new(vec![root.clone()]));
    let opener = Arc::new(PinnedOpener::new(deps.clone()));
    let worker = { let opener = opener.clone(); thread::spawn(move || opener.pass()) };
    worker.join().unwrap();
    assert_eq!(*deps.opens.lock().unwrap(), vec![root]);
}
