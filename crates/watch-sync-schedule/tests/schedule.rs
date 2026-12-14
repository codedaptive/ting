use std::time::{Duration, Instant};
use watch_sync_errors::WatchSyncError;
use watch_sync_schedule::{WatchSyncState, PendingFile, retry_delay};
use watcher_bursts::ChangeSet;

const BASE: Duration = Duration::from_millis(100);

fn state() -> WatchSyncState { WatchSyncState::new(BASE) }

/// A change set naming `paths` as changed.
fn changed(paths: &[&str]) -> ChangeSet {
    ChangeSet { changed: paths.iter().map(|p| p.to_string()).collect(), ..ChangeSet::default() }
}

/// A change set asking for a rescan.
fn rescan() -> ChangeSet {
    ChangeSet { full_rescan: true, ..ChangeSet::default() }
}


fn locked() -> WatchSyncError { WatchSyncError::LockUnavailable("held".into()) }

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
    state.finish(None, Instant::now());
    assert_eq!(state.pending_files(), [file("b.rs", 5, 5, false), file("late.rs", 5, 12, false)]);
}

#[test]
fn a_full_sync_covers_every_file() {
    let mut state = state();
    state.see("b.rs", 5);
    state.queue(&rescan());
    state.begin(Instant::now(), 10).unwrap();
    assert_eq!(state.pending_files(), [file("b.rs", 5, 5, true)]);
    state.see("a.rs", 11);
    state.finish(None, Instant::now());
    assert_eq!(state.pending_files(), [file("a.rs", 11, 11, false)]);
}

#[test]
fn one_run_at_a_time_and_new_edits_widen_the_retry_without_waiting() {
    let mut state = state();
    let now = Instant::now();
    assert_eq!(state.begin(now, 0), None);
    state.queue(&changed(&["b.rs"]));
    state.begin(now, 1).unwrap();
    state.queue(&changed(&["a.rs"]));
    assert_eq!(state.begin(now, 2), None);
    state.finish(Some(&locked()), now);
    assert_eq!(state.begin(now, 3), None);
    state.queue(&changed(&["c.rs"]));
    assert_eq!(state.next_deadline(), None);
    assert_eq!(state.begin(now, 4), Some(changed(&["a.rs","b.rs","c.rs"])));
}

#[test]
fn a_failed_rescan_still_covers_the_whole_queue() {
    let mut state = state();
    let now = Instant::now();
    state.queue(&changed(&["a.rs"]));
    state.queue(&rescan());
    assert_eq!(state.begin(now, 1), Some(rescan()));
    state.finish(Some(&WatchSyncError::Failed("broken".into())), now);
    assert_eq!(state.begin(now + BASE, 2), Some(rescan()));
    state.finish(None, now + BASE);
    assert_eq!(state.begin(now + BASE, 3), None);
}

#[test]
fn each_lock_retry_holds_the_paths_until_its_deadline_then_degrades_once() {
    let mut state = state();
    let mut now = Instant::now();
    state.see("a.rs", 1);
    state.queue(&changed(&["a.rs"]));
    for n in 0..5 {
        assert_eq!(state.begin(now, 2), Some(changed(&["a.rs"])));
        assert_eq!(state.finish(Some(&locked()), now), None);
        now += BASE * (1 << n);
        assert_eq!(state.next_deadline(), Some(now));
        assert_eq!(state.begin(now - Duration::from_millis(1), 2), None);
        assert_eq!(state.pending_files(), [file("a.rs", 1, 1, false)]);
    }
    state.begin(now, 3).unwrap();
    let reason = state.finish(Some(&locked()), now).unwrap();
    assert!(reason.contains(&format!("Run `{} sync` once the other writer finishes", shared::PROGRAM_NAME)));
    assert!(state.is_stopped() && state.next_deadline().is_none());
    state.see("b.rs", 4);
    state.queue(&changed(&["b.rs"]));
    assert!(state.pending_files().is_empty() && state.begin(now, 5).is_none());
    assert!(state.rearm(now));
    assert!(!state.rearm(now + Duration::from_millis(29999)));
    assert!(state.rearm(now + Duration::from_secs(30)));
    state.rearmed();
    assert_eq!(state.begin(now, 6), Some(rescan()));
    state.queue(&rescan());
    state.finish(None, now);
    assert!(state.is_recovering() && state.degraded_reason() == Some(reason.as_str()));
    assert_eq!(state.begin(now, 7), Some(rescan()));
    state.finish(None, now);
    assert!(!state.is_recovering() && state.degraded_reason().is_none());
}

#[test]
fn failures_reset_contention_and_a_commit_resets_both_streaks() {
    let mut state = state();
    let mut now = Instant::now();
    let failed = WatchSyncError::Failed("io".into());
    for (error, factor) in [(locked(),1), (locked(),2), (failed.clone(),1), (failed.clone(),2), (locked(),2)] {
        state.queue(&changed(&["a.rs"]));
        state.begin(now, 1).unwrap();
        state.finish(Some(&error), now);
        now += BASE * factor;
        assert_eq!(state.next_deadline(), Some(now));
    }
    state.begin(now, 2).unwrap();
    state.finish(None, now);
    state.queue(&changed(&["b.rs"]));
    state.begin(now, 3).unwrap();
    state.finish(Some(&locked()), now);
    assert_eq!(state.next_deadline(), Some(now + BASE));
    assert_eq!(retry_delay(Duration::from_secs(2), 6), Duration::from_secs(30));
    assert_eq!(retry_delay(BASE, u32::MAX), Duration::from_secs(30));
}
