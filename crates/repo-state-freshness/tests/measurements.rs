#![cfg(any(debug_assertions, feature = "test-support"))]

mod workers;

use repo_state_freshness::measurement_test_support::*;
use repo_state_freshness::*;
use source_index_api::PendingChangeCounts;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant};
use store::{Store, StoreError};
use workers::{wait_until, Project, LIMIT, LONG};

#[test]
fn rit_shared_measurement_store_error_reaches_every_caller() {
    let _guard = measurement_test_lock();
    let project = Project::new("shared-measurement-error");
    let root = &project.root;
    let database = project.db.path();
    let mut owner = project.hold(MeasurementPhase::Reader, false);
    let (first, second) = std::thread::scope(|scope| {
        // Open both callers' readers before removing the index. Only the worker will see it gone.
        let joiner = scope.spawn(|| {
            let reader = Store::open_reader(database).unwrap();
            let options = ChangesSinceIndexOptions {
                timeout: Duration::ZERO,
                ..Default::default()
            };
            changes_since_index(root, &reader, &options)
        });
        let joined = wait_until(|| waiters(root) == 2);
        let removed = std::fs::remove_file(database);
        owner.release();
        assert!(joined);
        removed.unwrap();
        (owner.answer().unwrap_err(), joiner.join().unwrap().unwrap_err())
    });
    let original = Store::open_reader(database)
        .err()
        .expect("index is gone")
        .to_string();
    // Either caller can take the original error. The other gets the pinned path and the same message.
    let (original_path, repeated_path, reason) = match (&first, &second) {
        (StoreError::NoIndex { path }, StoreError::Unreadable { path: pinned, reason })
        | (StoreError::Unreadable { path: pinned, reason }, StoreError::NoIndex { path }) => {
            (path, pinned, reason)
        }
        _ => panic!("unexpected shared errors: {first:?}, {second:?}"),
    };
    assert_eq!(original_path, database);
    assert_eq!(repeated_path, database);
    assert_eq!(reason, &original);
}

#[test]
fn a_late_old_settlement_does_not_remove_a_new_pending_entry_for_the_same_root() {
    let _guard = measurement_test_lock();
    let project = Project::new("late-settlement");
    let root = &project.root;
    let database = project.db.path();
    let (parked, ready) = mpsc::channel();
    let (resume, resumed) = mpsc::channel::<()>();
    let resumed = Mutex::new(resumed);
    let entered = Arc::new(AtomicBool::new(false));
    let held = entered.clone();
    let hook: PhaseHook = Arc::new(move |phase, stop| {
        if phase == MeasurementPhase::Hashes {
            held.store(true, Ordering::Release);
            assert!(wait_until(|| stop.requested()));
        }
    });
    std::thread::scope(|scope| {
        let resume = resume;
        let old = scope.spawn(|| {
            let clock = || {
                if entered.swap(false, Ordering::AcqRel) {
                    parked.send(()).unwrap();
                    let _ = resumed.lock().unwrap().recv_timeout(LONG);
                }
                Instant::now()
            };
            let options = ChangesSinceIndexOptions {
                clock: &clock,
                timeout: LONG,
                ..Default::default()
            };
            let reader = Store::open_reader(database).unwrap();
            changes_since_index_with_phases(root, &reader, &options, hook)
        });
        // Shutdown clears the old key and joins its worker while the owner is still in its clock.
        ready.recv_timeout(LONG).unwrap();
        end_freshness_measurements();
        let mut new = project.hold(MeasurementPhase::Hashes, false);
        assert_eq!(waiters(root), 1);
        drop(resume);
        assert_eq!(old.join().unwrap().unwrap(), None);
        assert_eq!(
            waiters(root),
            1,
            "the new entry must survive the old owner's settlement"
        );
        new.release();
        assert_eq!(new.answer().unwrap(), Some(PendingChangeCounts::default()));
    });
}

mod slots;
