use std::time::{Duration, Instant};
use watch_sync_errors::WatchSyncError;
use watch_sync_schedule::WatchSyncState;
use watcher_bursts::ChangeSet;

#[test]
fn split_bursts_count_distinct_paths_across_all_lists() {
    let now = Instant::now();
    for count in [500, 501] {
        let mut state = WatchSyncState::new(Duration::from_millis(10));
        let paths: Vec<_> = (0..count).map(|i| format!("src/{i:03}.rs")).collect();
        for path in &paths {
            state.see(path, 1);
        }
        state.queue(&ChangeSet { added: paths[..300].to_vec(), ..Default::default() });
        state.queue(&ChangeSet {
            changed: paths[200..400].to_vec(),
            removed: paths[350..].to_vec(),
            ..Default::default()
        });
        let expected = if count == 500 {
            ChangeSet { changed: paths, ..Default::default() }
        } else {
            ChangeSet { full_rescan: true, ..Default::default() }
        };
        assert_eq!(state.begin(now, 1), Some(expected));
        assert_eq!(state.pending_files().len(), count);
        state.finish(None, now);
        assert!(state.pending_files().is_empty());
        assert!(state.begin(now, 2).is_none());
    }
}

#[test]
fn held_writer_retains_a_growing_scope_until_recovery() {
    let mut now = Instant::now();
    let mut state = WatchSyncState::new(Duration::from_millis(10));
    let held = WatchSyncError::LockUnavailable("held".into());
    let mut expected = ChangeSet::default();
    for attempt in 0..6 {
        let path = format!("{attempt}.rs");
        state.see(&path, attempt);
        expected.changed.push(path.clone());
        state.queue(&ChangeSet { added: vec![path], ..Default::default() });
        assert_eq!(state.begin(now, attempt).as_ref(), Some(&expected));
        let reason = state.finish(Some(&held), now);
        if attempt < 5 {
            assert_eq!(reason, None);
            now = state.next_deadline().unwrap();
        } else {
            assert!(reason.unwrap().contains("file lock held by another process past the retry budget"));
        }
    }
    assert!(state.is_stopped() && state.pending_files().is_empty());
    assert!(state.rearm(now));
    state.rearmed();
    assert!(state.degraded_reason().is_some());
    assert_eq!(state.begin(now, 6), Some(ChangeSet { full_rescan: true, ..Default::default() }));
    state.finish(None, now);
    assert!(state.degraded_reason().is_none());
    let next = ChangeSet { changed: vec!["after.rs".into()], ..Default::default() };
    state.queue(&next);
    assert_eq!(state.begin(now, 7), Some(next));
}
