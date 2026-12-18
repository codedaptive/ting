// codechi:test rit
use std::sync::Arc;

use ::shared::test_repo::TempDir;
use super::{PinnedOpenFailure, PinnedOpener, PinnedOpenerDeps};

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

struct CountingDeps {
    inner: Arc<FakeDeps>,
    lists: std::sync::atomic::AtomicUsize,
}

impl PinnedOpenerDeps for CountingDeps {
    fn is_open(&self, root: &std::path::Path) -> bool {
        self.inner.is_open(root)
    }

    fn is_held(&self, root: &std::path::Path) -> bool {
        self.inner.is_held(root)
    }

    fn open(&self, root: &std::path::Path) -> Result<(), PinnedOpenFailure> {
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

struct PanicOnceDeps {
    inner: Arc<FakeDeps>,
    panicked: std::sync::atomic::AtomicBool,
}

impl PinnedOpenerDeps for PanicOnceDeps {
    fn is_open(&self, root: &std::path::Path) -> bool {
        self.inner.is_open(root)
    }

    fn is_held(&self, root: &std::path::Path) -> bool {
        self.inner.is_held(root)
    }

    fn open(&self, root: &std::path::Path) -> Result<(), PinnedOpenFailure> {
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
