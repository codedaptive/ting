use super::*;
use workers::HeldCall;

#[test]
fn timed_out_workers_keep_the_two_slots_until_they_exit() {
    let _guard = crate::MEASUREMENTS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let a = Project::new("timeout-a");
    let b = Project::new("timeout-b");
    let c = Project::new("timeout-c");
    let mut first = a.hold(MeasurementPhase::Hashes, true);
    let mut second = b.hold(MeasurementPhase::Hashes, true);
    assert_eq!(first.answer().unwrap(), None);
    assert_eq!(second.answer().unwrap(), None);
    let third = || changes_since_index(&c.root, c.db.path(), &Default::default()).unwrap();
    assert_eq!(third(), None, "a third worker cannot start");
    first.release();
    second.release();
    assert!(wait_until(|| third() == Some(PendingChangeCounts::default())));
    assert_eq!(third(), Some(PendingChangeCounts::default()));
}

/// On unwind, release every artificial block before joining shutdown.
struct Shutdown {
    done: mpsc::Receiver<()>,
    thread: Option<std::thread::JoinHandle<()>>,
    releases: Vec<mpsc::Sender<()>>,
}

impl Drop for Shutdown {
    fn drop(&mut self) {
        for release in &self.releases {
            let _ = release.send(());
        }
        if let Some(thread) = self.thread.take() {
            thread.join().unwrap();
        }
    }
}

fn shutdown_in_background(held: &[&HeldCall]) -> Shutdown {
    let (done_tx, done) = mpsc::channel();
    let releases = held.iter().map(|call| call.release.clone()).collect();
    let thread = std::thread::spawn(move || {
        end_freshness_measurements();
        let _ = done_tx.send(());
    });
    Shutdown {
        done,
        thread: Some(thread),
        releases,
    }
}

#[test]
fn rit_ending_stops_an_abandoned_worker_and_frees_both_slots_for_later_work() {
    let _guard = crate::MEASUREMENTS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let a = Project::new("shutdown-a");
    let b = Project::new("shutdown-b");
    let c = Project::new("shutdown-c");
    std::fs::write(a.root.join("e.rs"), "pub fn e() {}\n").unwrap();
    let mut abandoned = a.hold(MeasurementPhase::Hashes, true);
    assert_eq!(abandoned.answer().unwrap(), None);
    let mut waiting = b.hold(MeasurementPhase::Hashes, false);
    let shutdown = shutdown_in_background(&[&abandoned, &waiting]);
    assert!(
        wait_until(|| abandoned.stopped.load(Ordering::SeqCst) && waiting.stopped.load(Ordering::SeqCst)),
        "all workers receive stop before any join can finish"
    );
    assert!(matches!(
        shutdown.done.recv_timeout(Duration::from_millis(200)),
        Err(mpsc::RecvTimeoutError::Timeout)
    ));
    abandoned.release();
    waiting.release();
    shutdown
        .done
        .recv_timeout(LIMIT)
        .expect("shutdown joins both workers");
    assert_eq!(waiting.answer().unwrap(), None);

    let mut again = a.hold(MeasurementPhase::Hashes, false);
    let mut second = b.hold(MeasurementPhase::Hashes, false);
    assert_eq!(
        changes_since_index(&c.root, c.db.path(), &Default::default()).unwrap(),
        None
    );
    again.release();
    second.release();
    assert_eq!(again.answer().unwrap().unwrap().added, 1);
    assert_eq!(second.answer().unwrap(), Some(PendingChangeCounts::default()));
}
