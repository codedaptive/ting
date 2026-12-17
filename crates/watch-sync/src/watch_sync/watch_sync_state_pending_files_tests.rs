// codechi:test zit
use std::time::Instant;

use super::watch_sync_test_support::{changed, rescan, state};
use super::PendingFile;

fn file(path: &str, first: i64, last: i64, indexing: bool) -> PendingFile {
    PendingFile { path: path.into(), first_seen_ms: first, last_seen_ms: last, indexing }
}

#[test]
fn indexing_only_for_files_the_running_sync_covers_and_began_after() {
    let mut state = state();
    state.see("a.rs", 5);
    state.see("b.rs", 5);
    state.see("late.rs", 5);
    assert_eq!(state.pending_files()[0], file("a.rs", 5, 5, false), "waiting in the debounce");
    state.queue(&changed(&["a.rs", "late.rs"]));
    state.begin(Instant::now(), 10).unwrap();
    state.see("late.rs", 12);
    assert_eq!(state.pending_files(), [file("a.rs", 5, 5, true), file("b.rs", 5, 5, false), file("late.rs", 5, 12, false)]);
}

#[test]
fn a_full_sync_covers_every_file() {
    let mut state = state();
    state.see("b.rs", 5);
    state.queue(&rescan());
    state.begin(Instant::now(), 10).unwrap();
    assert_eq!(state.pending_files(), [file("b.rs", 5, 5, true)]);
}
