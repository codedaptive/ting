// codechi:test zut
use std::sync::atomic::{AtomicUsize, Ordering};

use super::run_extraction_pool;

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
