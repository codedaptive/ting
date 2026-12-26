// codechi:test rit
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant};

use super::bounded_measurement::bounded_measurement;
use super::measurement_registry::MeasurementRegistry;
use super::measurement_test_support::{wait_until, LIMIT};
use super::{PendingChangeCounts, PendingChangeReport};
use ::store::StoreError;

// Distinct roots: a call on a root already in flight joins that measurement instead of taking a slot.
fn root(name: &str) -> &Path {
    Path::new(name)
}

#[test]
fn the_deadline_returns_unknown_while_discovery_is_still_blocked() {
    static ACTIVE: MeasurementRegistry = MeasurementRegistry::new();
    let (release, blocked) = mpsc::channel();
    let (began, started) = mpsc::channel();
    let before = Instant::now();
    let result = bounded_measurement(
        &ACTIVE,
        root("measure/a"),
        Path::new("index.db"),
        Duration::from_millis(20),
        &Instant::now,
        move |_, _| {
            began.send(()).unwrap();
            // Models discovery or a store read that cannot cooperatively check the deadline.
            let _ = blocked.recv();
            Ok(Some(PendingChangeReport { counts: PendingChangeCounts { added: 9, ..Default::default() }, sparse_unread: false }))
        },
    );
    let elapsed = before.elapsed();
    // Release before asserting, so even a failing assertion cannot strand the worker.
    let _ = release.send(());
    ACTIVE.end();
    assert_eq!(
        result.unwrap(),
        None,
        "a late count is unknown, not a partial answer"
    );
    assert!(
        elapsed < Duration::from_secs(1),
        "the caller must not join blocked discovery"
    );
    assert!(
        started.try_recv().is_ok(),
        "the blocked discovery actually started"
    );
}

#[test]
fn timed_out_workers_keep_the_two_slots_until_they_exit() {
    static ACTIVE: MeasurementRegistry = MeasurementRegistry::new();
    let mut releases = Vec::new();
    for name in ["measure/a", "measure/b"] {
        let (release, blocked) = mpsc::channel();
        releases.push(release);
        assert_eq!(
            bounded_measurement(
                &ACTIVE,
                root(name),
                Path::new("index.db"),
                Duration::from_millis(20),
                &Instant::now,
                move |_, _| {
                    let _ = blocked.recv();
                    Ok(Some(PendingChangeReport { counts: PendingChangeCounts::default(), sparse_unread: false }))
                }
            )
            .unwrap(),
            None
        );
    }
    let held = ACTIVE.unfinished();
    let third = bounded_measurement(
        &ACTIVE,
        root("measure/c"),
        Path::new("index.db"),
        Duration::from_secs(1),
        &Instant::now,
        |_, _| {
            panic!("a third measurement must not be started");
        },
    );
    for release in releases {
        let _ = release.send(());
    }
    ACTIVE.end();
    assert_eq!(held, 2);
    assert_eq!(third.unwrap(), None);
    assert_eq!(
        bounded_measurement(
            &ACTIVE,
            root("measure/c"),
            Path::new("index.db"),
            Duration::from_secs(1),
            &Instant::now,
            |_, _| { Ok(Some(PendingChangeReport { counts: PendingChangeCounts::default(), sparse_unread: false })) }
        )
        .unwrap(),
        Some(PendingChangeReport { counts: PendingChangeCounts::default(), sparse_unread: false }),
        "exited workers release their slots"
    );
    ACTIVE.end();
}

#[test]
fn progress_checks_the_injected_clock_and_unknown_drops_the_receiver() {
    static ACTIVE: MeasurementRegistry = MeasurementRegistry::new();
    let start = Instant::now();
    let ticks = AtomicUsize::new(0);
    let clock = || start + Duration::from_secs(ticks.fetch_add(1, Ordering::SeqCst) as u64);
    let (ended, finished) = mpsc::channel();
    let result = bounded_measurement(
        &ACTIVE,
        root("measure/a"),
        Path::new("index.db"),
        Duration::from_secs(3),
        &clock,
        move |progress, _| {
            let mut checkpoints = 0;
            while progress.send(Ok(None)).is_ok() {
                checkpoints += 1;
            }
            ended.send(checkpoints).unwrap();
            Ok(None)
        },
    );
    let checkpoints = finished.recv_timeout(Duration::from_secs(1)).unwrap();
    ACTIVE.end();
    assert_eq!(result.unwrap(), None);
    assert!(
        checkpoints > 0,
        "the deadline was reached during the count, not at entry"
    );
}

#[test]
fn the_slot_is_held_until_the_final_answer_is_received() {
    static ACTIVE: MeasurementRegistry = MeasurementRegistry::new();
    let gate = Mutex::new(());
    let hold = gate.lock().unwrap();
    let start = Instant::now();
    let calls = AtomicUsize::new(0);
    // Call 0 is the entry and call 1 the first receive: holding the gate there keeps the caller from receiving, so
    // the worker's final send cannot complete while its work has already returned.
    let clock = || {
        if calls.fetch_add(1, Ordering::SeqCst) == 1 {
            drop(gate.lock().unwrap());
        }
        start
    };
    let (ready, ready_seen) = mpsc::channel();
    let (second_release, second_held) = mpsc::channel::<()>();
    let (third_started, third_seen) = mpsc::channel();
    let (third_release, third_held) = mpsc::channel::<()>();
    let (held, third_admitted, ready_signalled) = std::thread::scope(|scope| {
        scope.spawn(move || {
            bounded_measurement(
                &ACTIVE,
                root("measure/a"),
                Path::new("index.db"),
                Duration::from_secs(60),
                &clock,
                move |_, _| {
                    let _ = ready.send(());
                    Ok(Some(PendingChangeReport { counts: PendingChangeCounts { added: 1, ..Default::default() }, sparse_unread: false }))
                },
            )
        });
        let ready_signalled = ready_seen.recv_timeout(Duration::from_secs(5)).is_ok();
        // Wait for the slot to be released, or for the deadline, so a held slot is observed rather than assumed.
        let deadline = Instant::now() + Duration::from_secs(1);
        while ACTIVE.unfinished() != 0 && Instant::now() < deadline {
            std::thread::yield_now();
        }
        let held = ACTIVE.unfinished();
        let _ = bounded_measurement(
            &ACTIVE,
            root("measure/b"),
            Path::new("index.db"),
            Duration::from_millis(50),
            &Instant::now,
            move |_, _| {
                let _ = second_held.recv();
                Ok(None)
            },
        );
        let _ = bounded_measurement(
            &ACTIVE,
            root("measure/c"),
            Path::new("index.db"),
            Duration::from_millis(50),
            &Instant::now,
            move |_, _| {
                let _ = third_started.send(());
                let _ = third_held.recv();
                Ok(None)
            },
        );
        let third_admitted = third_seen.recv_timeout(Duration::from_secs(1)).is_ok();
        // Release every blocked party before any assertion, so a failing assertion cannot strand a worker.
        drop(hold);
        let _ = second_release.send(());
        let _ = third_release.send(());
        (held, third_admitted, ready_signalled)
    });
    assert!(
        ready_signalled,
        "the work callback must return its final answer"
    );
    assert_eq!(
        held, 1,
        "the slot is held until the final answer is received, not when the work returns"
    );
    assert!(
        !third_admitted,
        "a third measurement must not start while two workers are live"
    );
    ACTIVE.end();
}

#[test]
fn a_same_root_caller_blocked_on_the_registry_lock_joins_the_pending_measurement() {
    static ACTIVE: MeasurementRegistry = MeasurementRegistry::new();
    let (release, held) = mpsc::channel::<()>();
    let runs = Arc::new(AtomicUsize::new(0));
    let owner_runs = runs.clone();
    let owner = std::thread::spawn(move || {
        bounded_measurement(
            &ACTIVE,
            root("measure/a"),
            Path::new("index.db"),
            Duration::from_secs(60),
            &Instant::now,
            move |_, _| {
                owner_runs.fetch_add(1, Ordering::SeqCst);
                let _ = held.recv();
                Ok(Some(PendingChangeReport { counts: PendingChangeCounts { added: 7, ..Default::default() }, sparse_unread: false }))
            },
        )
    });
    assert!(
        wait_until(|| ACTIVE.waiters(root("measure/a")) == 1),
        "the owner's measurement is in flight"
    );
    let (answer, answered) = mpsc::channel();
    let caller = ACTIVE.with_admission_locked(|| {
        let contended = ACTIVE.contended.load(Ordering::SeqCst);
        let caller = std::thread::spawn(move || {
            let _ = answer.send(bounded_measurement(
                &ACTIVE,
                root("measure/a"),
                Path::new("index.db"),
                Duration::from_secs(60),
                &Instant::now,
                |_, _| {
                    panic!("a joined caller must not start a worker");
                },
            ));
        });
        // The counter moves only when the caller's first attempt found the lock held, which this closure still
        // holds: the caller met the held lock and is now waiting for it.
        assert!(
            wait_until(|| ACTIVE.contended.load(Ordering::SeqCst) == contended + 1),
            "the caller finds the registry lock held and waits for it"
        );
        // A waiting caller has not answered: it neither took unknown nor got past admission.
        assert!(
            matches!(answered.try_recv(), Err(mpsc::TryRecvError::Empty)),
            "a same-root caller waits for the registry lock instead of answering"
        );
        caller
    });
    // Released: the waiting caller takes the lock, finds the root pending and joins it.
    assert!(
        wait_until(|| ACTIVE.waiters(root("measure/a")) == 2),
        "once the lock is released the caller joins the pending measurement"
    );
    drop(release);
    let expected = Some(PendingChangeReport { counts: PendingChangeCounts { added: 7, ..Default::default() }, sparse_unread: false });
    assert_eq!(owner.join().unwrap().unwrap(), expected);
    assert_eq!(
        answered
            .recv_timeout(LIMIT)
            .expect("the joined caller is settled with the owner's answer")
            .unwrap(),
        expected,
        "the joined caller takes the one measurement's answer"
    );
    caller.join().unwrap();
    assert_eq!(runs.load(Ordering::SeqCst), 1, "one work invocation serves the root");
    assert!(wait_until(|| ACTIVE.is_idle()), "no pending root or live thread remains");
    ACTIVE.end();
}

#[test]
fn a_poisoned_registry_still_admits_an_owner() {
    static ACTIVE: MeasurementRegistry = MeasurementRegistry::new();
    assert!(std::thread::spawn(
        || ACTIVE.with_admission_locked(|| -> () { panic!("poison this test's registry") })
    )
    .join()
    .is_err());
    assert!(ACTIVE.is_poisoned());
    let runs = Arc::new(AtomicUsize::new(0));
    let work_runs = runs.clone();
    assert_eq!(
        bounded_measurement(
            &ACTIVE,
            root("measure/a"),
            Path::new("index.db"),
            Duration::from_secs(1),
            &Instant::now,
            move |_, _| {
                work_runs.fetch_add(1, Ordering::SeqCst);
                Ok(Some(PendingChangeReport { counts: PendingChangeCounts { added: 3, ..Default::default() }, sparse_unread: false }))
            }
        )
        .unwrap(),
        Some(PendingChangeReport { counts: PendingChangeCounts { added: 3, ..Default::default() }, sparse_unread: false }),
        "the poisoned lock is recovered and the owner is admitted"
    );
    assert_eq!(runs.load(Ordering::SeqCst), 1, "the work runs once");
    assert!(wait_until(|| ACTIVE.is_idle()), "no pending root or live thread remains");
    ACTIVE.end();
}

#[test]
fn store_errors_are_returned_and_worker_unknown_is_not_an_empty_count() {
    static ACTIVE: MeasurementRegistry = MeasurementRegistry::new();
    let result = bounded_measurement(
        &ACTIVE,
        root("measure/a"),
        Path::new("index.db"),
        Duration::from_secs(1),
        &Instant::now,
        |_, _| Err(StoreError::ReadOnly),
    );
    assert!(matches!(result, Err(StoreError::ReadOnly)));
    assert_eq!(
        bounded_measurement(
            &ACTIVE,
            root("measure/a"),
            Path::new("index.db"),
            Duration::from_secs(1),
            &Instant::now,
            |_, _| Ok(None)
        )
        .unwrap(),
        None
    );
    ACTIVE.end();
}
