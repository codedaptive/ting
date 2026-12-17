// codechi:test zut
//! The memo build hook is per thread, stays set across runs, and None clears it.

use super::memo_build_hook::{run_memo_build_hook, set_memo_build_hook};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

#[test]
fn set_memo_build_hook_runs_on_its_own_thread_only_until_cleared() {
    let runs = Arc::new(AtomicUsize::new(0));
    let counter = Arc::clone(&runs);
    set_memo_build_hook(Some(Box::new(move || {
        counter.fetch_add(1, Ordering::SeqCst);
    })));
    let cases: [(&str, fn(), usize); 4] = [
        ("the setting thread runs it", run_memo_build_hook, 1),
        ("it stays set after a run", run_memo_build_hook, 2),
        (
            "another thread does not run it",
            || std::thread::spawn(run_memo_build_hook).join().unwrap(),
            2,
        ),
        (
            "None clears it",
            || {
                set_memo_build_hook(None);
                run_memo_build_hook();
            },
            2,
        ),
    ];
    for (case, step, expected) in cases {
        step();
        assert_eq!(runs.load(Ordering::SeqCst), expected, "{case}");
    }
}
