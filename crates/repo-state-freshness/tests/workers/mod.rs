use repo_state_freshness::measurement_test_support::*;
use repo_state_freshness::*;
use source_index_api::PendingChangeCounts;
use shared::test_support::TempDir;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};
use store::{Store, StoreError};

pub const LIMIT: Duration = Duration::from_secs(10);
pub const LONG: Duration = Duration::from_secs(60);

pub fn wait_until(condition: impl Fn() -> bool) -> bool {
    let deadline = Instant::now() + LIMIT;
    while !condition() {
        if Instant::now() >= deadline {
            return false;
        }
        std::thread::yield_now();
    }
    true
}

pub struct Project {
    pub root: PathBuf,
    pub db: Store,
    _tmp: TempDir,
}

impl Project {
    pub fn new(name: &str) -> Self {
        let tmp = TempDir::new(name);
        let root = tmp.join("project");
        std::fs::create_dir(&root).unwrap();
        let db = Store::open_writer(&tmp.join("index.db")).unwrap();
        Self { root, db, _tmp: tmp }
    }

    pub fn hold(&self, phase: MeasurementPhase, abandon: bool) -> HeldCall {
        HeldCall::start(&self.root, self.db.path(), phase, abandon)
    }
}

impl Drop for Project {
    fn drop(&mut self) {
        end_freshness_measurements();
    }
}

type Answer = Result<Option<PendingChangeCounts>, StoreError>;

/// The caller can time out while its worker remains inside a native phase.
pub struct HeldCall {
    pub release: mpsc::Sender<()>,
    pub stopped: Arc<AtomicBool>,
    answer: mpsc::Receiver<Answer>,
    caller: Option<JoinHandle<()>>,
}

impl HeldCall {
    fn start(root: &Path, database: &Path, hold: MeasurementPhase, abandon: bool) -> Self {
        let (reached_tx, reached) = mpsc::channel();
        let (release, released) = mpsc::channel::<()>();
        let released = Mutex::new(released);
        let stopped = Arc::new(AtomicBool::new(false));
        let stop_seen = stopped.clone();
        let entered = Arc::new(AtomicBool::new(false));
        let in_phase = entered.clone();
        let hook: PhaseHook = Arc::new(move |phase, stop| {
            if phase == hold {
                in_phase.store(true, Ordering::SeqCst);
                let _ = reached_tx.send(());
                while let Err(mpsc::RecvTimeoutError::Timeout) =
                    released.lock().unwrap().recv_timeout(Duration::from_millis(1))
                {
                    if stop.requested() {
                        stop_seen.store(true, Ordering::SeqCst);
                    }
                }
            }
        });
        let (answer_tx, answer) = mpsc::channel();
        let (root, database) = (root.to_path_buf(), database.to_path_buf());
        let caller = std::thread::spawn(move || {
            let start = Instant::now();
            let clock = || {
                if abandon && entered.load(Ordering::SeqCst) {
                    start + LONG * 2
                } else {
                    start
                }
            };
            let options = ChangesSinceIndexOptions {
                timeout: LONG,
                clock: &clock,
                ..Default::default()
            };
            let reader = Store::open_reader(&database).unwrap();
            let _ = answer_tx.send(changes_since_index_with_phases(&root, &reader, &options, hook));
        });
        let call = Self {
            release,
            stopped,
            answer,
            caller: Some(caller),
        };
        reached
            .recv_timeout(LONG + LIMIT)
            .expect("worker reaches the held phase");
        call
    }

    pub fn answer(&mut self) -> Answer {
        let answer = self.answer.recv_timeout(LIMIT).expect("the caller answers");
        self.caller.take().unwrap().join().unwrap();
        answer
    }

    pub fn release(&self) {
        let _ = self.release.send(());
    }
}

impl Drop for HeldCall {
    fn drop(&mut self) {
        self.release();
        if let Some(caller) = self.caller.take() {
            let _ = caller.join();
        }
    }
}
