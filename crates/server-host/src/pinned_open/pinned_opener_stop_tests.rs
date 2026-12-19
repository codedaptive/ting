// codechi:test zut
use std::sync::{mpsc, Arc};
use std::thread;

use ::shared::test_repo::TempDir;
use super::{PinnedOpener, PinnedOpenerDeps};

#[path = "fake_deps_tests.rs"]
mod fake;
use fake::{indexed, FakeDeps};

#[test]
fn zut_stop_before_pass_prevents_any_open_or_log() {
    let dir = TempDir::new("pinned-stopped");
    let root = dir.join("root");
    indexed(&root);
    let deps = Arc::new(FakeDeps::new(vec![root]));
    let opener = PinnedOpener::new(deps.clone());
    opener.stop();
    opener.pass();
    assert!(deps.opens.lock().unwrap().is_empty());
    assert!(deps.logs.lock().unwrap().is_empty());
}

#[test]
fn zut_stop_during_open_prevents_later_roots_and_new_passes() {
    let dir = TempDir::new("pinned-stop-in-flight");
    let a = dir.join("a");
    let b = dir.join("b");
    indexed(&a);
    indexed(&b);
    let deps = Arc::new(FakeDeps::new(vec![a.clone(), b]));
    let (entered_tx, entered_rx) = mpsc::channel();
    let (release_tx, release_rx) = mpsc::channel();
    *deps.gate.lock().unwrap() = Some((entered_tx, release_rx));
    let opener = Arc::new(PinnedOpener::new(deps.clone()));
    let worker = { let opener = opener.clone(); thread::spawn(move || opener.pass()) };
    entered_rx.recv().unwrap();
    opener.stop();
    opener.pass();
    release_tx.send(()).unwrap();
    worker.join().unwrap();
    assert_eq!(*deps.opens.lock().unwrap(), vec![a]);
}
