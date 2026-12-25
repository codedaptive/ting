// codechi:test rit
use super::{run_housekeeping_pass, HousekeepingTimer};
use ::server_core::projects::{open_fake_project, OpenProjects};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::time::Duration;

#[test]
fn zut_no_interval_starts_nothing() {
    let passes = Arc::new(AtomicUsize::new(0));
    let counted = passes.clone();
    let timer = HousekeepingTimer::start(None, Arc::new(move || {
        counted.fetch_add(1, Ordering::SeqCst);
    }));
    assert!(timer.is_none());
    assert_eq!(passes.load(Ordering::SeqCst), 0);
}

#[test]
fn zut_an_interval_runs_the_pass_again_and_again_until_stop() {
    let (sent, received) = mpsc::channel();
    let sent = Mutex::new(sent);
    let timer = HousekeepingTimer::start(Some(Duration::from_millis(1)), Arc::new(move || {
        let _ = sent.lock().unwrap().send(());
    }))
    .unwrap();
    received.recv().unwrap();
    received.recv().unwrap();
    timer.stop();
    assert!(timer.thread.lock().unwrap().is_none());
}

#[test]
fn zut_the_timer_runs_its_next_pass_after_a_pass_whose_hook_panicked() {
    let (sent, received) = mpsc::channel();
    let sent = Mutex::new(sent);
    let hooks = AtomicUsize::new(0);
    let projects = OpenProjects::new(open_fake_project(), None);
    let timer = HousekeepingTimer::start(Some(Duration::from_millis(1)), Arc::new(move || {
        run_housekeeping_pass(&projects, None, Some(&|| {
            if hooks.fetch_add(1, Ordering::SeqCst) == 0 {
                panic!("first after_pass fails");
            }
        }));
        let _ = sent.lock().unwrap().send(hooks.load(Ordering::SeqCst));
    }))
    .unwrap();
    assert_eq!(received.recv().unwrap(), 1);
    assert_eq!(received.recv().unwrap(), 2);
    timer.stop();
}
