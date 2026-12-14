//! Hold a live change count at discovery to observe shutdown on both sides of worker exit.

use repo_state_freshness::measurement_test_support::{changes_since_index_with_phases, MeasurementPhase};
use repo_state_freshness::{changes_since_index, end_freshness_measurements, ChangesSinceIndexOptions};
use shared::test_repo::TempDir;
use std::sync::{mpsc, Arc, Mutex};
use std::time::Duration;
use store::Store;

const LIMIT: Duration = Duration::from_secs(10);

/// Check that shutdown settles the caller as unknown, waits for the worker to exit,
/// then lets a new measurement start.
pub fn shutdown_settles_measurement(shutdown: impl FnOnce() + Send + 'static) {
    end_freshness_measurements();
    let tmp = TempDir::new("held-measurement");
    let root = tmp.join("project");
    std::fs::create_dir_all(&root).unwrap();
    let db = Store::open_writer(&tmp.join("index.db")).unwrap();
    let reader = Store::open_reader(db.path()).unwrap();
    let (entered, ready) = mpsc::channel();
    let (release, wait) = mpsc::channel();
    let wait = Mutex::new(wait);
    let (answer, result) = mpsc::channel();
    let project = root.clone();
    let caller = std::thread::spawn(move || {
        let options = ChangesSinceIndexOptions { timeout: Duration::from_secs(60), ..Default::default() };
        let counts = changes_since_index_with_phases(
            &project,
            reader.path(),
            &options,
            Arc::new(move |phase, _| {
                if phase == MeasurementPhase::Discovery {
                    entered.send(()).unwrap();
                    wait.lock().unwrap().recv_timeout(LIMIT).unwrap();
                }
            }),
        );
        answer.send(counts).unwrap();
    });
    ready.recv_timeout(LIMIT).expect("measurement did not reach discovery");
    let (finished, done) = mpsc::channel();
    let stopper = std::thread::spawn(move || {
        shutdown();
        finished.send(()).unwrap();
    });
    assert_eq!(result.recv_timeout(LIMIT).unwrap().unwrap(), None);
    caller.join().unwrap();
    assert_eq!(done.recv_timeout(Duration::from_millis(200)), Err(mpsc::RecvTimeoutError::Timeout));
    release.send(()).unwrap();
    done.recv_timeout(LIMIT).expect("shutdown did not finish after worker release");
    stopper.join().unwrap();
    let next = changes_since_index(&root, db.path(), &ChangesSinceIndexOptions::default()).unwrap();
    assert!(next.is_some(), "shutdown left the measurement registry closed");
}
