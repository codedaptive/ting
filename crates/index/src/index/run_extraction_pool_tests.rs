// codechi:test zut
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::Duration;

use super::run_extraction_pool;

#[test]
fn the_sink_gets_every_result_in_item_order_whatever_finishes_first() {
    let mut seen = Vec::new();
    let taken = run_extraction_pool(
        40,
        4,
        8,
        |i| {
            // Early items are the slow ones, so later ones finish first.
            std::thread::sleep(Duration::from_millis(if i % 7 == 0 { 3 } else { 0 }));
            i * 10
        },
        |i, value| {
            seen.push((i, value));
            true
        },
    );
    assert_eq!(taken, 40);
    assert_eq!(seen, (0..40).map(|i| (i, i * 10)).collect::<Vec<_>>());
}

#[test]
fn no_more_than_the_window_is_ever_held_ahead_of_the_sink() {
    let started = AtomicUsize::new(0);
    let max_ahead = Mutex::new(0usize);
    let delivered = AtomicUsize::new(0);
    run_extraction_pool(
        60,
        6,
        3,
        |i| {
            let ahead = i + 1 - delivered.load(Ordering::SeqCst);
            let mut max = max_ahead.lock().unwrap();
            *max = (*max).max(ahead);
            started.fetch_add(1, Ordering::SeqCst);
            i
        },
        |i, _| {
            std::thread::sleep(Duration::from_micros(200));
            delivered.store(i + 1, Ordering::SeqCst);
            true
        },
    );
    assert_eq!(started.load(Ordering::SeqCst), 60);
    // The window of 3 waiting, plus the one the sink holds while this counter has not caught up with it yet.
    assert!(
        *max_ahead.lock().unwrap() <= 3 + 1,
        "ahead: {}",
        max_ahead.lock().unwrap()
    );
}

#[test]
fn a_sink_that_says_stop_ends_the_pool_early() {
    let started = AtomicUsize::new(0);
    let taken = run_extraction_pool(
        1_000,
        4,
        4,
        |i| {
            started.fetch_add(1, Ordering::SeqCst);
            i
        },
        |i, _| i < 9,
    );
    assert_eq!(taken, 10);
    assert!(
        started.load(Ordering::SeqCst) <= 10 + 4,
        "started {}",
        started.load(Ordering::SeqCst)
    );
}

#[test]
fn nothing_to_do_and_one_thread_both_work() {
    assert_eq!(run_extraction_pool(0, 4, 4, |i| i, |_, _| true), 0);
    let mut seen = Vec::new();
    run_extraction_pool(
        5,
        1,
        1,
        |i| i,
        |i, _| {
            seen.push(i);
            true
        },
    );
    assert_eq!(seen, vec![0, 1, 2, 3, 4]);
}

#[test]
fn a_panic_in_the_work_is_raised_again_instead_of_hanging() {
    let outcome = std::panic::catch_unwind(|| {
        run_extraction_pool(20, 3, 4, |i| if i == 5 { panic!("item 5") } else { i }, |_, _| true)
    });
    assert!(outcome.is_err());
}
