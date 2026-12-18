// codechi:test zit
use super::Engine;
use crate::builder::{ProjectBuilder, ProjectEnsureOutcome};
use ::server_core::projects::{open_fake_project, OpenProjects};
use ::server_core::protocol::ToolRegistry;
use std::path::{Path, PathBuf};
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant};

const WAIT: Duration = Duration::from_secs(5);
type Call = (PathBuf, PathBuf, Option<String>);

struct Blocking {
    asked: mpsc::Sender<Call>,
    gate: Mutex<mpsc::Receiver<()>>,
}

impl ProjectBuilder for Blocking {
    fn ensure(&self, root: &Path, anchor: &Path) -> ProjectEnsureOutcome {
        self.ensure_in(root, anchor, None)
    }

    fn ensure_in(&self, root: &Path, anchor: &Path, folder: Option<&str>) -> ProjectEnsureOutcome {
        self.asked.send((root.into(), anchor.into(), folder.map(str::to_owned))).unwrap();
        let _ = self.gate.lock().unwrap().recv();
        ProjectEnsureOutcome::default()
    }

    fn release(&self, _: &Path) {}
    fn stop(&self) {}
}

pub(crate) struct Probe {
    pub engine: Arc<Engine>,
    asked: mpsc::Receiver<Call>,
    release: mpsc::Sender<()>,
}

impl Probe {
    pub fn new(state: Option<PathBuf>) -> Self {
        let (tx, asked) = mpsc::channel();
        let (release, rx) = mpsc::channel();
        let builder = Blocking { asked: tx, gate: Mutex::new(rx) };
        let mut engine = Engine::new(ToolRegistry::new(), OpenProjects::new(open_fake_project(), None))
            .with_builder(Arc::new(builder));
        engine.state_dir = state;
        Self { engine: Arc::new(engine), asked, release }
    }

    pub fn prompt<T: Send + 'static>(&self, call: impl FnOnce(&Engine) -> T + Send + 'static) -> T {
        let engine = self.engine.clone();
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || tx.send(call(&engine)).unwrap());
        rx.recv_timeout(WAIT).unwrap()
    }

    pub fn expect(&self, root: &Path, anchor: &Path, folder: Option<&str>) {
        assert_eq!(self.asked.recv_timeout(WAIT).unwrap(), (root.into(), anchor.into(), folder.map(str::to_owned)));
    }

    pub fn idle(&self) {
        assert!(self.engine.ensures_started.lock().unwrap().is_empty());
        assert!(self.asked.try_recv().is_err());
    }
}

#[test]
fn zut_ensure_start_coalesces_only_in_flight_requests() {
    for folder in [None, Some(".custom")] {
        let probe = Probe::new(None);
        let root = Path::new("/root");
        let anchor = Path::new("/anchor");
        let start = move |engine: &Engine| engine.ensure_start(root, anchor, folder);
        probe.prompt(start);
        probe.expect(root, anchor, folder);
        probe.prompt(start);
        probe.release.send(()).unwrap();
        let deadline = Instant::now() + WAIT;
        while !probe.engine.ensures_started.lock().unwrap().is_empty() {
            assert!(Instant::now() < deadline);
            std::thread::yield_now();
        }
        probe.idle();
        probe.prompt(start);
        probe.expect(root, anchor, folder);
    }
}
