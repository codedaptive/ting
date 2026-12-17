#![cfg(any(debug_assertions, feature = "test-support"))]

mod workers;

use repo_state_freshness::measurement_test_support::*;
use repo_state_freshness::*;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant};
use store_handle::Store;
use store_kit::StoreError;
use workers::{wait_until, Project, LIMIT, LONG};

// A join drops its unused worker closure before waiting on the existing answer.
// The zero budget and panic clock ensure that only a join can succeed.
fn join(root: &std::path::Path, database: &std::path::Path, signal: mpsc::Sender<()>)
    -> Result<Option<PendingChangeCounts>, StoreError>
{
    let reader = Store::open_reader(database).unwrap();
    let options = ChangesSinceIndexOptions {
        timeout: Duration::ZERO,
        clock: &|| panic!("joiners inherit the owner's clock"),
        ..Default::default()
    };
    changes_since_index_with_phases(root, reader.path(), &options, Arc::new(move |_, _| {
        let _ = &signal;
        panic!("joiner started a second scan");
    }))
}

#[test]
fn rit_shared_measurement_store_error_reaches_every_caller() {
    let _guard = crate::MEASUREMENTS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let project = Project::new("shared-measurement-error");
    let root = &project.root;
    let database = project.db.path();
    let mut owner = project.hold(MeasurementPhase::Reader, false);
    let (first, second) = std::thread::scope(|scope| {
        // Open both callers' readers before removing the index. Only the worker will see it gone.
        let (signal, dropped) = mpsc::channel();
        let joiner = scope.spawn(move || join(root, database, signal));
        let joined = dropped.recv_timeout(LIMIT);
        let removed = std::fs::remove_file(database);
        owner.release();
        assert_eq!(joined, Err(mpsc::RecvTimeoutError::Disconnected));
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
    let _guard = crate::MEASUREMENTS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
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
            changes_since_index_with_phases(root, reader.path(), &options, hook)
        });
        // Shutdown clears the old key and joins its worker while the owner is still in its clock.
        ready.recv_timeout(LONG).unwrap();
        end_freshness_measurements();
        let mut new = project.hold(MeasurementPhase::Hashes, false);
        drop(resume);
        assert_eq!(old.join().unwrap().unwrap(), None);
        let (signal, dropped) = mpsc::channel();
        let joiner = scope.spawn(move || join(root, database, signal));
        let joined = dropped.recv_timeout(LIMIT);
        new.release();
        assert_eq!(joined, Err(mpsc::RecvTimeoutError::Disconnected));
        assert_eq!(joiner.join().unwrap().unwrap(), Some(PendingChangeCounts::default()));
        assert_eq!(new.answer().unwrap(), Some(PendingChangeCounts::default()));
    });
}

mod slots;

static MEASUREMENTS: std::sync::Mutex<()> = std::sync::Mutex::new(());
