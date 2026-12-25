//! Fixtures for the shared-measurement tests: caller clocks that park or report, held callers, and a wait on
//! observed state.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{self, Receiver, Sender, SyncSender};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use super::measurement_pending::{Answer, MeasurementPending};
use super::measurement_phase::MeasurementPhase;
use super::measurement_registry::MeasurementRegistry;
use super::measurement_stop::MeasurementStop;
use ::store::Store;

/// Drop after all held callers are released, before the fixture's project and index are removed.
pub(super) struct EndMeasurements;

impl Drop for EndMeasurements {
    fn drop(&mut self) {
        crate::end_freshness_measurements();
    }
}

/// Hang guard for coordination that does not perform discovery or hashing.
pub(super) const LIMIT: Duration = Duration::from_secs(10);

/// Test measurement budget that leaves headroom for real discovery and hashing under load.
pub(super) const LONG: Duration = Duration::from_secs(60);

pub(super) fn database_of(root: &std::path::Path) -> std::path::PathBuf {
    root.parent().unwrap().join("index.db")
}

pub(super) fn database_reader(database: &std::path::Path) -> Store {
    Store::open_reader(database).unwrap()
}

pub(super) fn registered_pending(
    registry: &MeasurementRegistry,
    root: &str,
    waiting: usize,
) -> (Arc<MeasurementPending>, SyncSender<Answer>) {
    let pending = Arc::new(MeasurementPending::new("pinned/index.db".into()));
    let (send, receive) = mpsc::sync_channel(0);
    *pending.receive.lock().unwrap() = Some(receive);
    pending.waiting.store(waiting, Ordering::SeqCst);
    registry
        .state
        .lock()
        .unwrap()
        .pending
        .push((root.into(), pending.clone()));
    (pending, send)
}

/// A caller clock. Its second sample reports on the receiver that
/// `new` returns, waits until the sender `new` returns is dropped, then answers `after` for that sample only.
/// All other samples answer `start`.
pub(super) struct Hold {
    start: Instant,
    after: Instant,
    samples: AtomicUsize,
    reached: Mutex<Sender<()>>,
    released: Mutex<Receiver<()>>,
}

impl Hold {
    pub(super) fn new(start: Instant, after: Instant) -> (Hold, Receiver<()>, Sender<()>) {
        let (reached, parked) = mpsc::channel();
        let (release, released) = mpsc::channel();
        let hold = Hold {
            start,
            after,
            samples: AtomicUsize::new(0),
            reached: Mutex::new(reached),
            released: Mutex::new(released),
        };
        (hold, parked, release)
    }

    pub(super) fn clock(&self) -> Instant {
        if self.samples.fetch_add(1, Ordering::SeqCst) != 1 {
            return self.start;
        }
        let _ = self.reached.lock().unwrap().send(());
        let _ = self.released.lock().unwrap().recv();
        self.after
    }
}

/// Polls observed state until `condition` holds, at most `LIMIT`; whether it did. No sleep: the poll yields.
pub(super) fn wait_until(condition: impl Fn() -> bool) -> bool {
    let deadline = Instant::now() + LIMIT;
    while !condition() {
        if Instant::now() >= deadline {
            return false;
        }
        std::thread::yield_now();
    }
    true
}

/// A phase hook for a count or a measurement: it reports the phases it sees.
pub(super) type PhaseHook = Arc<dyn Fn(MeasurementPhase, &MeasurementStop) + Send + Sync>;

/// Runs a caller on its own thread and holds its inline count or worker in the hook at `hold`. `finish` releases
/// the hook and takes the answer. Drop also releases the hook and joins the caller; `EndMeasurements` separately
/// joins any bounded worker that may still be exiting.
pub(super) struct HeldCaller<T> {
    reached: Receiver<()>,
    release: Option<Sender<()>>,
    answer: Receiver<T>,
    caller: Option<JoinHandle<()>>,
}

impl<T: Send + 'static> HeldCaller<T> {
    /// Runs `call` with a hook that reports `hold` and waits there until released.
    pub(super) fn start(
        hold: MeasurementPhase,
        call: impl FnOnce(PhaseHook) -> T + Send + 'static,
    ) -> HeldCaller<T> {
        let (reached_tx, reached) = mpsc::channel();
        let (release, released) = mpsc::channel::<()>();
        let (reached_tx, released) = (Mutex::new(reached_tx), Mutex::new(released));
        let hook: PhaseHook = Arc::new(move |phase: MeasurementPhase, _: &MeasurementStop| {
            if phase == hold {
                let _ = reached_tx.lock().unwrap().send(());
                let _ = released.lock().unwrap().recv();
            }
        });
        let (answer_tx, answer) = mpsc::channel();
        let caller = std::thread::spawn(move || {
            let _ = answer_tx.send(call(hook));
        });
        HeldCaller {
            reached,
            release: Some(release),
            answer,
            caller: Some(caller),
        }
    }

    /// Waits for the held hook; `LONG + LIMIT` guards real work before the hold against hanging.
    #[track_caller]
    pub(super) fn wait_reached(&self) {
        self.reached
            .recv_timeout(LONG + LIMIT)
            .expect("the caller reaches the held phase");
    }

    /// Releases the hook, receives the answer with a `LIMIT` hang guard, then joins the caller.
    #[track_caller]
    pub(super) fn finish(&mut self) -> T {
        self.finish_within(LIMIT)
    }

    /// Releases the hook, receives the answer with the supplied hang guard, then joins the caller.
    #[track_caller]
    pub(super) fn finish_within(&mut self, bound: Duration) -> T {
        self.release.take();
        let answer = self
            .answer
            .recv_timeout(bound)
            .expect("the caller answers once released");
        if let Some(caller) = self.caller.take() {
            let _ = caller.join();
        }
        answer
    }
}

impl<T> Drop for HeldCaller<T> {
    fn drop(&mut self) {
        self.release.take();
        if let Some(caller) = self.caller.take() {
            let _ = caller.join();
        }
    }
}
