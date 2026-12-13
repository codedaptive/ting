use super::fake::{indexed, FakeDeps};
use server_host_pinned::pinned_open::PinnedOpener;
use shared::test_repo::TempDir;
use std::sync::{mpsc, Arc};
use std::thread;

#[test]
fn opens_indexed_roots_in_list_order_and_skips_open_roots() {
    let dir = TempDir::new("pinned-order");
    let a = dir.join("a");
    let b = dir.join("b");
    let c = dir.join("c");
    for root in [&a, &b, &c] {
        indexed(root);
    }
    let deps = Arc::new(FakeDeps::new(vec![c.clone(), b.clone(), a.clone()]));
    deps.already_open.lock().unwrap().insert(b);
    PinnedOpener::new(deps.clone()).pass();
    assert_eq!(*deps.opens.lock().unwrap(), vec![c, a]);
    assert!(deps.logs.lock().unwrap().is_empty());
}

#[test]
fn list_failure_produces_no_open_or_log() {
    let deps = Arc::new(FakeDeps::new(vec![]));
    *deps.roots.lock().unwrap() = Err("registry unavailable".into());
    PinnedOpener::new(deps.clone()).pass();
    assert!(deps.opens.lock().unwrap().is_empty());
    assert!(deps.logs.lock().unwrap().is_empty());
}

#[test]
fn same_failure_is_logged_once_and_changed_reason_logs_immediately() {
    let dir = TempDir::new("pinned-reasons");
    let root = dir.join("root");
    indexed(&root);
    let deps = Arc::new(FakeDeps::new(vec![root.clone()]));
    deps.results.lock().unwrap().insert(root.clone(), Err("first".into()));
    let opener = PinnedOpener::new(deps.clone());
    opener.pass();
    opener.pass();
    deps.results.lock().unwrap().insert(root.clone(), Err("second".into()));
    opener.pass();
    assert_eq!(
        *deps.logs.lock().unwrap(),
        vec![
            format!("[Ting MCP] Pinned project {} not opened: first", root.display()),
            format!("[Ting MCP] Pinned project {} not opened: second", root.display()),
        ]
    );
    assert_eq!(deps.opens.lock().unwrap().len(), 3);
}

#[test]
fn logging_a_skip_does_not_prevent_opening_the_next_root() {
    let dir = TempDir::new("pinned-log-continue");
    let missing = dir.join("missing");
    let good = dir.join("good");
    let empty = dir.join("empty");
    std::fs::create_dir(&empty).unwrap();
    indexed(&good);
    let deps = Arc::new(FakeDeps::new(vec![missing.clone(), empty, good.clone()]));
    PinnedOpener::new(deps.clone()).pass();
    assert_eq!(deps.logs.lock().unwrap().len(), 2);
    assert_eq!(*deps.opens.lock().unwrap(), vec![good]);
}

#[test]
fn stop_during_open_prevents_later_roots_and_new_passes() {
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
    let worker = {
        let opener = opener.clone();
        thread::spawn(move || opener.pass())
    };
    entered_rx.recv().unwrap();
    opener.stop();
    opener.pass();
    release_tx.send(()).unwrap();
    worker.join().unwrap();
    assert_eq!(*deps.opens.lock().unwrap(), vec![a]);
}
