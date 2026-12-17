// codechi:test zit
use super::HousekeepingTimer;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;

fn started(every: Duration) -> (HousekeepingTimer, Arc<AtomicUsize>) {
    let passes = Arc::new(AtomicUsize::new(0));
    let counted = passes.clone();
    let timer = HousekeepingTimer::start(Some(every), Arc::new(move || {
        counted.fetch_add(1, Ordering::SeqCst);
    }));
    (timer.unwrap(), passes)
}

#[test]
fn zut_stop_ends_the_thread_waiting_for_a_long_interval_without_a_pass() {
    let (timer, passes) = started(Duration::from_secs(3600));
    timer.stop();
    assert!(timer.thread.lock().unwrap().is_none());
    assert_eq!(passes.load(Ordering::SeqCst), 0);
}

#[test]
fn zut_stop_waits_out_an_interval_too_long_for_the_clock() {
    let (timer, passes) = started(Duration::MAX);
    timer.stop();
    timer.stop();
    assert!(timer.thread.lock().unwrap().is_none());
    assert_eq!(passes.load(Ordering::SeqCst), 0);
}
