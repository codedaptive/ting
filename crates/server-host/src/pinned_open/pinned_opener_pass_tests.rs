// codechi:test rit
use std::sync::Arc;

use ::shared::test_repo::TempDir;
use super::{PinnedOpener, PinnedOpenerDeps};

#[path = "fake_deps_tests.rs"]
mod fake;
use fake::{indexed, FakeDeps};

#[test]
fn zut_opens_indexed_roots_in_list_order_and_skips_open_roots() {
    let dir = TempDir::new("pinned-order");
    let a = dir.join("a");
    let b = dir.join("b");
    let c = dir.join("c");
    for root in [&a, &b, &c] { indexed(root); }
    let deps = Arc::new(FakeDeps::new(vec![c.clone(), b.clone(), a.clone()]));
    deps.already_open.lock().unwrap().insert(b);
    PinnedOpener::new(deps.clone()).pass();
    assert_eq!(*deps.opens.lock().unwrap(), vec![c, a]);
    assert!(deps.logs.lock().unwrap().is_empty());
}

#[test]
fn zut_list_failure_produces_no_open_or_log() {
    let deps = Arc::new(FakeDeps::new(vec![]));
    *deps.roots.lock().unwrap() = Err("registry unavailable".into());
    PinnedOpener::new(deps.clone()).pass();
    assert!(deps.opens.lock().unwrap().is_empty());
    assert!(deps.logs.lock().unwrap().is_empty());
}

#[test]
fn zut_same_failure_is_logged_once_and_changed_reason_logs_immediately() {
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
    assert_eq!(*deps.logs.lock().unwrap(), vec![
        format!("[Ting MCP] Pinned project {} not opened: first", root.display()),
        format!("[Ting MCP] Pinned project {} not opened: second", root.display()),
    ]);
    assert_eq!(deps.opens.lock().unwrap().len(), 3);
}

#[test]
fn zut_success_forgets_failure_so_it_can_be_logged_again() {
    let dir = TempDir::new("pinned-success");
    let root = dir.join("root");
    indexed(&root);
    let deps = Arc::new(FakeDeps::new(vec![root.clone()]));
    deps.results.lock().unwrap().insert(root.clone(), Err("denied".into()));
    let opener = PinnedOpener::new(deps.clone());
    opener.pass();
    deps.results.lock().unwrap().insert(root.clone(), Ok(()));
    opener.pass();
    deps.results.lock().unwrap().insert(root.clone(), Err("denied".into()));
    opener.pass();
    let line = format!("[Ting MCP] Pinned project {} not opened: denied", root.display());
    assert_eq!(*deps.logs.lock().unwrap(), vec![line.clone(), line]);
}

#[test]
fn zut_already_open_forgets_failure_so_it_can_be_logged_again() {
    let dir = TempDir::new("pinned-open-memory");
    let root = dir.join("root");
    indexed(&root);
    let deps = Arc::new(FakeDeps::new(vec![root.clone()]));
    deps.results.lock().unwrap().insert(root.clone(), Err("denied".into()));
    let opener = PinnedOpener::new(deps.clone());
    opener.pass();
    deps.already_open.lock().unwrap().insert(root.clone());
    opener.pass();
    deps.already_open.lock().unwrap().remove(&root);
    opener.pass();
    let line = format!("[Ting MCP] Pinned project {} not opened: denied", root.display());
    assert_eq!(*deps.logs.lock().unwrap(), vec![line.clone(), line]);
    assert_eq!(deps.opens.lock().unwrap().len(), 2);
}

#[test]
fn zut_unpinned_root_forgets_failure_so_repin_logs_again() {
    let dir = TempDir::new("pinned-unpin-memory");
    let root = dir.join("root");
    indexed(&root);
    let deps = Arc::new(FakeDeps::new(vec![root.clone()]));
    deps.results.lock().unwrap().insert(root.clone(), Err("denied".into()));
    let opener = PinnedOpener::new(deps.clone());
    opener.pass();
    *deps.roots.lock().unwrap() = Ok(vec![]);
    opener.pass();
    *deps.roots.lock().unwrap() = Ok(vec![root.clone()]);
    opener.pass();
    let line = format!("[Ting MCP] Pinned project {} not opened: denied", root.display());
    assert_eq!(*deps.logs.lock().unwrap(), vec![line.clone(), line]);
}

#[test]
fn zut_logging_a_skip_does_not_prevent_opening_the_next_root() {
    let dir = TempDir::new("pinned-log-continue");
    let missing = dir.join("missing");
    let good = dir.join("good");
    indexed(&good);
    let deps = Arc::new(FakeDeps::new(vec![missing.clone(), good.clone()]));
    PinnedOpener::new(deps.clone()).pass();
    assert_eq!(*deps.logs.lock().unwrap(), vec![format!(
        "[Ting MCP] Pinned project {} skipped: directory is gone", missing.display()
    )]);
    assert_eq!(*deps.opens.lock().unwrap(), vec![good]);
}


/// Counts `list_pinned` calls (one per pass that runs) and passes everything else to the fake.
struct CountingDeps {
    inner: Arc<FakeDeps>,
    lists: std::sync::atomic::AtomicUsize,
}

impl PinnedOpenerDeps for CountingDeps {
    fn is_open(&self, root: &std::path::Path) -> bool {
        self.inner.is_open(root)
    }

    fn open(&self, root: &std::path::Path) -> Result<(), String> {
        self.inner.open(root)
    }

    fn log(&self, line: &str) {
        self.inner.log(line)
    }

    fn list_pinned(&self) -> Result<Vec<std::path::PathBuf>, String> {
        self.lists.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        self.inner.list_pinned()
    }
}

#[test]
fn zut_a_pass_while_one_runs_waits_for_it_and_opens_nothing_more() {
    use std::sync::{atomic::Ordering, mpsc};
    use std::thread;

    let dir = TempDir::new("pinned-overlap");
    let root = dir.join("root");
    indexed(&root);
    let fake = Arc::new(FakeDeps::new(vec![root.clone()]));
    let (entered_tx, entered_rx) = mpsc::channel();
    let (release_tx, release_rx) = mpsc::channel();
    *fake.gate.lock().unwrap() = Some((entered_tx, release_rx));
    let deps = Arc::new(CountingDeps { inner: fake.clone(), lists: Default::default() });
    let opener = Arc::new(PinnedOpener::new(deps.clone()));
    let first = { let opener = opener.clone(); thread::spawn(move || opener.pass()) };
    while entered_rx.try_recv().is_err() {
        thread::yield_now();
    }
    let second = { let opener = opener.clone(); thread::spawn(move || opener.pass()) };
    while opener.waiting() != 1 {
        thread::yield_now();
    }
    release_tx.send(()).unwrap();
    first.join().unwrap();
    second.join().unwrap();
    assert_eq!(*fake.opens.lock().unwrap(), vec![root]);
    assert_eq!(deps.lists.load(Ordering::SeqCst), 1);
    assert_eq!(opener.waiting(), 0);
}

/// Panics on the first `open`, then passes everything to the fake.
struct PanicOnceDeps {
    inner: Arc<FakeDeps>,
    panicked: std::sync::atomic::AtomicBool,
}

impl PinnedOpenerDeps for PanicOnceDeps {
    fn is_open(&self, root: &std::path::Path) -> bool {
        self.inner.is_open(root)
    }

    fn open(&self, root: &std::path::Path) -> Result<(), String> {
        if !self.panicked.swap(true, std::sync::atomic::Ordering::SeqCst) {
            panic!("open failed hard");
        }
        self.inner.open(root)
    }

    fn log(&self, line: &str) {
        self.inner.log(line)
    }

    fn list_pinned(&self) -> Result<Vec<std::path::PathBuf>, String> {
        self.inner.list_pinned()
    }
}

#[test]
fn zut_a_pass_that_panics_does_not_block_the_next_pass() {
    use std::panic::{catch_unwind, AssertUnwindSafe};

    let dir = TempDir::new("pinned-panic");
    let root = dir.join("root");
    indexed(&root);
    let fake = Arc::new(FakeDeps::new(vec![root.clone()]));
    let deps = Arc::new(PanicOnceDeps { inner: fake.clone(), panicked: Default::default() });
    let opener = PinnedOpener::new(deps);
    assert!(catch_unwind(AssertUnwindSafe(|| opener.pass())).is_err());
    opener.pass();
    assert_eq!(*fake.opens.lock().unwrap(), vec![root]);
}
