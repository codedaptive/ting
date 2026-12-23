// codechi:test zit
use std::sync::Mutex;
use std::thread;
use std::time::{Duration, Instant};

use super::indexed_repo::fixture_slot::Slots;

const BOUND: Duration = Duration::from_secs(30);

fn within_bound(what: &str, done: impl Fn() -> bool) {
    let deadline = Instant::now() + BOUND;
    while !done() {
        assert!(Instant::now() < deadline, "{what} did not happen within {BOUND:?}");
        thread::yield_now();
    }
}

#[test]
fn zit_fixture_slots_reenter_wait_and_release_across_threads() {
    let slots: &'static Slots = Box::leak(Box::new(Slots::new(1)));
    let events: &'static Mutex<Vec<&str>> = Box::leak(Box::new(Mutex::new(Vec::new())));
    let first = slots.hold();
    let nested = slots.hold();
    drop(nested);
    let waiter = thread::spawn(|| {
        let _held = slots.hold();
        events.lock().unwrap().push("b-held");
    });
    within_bound("the second thread waiting", || {
        assert!(!waiter.is_finished());
        slots.waiting() == 1
    });
    events.lock().unwrap().push("a-released");
    drop(first);
    within_bound("the waiter taking the freed slot", || waiter.is_finished());
    waiter.join().unwrap();
    assert_eq!(*events.lock().unwrap(), ["a-released", "b-held"]);

    let transferred = slots.hold();
    thread::spawn(move || drop(transferred)).join().unwrap();
    let third = thread::spawn(|| {
        let _held = slots.hold();
        events.lock().unwrap().push("third-held");
    });
    within_bound("a slot released on another thread freeing it", || third.is_finished());
    third.join().unwrap();
    assert_eq!(*events.lock().unwrap(), ["a-released", "b-held", "third-held"]);
}
