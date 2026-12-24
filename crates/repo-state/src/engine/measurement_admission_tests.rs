// codechi:test zit
//! Admission waits for the registry lock to decide owner, join or rejection, then samples the clock outside it.
//! Tests cover a slow clock and another-root re-entry without holding up another root's admission.

use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{mpsc, mpsc::TryRecvError, Arc, Mutex, TryLockError};
use std::time::{Duration, Instant};

use super::bounded_measurement::bounded_measurement;
use super::measurement_registry::MeasurementRegistry;
use super::measurement_test_support::{wait_until, LIMIT};
use super::PendingChangeCounts;

fn counts(added: usize) -> PendingChangeCounts {
    PendingChangeCounts {
        added,
        ..Default::default()
    }
}

#[test]
fn a_zero_budget_without_a_pending_root_never_admits_work() {
    static REGISTRY: MeasurementRegistry = MeasurementRegistry::new();
    let samples = AtomicUsize::new(0);
    let clock = || {
        samples.fetch_add(1, Ordering::SeqCst);
        Instant::now()
    };
    let answer = bounded_measurement(
        &REGISTRY,
        Path::new("before-work"),
        Path::new("pinned.db"),
        Duration::ZERO,
        &clock,
        |_, _| panic!("zero budget must not invoke work"),
    );
    assert_eq!(answer.unwrap(), None);
    assert_eq!(samples.load(Ordering::SeqCst), 1);
    assert!(REGISTRY.is_idle());
}

#[test]
fn a_caller_blocked_on_the_registry_lock_joins_and_drops_its_phase_sender_without_starting_work() {
    static REGISTRY: MeasurementRegistry = MeasurementRegistry::new();
    let (release, held) = mpsc::channel::<()>();
    let owner = std::thread::spawn(move || {
        bounded_measurement(
            &REGISTRY,
            Path::new("measure/a"),
            Path::new("pinned.db"),
            Duration::from_secs(60),
            &Instant::now,
            move |_, _| {
                let _ = held.recv();
                Ok(Some(counts(5)))
            },
        )
    });
    assert!(
        wait_until(|| REGISTRY.waiters(Path::new("measure/a")) == 1),
        "the owner's measurement is in flight"
    );
    let (phase, phase_signal) = mpsc::channel::<()>();
    let runs = Arc::new(AtomicUsize::new(0));
    let work_runs = runs.clone();
    let (answer, answered) = mpsc::channel();
    let caller = REGISTRY.with_admission_locked(|| {
        let contended = REGISTRY.contended.load(Ordering::SeqCst);
        let caller = std::thread::spawn(move || {
            let result = bounded_measurement(
                &REGISTRY,
                Path::new("measure/a"),
                Path::new("pinned.db"),
                Duration::from_secs(60),
                &Instant::now,
                move |_, _| {
                    work_runs.fetch_add(1, Ordering::SeqCst);
                    let _ = phase.send(());
                    Ok(None)
                },
            );
            let _ = answer.send(result);
        });
        // The counter moves only when the caller's first attempt found the lock held, which this closure still
        // holds: the caller met the held lock and is now waiting for it.
        assert!(
            wait_until(|| REGISTRY.contended.load(Ordering::SeqCst) == contended + 1),
            "the caller finds the registry lock held and waits for it"
        );
        // A waiting caller has not answered: it neither took unknown nor got past admission.
        assert!(
            matches!(answered.try_recv(), Err(TryRecvError::Empty)),
            "a same-root caller waits for the registry lock instead of answering unknown"
        );
        caller
    });
    // Released: the waiting caller takes the lock, finds the root pending and joins it.
    assert!(
        wait_until(|| REGISTRY.waiters(Path::new("measure/a")) == 2),
        "once the lock is released the caller joins the pending measurement"
    );
    drop(release);
    assert_eq!(owner.join().unwrap().unwrap(), Some(counts(5)));
    let result = answered
        .recv_timeout(LIMIT)
        .expect("the joined caller is settled with the owner's answer");
    caller.join().unwrap();
    assert_eq!(
        result.unwrap(),
        Some(counts(5)),
        "the joined caller takes the owner's answer"
    );
    assert_eq!(
        runs.load(Ordering::SeqCst),
        0,
        "the joined caller's work and its phase hook never run"
    );
    assert_eq!(
        phase_signal.try_recv(),
        Err(TryRecvError::Disconnected),
        "the joined closure's phase sender is dropped, so the held phase receiver disconnects"
    );
    assert!(
        wait_until(|| REGISTRY.is_idle()),
        "no pending root or live thread remains once the measurement settles"
    );
    REGISTRY.end();
}

#[test]
fn a_caller_on_a_distinct_root_blocked_on_the_registry_lock_becomes_owner_and_takes_a_slot() {
    static REGISTRY: MeasurementRegistry = MeasurementRegistry::new();
    let (release, held) = mpsc::channel::<()>();
    let (answer, answered) = mpsc::channel();
    let caller = REGISTRY.with_admission_locked(|| {
        let contended = REGISTRY.contended.load(Ordering::SeqCst);
        let caller = std::thread::spawn(move || {
            let result = bounded_measurement(
                &REGISTRY,
                Path::new("measure/distinct"),
                Path::new("pinned.db"),
                Duration::from_secs(60),
                &Instant::now,
                move |_, _| {
                    let _ = held.recv();
                    Ok(Some(counts(7)))
                },
            );
            let _ = answer.send(result);
        });
        assert!(
            wait_until(|| REGISTRY.contended.load(Ordering::SeqCst) == contended + 1),
            "the caller finds the registry lock held and waits for it"
        );
        assert!(
            matches!(answered.try_recv(), Err(TryRecvError::Empty)),
            "a distinct-root caller waits for the registry lock instead of answering unknown"
        );
        caller
    });
    // Released: no root is pending, so the waiting caller is admitted as owner and its worker takes one slot.
    assert!(
        wait_until(|| REGISTRY.unfinished() == 1),
        "once the lock is released the caller becomes owner and its worker occupies one slot"
    );
    drop(release);
    let result = answered
        .recv_timeout(LIMIT)
        .expect("the owner answers once its work is released");
    caller.join().unwrap();
    REGISTRY.end();
    assert_eq!(
        result.unwrap(),
        Some(counts(7)),
        "the distinct-root caller measures rather than answering unknown"
    );
}

#[test]
fn the_owner_samples_its_clock_only_while_the_registry_is_unlocked() {
    static REGISTRY: MeasurementRegistry = MeasurementRegistry::new();
    let samples = AtomicUsize::new(0);
    let locked = AtomicUsize::new(0);
    let clock = || {
        samples.fetch_add(1, Ordering::SeqCst);
        if let Err(TryLockError::WouldBlock) = REGISTRY.state.try_lock() {
            locked.fetch_add(1, Ordering::SeqCst);
        }
        Instant::now()
    };
    let answer = bounded_measurement(
        &REGISTRY,
        Path::new("measure/a"),
        Path::new("pinned.db"),
        Duration::from_secs(60),
        &clock,
        |_, _| Ok(Some(counts(1))),
    );
    REGISTRY.end();
    assert_eq!(answer.unwrap(), Some(counts(1)));
    assert!(
        samples.load(Ordering::SeqCst) >= 1,
        "the owner samples its clock"
    );
    assert_eq!(
        locked.load(Ordering::SeqCst),
        0,
        "no clock sample is taken while the registry lock is held"
    );
}

#[test]
fn a_slow_clock_on_one_root_does_not_stall_admission_on_another() {
    static REGISTRY: MeasurementRegistry = MeasurementRegistry::new();
    let (reached, parked) = mpsc::channel::<()>();
    let (release, released) = mpsc::channel::<()>();
    let slow = std::thread::spawn(move || {
        let first = AtomicBool::new(true);
        let (reached, released) = (Mutex::new(reached), Mutex::new(released));
        let clock = || {
            if first.swap(false, Ordering::SeqCst) {
                let _ = reached.lock().unwrap().send(());
                let _ = released.lock().unwrap().recv();
            }
            Instant::now()
        };
        bounded_measurement(
            &REGISTRY,
            Path::new("measure/a"),
            Path::new("pinned.db"),
            Duration::from_secs(60),
            &clock,
            |_, _| Ok(Some(counts(1))),
        )
    });
    parked
        .recv_timeout(LIMIT)
        .expect("root A's owner parks in its first clock sample");
    let (answer, answered) = mpsc::channel();
    let other = std::thread::spawn(move || {
        let _ = answer.send(bounded_measurement(
            &REGISTRY,
            Path::new("measure/b"),
            Path::new("pinned.db"),
            Duration::from_secs(60),
            &Instant::now,
            |_, _| Ok(Some(counts(2))),
        ));
    });
    let other_answer = answered.recv_timeout(LIMIT);
    // Release before asserting, so a failing assertion cannot strand root A's owner.
    drop(release);
    let slow_answer = slow.join().unwrap();
    other.join().unwrap();
    REGISTRY.end();
    assert_eq!(
        other_answer
            .expect("root B answers while root A's clock is parked")
            .unwrap(),
        Some(counts(2)),
        "root B is admitted and measured while root A's clock is slow"
    );
    assert_eq!(slow_answer.unwrap(), Some(counts(1)));
}

#[test]
fn a_clock_that_measures_another_root_on_the_same_thread_does_not_deadlock() {
    static REGISTRY: MeasurementRegistry = MeasurementRegistry::new();
    let (answers, answered) = mpsc::channel();
    // Same-root re-entry from the owner's clock is unsupported, so only another root is measured from the clock.
    let caller = std::thread::spawn(move || {
        let first = AtomicBool::new(true);
        let nested = Mutex::new(None);
        let clock = || {
            if first.swap(false, Ordering::SeqCst) {
                *nested.lock().unwrap() = Some(bounded_measurement(
                    &REGISTRY,
                    Path::new("measure/b"),
                    Path::new("pinned.db"),
                    Duration::from_secs(60),
                    &Instant::now,
                    |_, _| Ok(Some(counts(2))),
                ));
            }
            Instant::now()
        };
        let outer = bounded_measurement(
            &REGISTRY,
            Path::new("measure/a"),
            Path::new("pinned.db"),
            Duration::from_secs(60),
            &clock,
            |_, _| Ok(Some(counts(1))),
        );
        let _ = answers.send((outer, nested.into_inner().unwrap()));
    });
    let (outer, nested) = answered
        .recv_timeout(LIMIT)
        .expect("a clock that measures another root on the same thread does not deadlock");
    caller.join().unwrap();
    REGISTRY.end();
    assert_eq!(outer.unwrap(), Some(counts(1)), "root A answers");
    assert_eq!(
        nested.expect("root A's clock measured root B").unwrap(),
        Some(counts(2)),
        "root B, measured from root A's clock, is admitted rather than answered unknown"
    );
}
