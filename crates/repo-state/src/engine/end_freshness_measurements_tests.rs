// codechi:test rit
//! `end_freshness_measurements`: a cooperative stop of every live measurement worker, joined until each exits.
//! Pre-operation holds prove cancellation before native work; a post-classification hook proves partial progress.
//! A held thread-local destructor separately proves shutdown waits for worker exit. No hook runs inside native calls.

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::Duration;
use std::time::Instant;

use super::changes_since_index::{
    changes_since_index, changes_since_index_with_phases, ACTIVE_MEASUREMENTS,
};
use super::changes_since_index_options::ChangesSinceIndexOptions;
use ::index::engine::engine_test_support::built;
use ::index::engine::engine_test_support::put;
use super::measurement_phase::MeasurementPhase;
use super::measurement_stop::MeasurementStop;
use super::measurement_test_lock::probe;
use super::measurement_test_support::{database_of, database_reader, wait_until, LIMIT, LONG};
use super::pending_change_counts::PendingChangeCounts;
use ::store::StoreError;

const FILES: [(&str, &str); 4] = [
    ("a.rs", "pub fn a() {}\n"),
    ("b.rs", "pub fn b() {}\n"),
    ("c.rs", "pub fn c() {}\n"),
    ("keep/d.rs", "pub fn d() {}\n"),
];

// How long shutdown is watched for an early return while a phase is held. A correct shutdown never returns in it.
const WINDOW: Duration = Duration::from_millis(200);

type Answer = Result<Option<PendingChangeCounts>, StoreError>;

fn counts(added: usize, modified: usize, removed: usize) -> PendingChangeCounts {
    PendingChangeCounts {
        added,
        modified,
        removed,
    }
}

fn candidate(path: &str) -> MeasurementPhase {
    MeasurementPhase::Candidate(path.into())
}

/// A measurement whose worker reports each phase and waits at `hold` until `release` is taken or dropped.
struct HeldCall {
    reached: Receiver<()>,
    release: Option<Sender<()>>,
    answer: Receiver<Answer>,
    phases: Arc<Mutex<Vec<MeasurementPhase>>>,
    stopped: Arc<AtomicBool>,
    caller: Option<JoinHandle<()>>,
}

impl HeldCall {
    /// An abandoned caller advances its injected clock only after its worker reaches the held phase.
    fn start(root: &Path, database: &Path, hold: MeasurementPhase, abandon: bool) -> HeldCall {
        let (reached_tx, reached) = mpsc::channel();
        let (release, released) = mpsc::channel::<()>();
        let (reached_tx, released) = (Mutex::new(reached_tx), Mutex::new(released));
        let phases = Arc::new(Mutex::new(Vec::new()));
        let recorded = phases.clone();
        let stopped = Arc::new(AtomicBool::new(false));
        let stop_seen = stopped.clone();
        let entered = Arc::new(AtomicBool::new(false));
        let in_phase = entered.clone();
        let hook = Arc::new(move |phase: MeasurementPhase, stop: &MeasurementStop| {
            recorded.lock().unwrap().push(phase.clone());
            if phase == hold {
                in_phase.store(true, Ordering::SeqCst);
                let _ = reached_tx.lock().unwrap().send(());
                while matches!(
                    released
                        .lock()
                        .unwrap()
                        .recv_timeout(Duration::from_millis(1)),
                    Err(mpsc::RecvTimeoutError::Timeout)
                ) {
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
            let counted =
                changes_since_index_with_phases(&root, &database_reader(&database), &options, hook);
            let _ = answer_tx.send(counted);
        });
        HeldCall {
            reached,
            release: Some(release),
            answer,
            phases,
            stopped,
            caller: Some(caller),
        }
    }

    /// Guards real work before the held phase against hanging; this is not a measurement deadline.
    #[track_caller]
    fn wait_reached(&self) {
        self.reached
            .recv_timeout(LONG + LIMIT)
            .expect("the worker reaches the held phase");
    }

    #[track_caller]
    fn answer(&mut self) -> Answer {
        self.answer_within(LIMIT)
    }

    /// Uses a hang guard separate from the owner's measurement budget and scheduling delays.
    #[track_caller]
    fn answer_within(&mut self, bound: Duration) -> Answer {
        let answer = self.answer.recv_timeout(bound).expect("the caller answers");
        if let Some(caller) = self.caller.take() {
            caller.join().unwrap();
        }
        answer
    }

    /// Dropping the sender lets the held phase go on.
    fn release(&mut self) {
        if let Some(release) = self.release.take() {
            let _ = release.send(());
        }
    }

    fn phases(&self) -> Vec<MeasurementPhase> {
        self.phases.lock().unwrap().clone()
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

/// A failed assertion releases every artificial block before joining shutdown.
struct Shutdown {
    done: Receiver<()>,
    thread: Option<JoinHandle<()>>,
    releases: Vec<Sender<()>>,
}

impl Shutdown {
    fn recv_timeout(&self, timeout: Duration) -> Result<(), mpsc::RecvTimeoutError> {
        self.done.recv_timeout(timeout)
    }
}

impl Drop for Shutdown {
    fn drop(&mut self) {
        for release in &self.releases {
            let _ = release.send(());
        }
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

fn shutdown_in_background(held: &[&HeldCall]) -> Shutdown {
    let (done_tx, done) = mpsc::channel();
    let releases = held
        .iter()
        .filter_map(|call| call.release.clone())
        .collect();
    let thread = std::thread::spawn(move || {
        crate::end_freshness_measurements();
        let _ = done_tx.send(());
    });
    Shutdown {
        done,
        thread: Some(thread),
        releases,
    }
}

// slow: real index setup, discovery and hashing may exceed five seconds under shared-machine load.
#[test]
fn rit_ending_with_no_live_measurement_returns_and_a_later_measurement_counts() {
    let _probe = probe();
    let (project, _writer) = built("shutdown-idle", &FILES);
    let _end = super::measurement_test_support::EndMeasurements;
    let root = project.to_path_buf();
    let database = database_of(&root);
    let started = std::time::Instant::now();
    crate::end_freshness_measurements();
    assert!(started.elapsed() < LIMIT, "an idle shutdown is a no-op");
    let counted = changes_since_index(
        &root,
        &database_reader(&database),
        &ChangesSinceIndexOptions {
            timeout: LONG,
            ..ChangesSinceIndexOptions::default()
        },
    );
    assert_eq!(
        counted.unwrap(),
        Some(counts(0, 0, 0)),
        "a later measurement counts normally"
    );
}

// slow: real index setup, discovery and hashing may exceed five seconds under shared-machine load.
#[test]
fn rit_ending_waits_for_a_held_phase_and_a_stopped_worker_runs_no_later_phase() {
    let _probe = probe();
    let (project, _writer) = built("shutdown-held", &FILES);
    let _end = super::measurement_test_support::EndMeasurements;
    let root = project.to_path_buf();
    let database = database_of(&root);
    // Each held phase is followed by the phases still to come: after the stop, none of them may run.
    let phases = [
        MeasurementPhase::Reader,
        MeasurementPhase::Hashes,
        MeasurementPhase::Discovery,
        candidate("a.rs"),
    ];
    for (index, hold) in phases.iter().enumerate() {
        let mut held = HeldCall::start(&root, &database, hold.clone(), false);
        held.wait_reached();
        let done = shutdown_in_background(&[&held]);
        assert!(
            done.recv_timeout(WINDOW).is_err(),
            "shutdown waits while {hold:?} is held"
        );
        held.release();
        assert!(
            done.recv_timeout(LIMIT).is_ok(),
            "shutdown returns once {hold:?} is released"
        );
        assert_eq!(
            held.answer().unwrap(),
            None,
            "a stopped measurement answers unknown"
        );
        assert_eq!(
            held.phases(),
            phases[..=index].to_vec(),
            "no phase runs after the stop request"
        );
    }
}

// slow: real index setup, discovery and hashing may exceed five seconds under shared-machine load.
#[test]
fn rit_ending_settles_an_active_waiter_while_its_worker_is_still_held() {
    let _probe = probe();
    let (project, _writer) = built("shutdown-waiter", &FILES);
    let _end = super::measurement_test_support::EndMeasurements;
    let root = project.to_path_buf();
    let database = database_of(&root);
    let mut held = HeldCall::start(&root, &database, MeasurementPhase::Hashes, false);
    held.wait_reached();
    let done = shutdown_in_background(&[&held]);
    assert!(
        matches!(held.answer(), Ok(None)),
        "the waiting caller is settled unknown by the stop"
    );
    assert!(
        done.recv_timeout(WINDOW).is_err(),
        "shutdown still waits for the held worker to exit"
    );
    held.release();
    assert!(
        done.recv_timeout(LIMIT).is_ok(),
        "shutdown returns once the worker has exited"
    );
}

// slow: real index setup, discovery and hashing may exceed five seconds under shared-machine load.
#[test]
fn rit_ending_stops_an_abandoned_worker_and_frees_both_slots_for_later_work() {
    let _probe = probe();
    let (project, _writer) = built("shutdown-slots", &FILES);
    let (other, _other_writer) = built("shutdown-slots-other", &FILES);
    let (third, _third_writer) = built("shutdown-slots-third", &FILES);
    let _end = super::measurement_test_support::EndMeasurements;
    put(&project, "e.rs", "pub fn e() {}\n");
    let root = project.to_path_buf();
    let other_root = other.to_path_buf();
    let third_root = third.to_path_buf();
    let database = database_of(&root);
    let other_database = database_of(&other_root);
    let third_database = database_of(&third_root);

    // Its injected clock passes the bound only once the worker is held: an abandoned worker.
    let mut abandoned = HeldCall::start(&root, &database, MeasurementPhase::Hashes, true);
    abandoned.wait_reached();
    assert_eq!(
        abandoned.answer().unwrap(),
        None,
        "the caller's bound passed while its worker is held"
    );
    let mut waiting = HeldCall::start(
        &other_root,
        &other_database,
        MeasurementPhase::Hashes,
        false,
    );
    waiting.wait_reached();

    let done = shutdown_in_background(&[&abandoned, &waiting]);
    assert!(
        wait_until(
            || abandoned.stopped.load(Ordering::SeqCst) && waiting.stopped.load(Ordering::SeqCst)
        ),
        "all workers receive stop before any join can finish"
    );
    assert!(
        done.recv_timeout(WINDOW).is_err(),
        "shutdown waits for the abandoned and the waiting worker"
    );
    abandoned.release();
    waiting.release();
    assert!(
        done.recv_timeout(LIMIT).is_ok(),
        "shutdown returns once both workers have exited"
    );
    assert_eq!(
        waiting.answer().unwrap(),
        None,
        "the waiting caller is answered unknown"
    );

    // Both slots are free: two more held workers start, and a third root is refused rather than waiting for a slot.
    let mut again = HeldCall::start(&root, &database, MeasurementPhase::Hashes, false);
    again.wait_reached();
    let mut second = HeldCall::start(
        &other_root,
        &other_database,
        MeasurementPhase::Hashes,
        false,
    );
    second.wait_reached();
    let default = ChangesSinceIndexOptions::default();
    let refused = changes_since_index(&third_root, &database_reader(&third_database), &default);
    assert_eq!(
        refused.unwrap(),
        None,
        "two distinct held workers still deny a third root"
    );
    again.release();
    second.release();
    let _ = again.answer_within(LONG + LIMIT);
    let _ = second.answer_within(LONG + LIMIT);
    crate::end_freshness_measurements();
}

// slow: real index setup, discovery and hashing may exceed five seconds under shared-machine load.
#[test]
fn rit_an_unblocked_worker_stops_between_candidates_before_finishing_them() {
    struct WorkerExit {
        entering: Sender<()>,
        released: Receiver<()>,
        exited: Sender<()>,
    }

    impl Drop for WorkerExit {
        fn drop(&mut self) {
            let _ = self.entering.send(());
            let _ = self.released.recv();
            let _ = self.exited.send(());
        }
    }

    std::thread_local! {
        static WORKER_EXIT: std::cell::RefCell<Option<WorkerExit>> = const {
            std::cell::RefCell::new(None)
        };
    }

    let _probe = probe();
    let (project, _writer) = built("shutdown-unblocked", &FILES);
    let _end = super::measurement_test_support::EndMeasurements;
    put(&project, "a.rs", "pub fn changed() {}\n");
    let root = project.to_path_buf();
    let database = database_of(&root);
    let recorded = Arc::new(Mutex::new(Vec::new()));
    let log = recorded.clone();
    let (
        classified,
        at_exit,
        joining,
        slots,
        premature,
        returned,
        exited,
        answer,
    ) = std::thread::scope(|scope| {
        let (classified_tx, classified) = mpsc::channel();
        let (entering, at_exit) = mpsc::channel();
        let (release, released) = mpsc::channel();
        let (exited, exit_seen) = mpsc::channel();
        let on_exit = Mutex::new(Some(WorkerExit {
            entering,
            released,
            exited,
        }));
        let hook = Arc::new(move |phase: MeasurementPhase, stop: &MeasurementStop| {
            log.lock().unwrap().push(phase.clone());
            if matches!(phase, MeasurementPhase::Classified(..)) {
                WORKER_EXIT.with(|exit| *exit.borrow_mut() = on_exit.lock().unwrap().take());
                // Stop synchronously after a real result, with no wait or block in the count hook.
                stop.request();
                let _ = classified_tx.send(());
            }
        });
        let caller = scope.spawn(move || {
            let options = ChangesSinceIndexOptions {
                timeout: LONG,
                ..Default::default()
            };
            changes_since_index_with_phases(&root, &database_reader(&database), &options, hook)
        });
        // Discovery and hashing need LONG + LIMIT; reaching thread exit then needs only LIMIT for coordination.
        let classified = classified.recv_timeout(LONG + LIMIT).is_ok();
        let at_exit = at_exit.recv_timeout(LIMIT).is_ok();
        // Only thread teardown is held: classification has stopped and the count hook has returned.
        let mut done = shutdown_in_background(&[]);
        done.releases.push(release);
        let joining = wait_until(|| ACTIVE_MEASUREMENTS.state.lock().unwrap().ending);
        let premature = done.recv_timeout(WINDOW).is_ok();
        let slots = ACTIVE_MEASUREMENTS.unfinished();
        // Release before joining or asserting; Shutdown also releases before joining on unwind.
        done.releases.clear();
        let returned = done.recv_timeout(LIMIT).is_ok();
        let exited = exit_seen.try_recv().is_ok();
        let answer = caller.join().unwrap();
        drop(done);
        (
            classified,
            at_exit,
            joining,
            slots,
            premature,
            returned,
            exited,
            answer,
        )
    });
    assert!(classified, "the worker classified its first candidate");
    assert!(
        at_exit,
        "the actual measurement thread entered its exit destructor"
    );
    assert!(joining, "public shutdown started while worker exit was held");
    assert_eq!(slots, 1, "the worker retains its slot through thread teardown");
    assert!(
        !premature,
        "public shutdown cannot return while worker exit is held"
    );
    assert!(returned, "shutdown returns after thread exit is released");
    assert!(
        exited,
        "worker teardown finished before public shutdown returned"
    );
    assert!(
        matches!(answer, Ok(None)),
        "a stopped count is unknown, not partial"
    );
    {
        let state = ACTIVE_MEASUREMENTS.state.lock().unwrap();
        assert!(state.live.is_empty(), "shutdown retained no worker handles");
        assert!(state.pending.is_empty(), "shutdown retained no in-flight root");
        assert!(!state.ending, "shutdown completed before returning");
    }
    let recorded = recorded.lock().unwrap();
    let completed = recorded
        .iter()
        .filter_map(|phase| match phase {
            MeasurementPhase::Classified(path, counts) => Some((path.as_str(), *counts)),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert!(
        !completed.is_empty() && completed.len() < FILES.len(),
        "the worker completed at least one classification, but not the whole tree"
    );
    assert_eq!(completed, vec![("a.rs", counts(0, 1, 0))]);
    assert_eq!(
        *recorded,
        vec![
            MeasurementPhase::Reader,
            MeasurementPhase::Hashes,
            MeasurementPhase::Discovery,
            candidate("a.rs"),
            MeasurementPhase::Classified("a.rs".into(), counts(0, 1, 0)),
        ],
        "after the applied a.rs result requests stop, no later candidate starts or completes"
    );
}

// slow: real index setup, discovery and hashing may exceed five seconds under shared-machine load.
#[test]
fn rit_a_measurement_after_ending_counts_the_disk_and_joins_nothing_stale() {
    let _probe = probe();
    let (project, _writer) = built("shutdown-stale", &FILES);
    let _end = super::measurement_test_support::EndMeasurements;
    let root = project.to_path_buf();
    let database = database_of(&root);
    let mut held = HeldCall::start(&root, &database, MeasurementPhase::Hashes, false);
    held.wait_reached();
    let done = shutdown_in_background(&[&held]);
    assert!(
        wait_until(|| held.stopped.load(Ordering::SeqCst)),
        "shutdown requests stop before release"
    );
    held.release();
    assert!(
        done.recv_timeout(LIMIT).is_ok(),
        "shutdown returns once the worker has exited"
    );
    assert!(
        matches!(held.answer(), Ok(None)),
        "the stopped measurement answered unknown"
    );
    put(&project, "e.rs", "pub fn e() {}\n");
    let counted = changes_since_index(
        &root,
        &database_reader(&database),
        &ChangesSinceIndexOptions {
            timeout: LONG,
            ..ChangesSinceIndexOptions::default()
        },
    );
    assert_eq!(
        counted.unwrap(),
        Some(counts(1, 0, 0)),
        "no stale in-flight entry: the disk is measured again"
    );
}
