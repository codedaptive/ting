// codechi:test rit
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use notify::event::{AccessKind, AccessMode, CreateKind, Flag, ModifyKind};
use notify::{Event, EventKind};

use super::degrade_reasons::exhaustion_reason;
use super::watcher_test_support::{event, os_error, state_for};
use ::repo_state::git::temp_dir;

#[test]
fn a_create_event_records_each_path_as_created() {
    let root = temp_dir("event-create");
    let (mut state, _) = state_for(&root, Duration::from_millis(500));
    state.handle_event(event(EventKind::Create(CreateKind::File), &[root.join("a.rs"), root.join("b.rs")]), Instant::now());
    assert_eq!(state.pending.paths.get("a.rs"), Some(&true));
    assert_eq!(state.pending.paths.get("b.rs"), Some(&true));
    state.handle_event(event(EventKind::Modify(ModifyKind::Any), &[root.join("c.rs")]), Instant::now());
    assert_eq!(state.pending.paths.get("c.rs"), Some(&false));
    assert!(!state.pending.full_rescan);
}

#[test]
fn reads_are_not_changes_but_a_close_after_writing_is() {
    let root = temp_dir("event-access");
    let (mut state, _) = state_for(&root, Duration::from_millis(500));
    state.handle_event(event(EventKind::Access(AccessKind::Read), &[root.join("a.rs")]), Instant::now());
    state.handle_event(event(EventKind::Access(AccessKind::Close(AccessMode::Read)), &[root.join("a.rs")]), Instant::now());
    assert!(state.pending.paths.is_empty());
    state.handle_event(event(EventKind::Access(AccessKind::Close(AccessMode::Write)), &[root.join("a.rs")]), Instant::now());
    assert!(state.pending.paths.contains_key("a.rs"));
}

#[test]
fn an_os_overflow_asks_for_a_tree_refresh_and_a_rescan() {
    let root = temp_dir("event-overflow");
    let (mut state, _) = state_for(&root, Duration::from_millis(500));
    let overflow = Event::new(EventKind::Other).set_flag(Flag::Rescan);
    state.handle_event(Ok(overflow), Instant::now());
    assert!(state.pending.full_rescan);
    assert!(state.tree_refresh_at.is_some());
    assert!(state.flush_at.is_some());
}

#[cfg(unix)]
#[test]
fn exhaustion_at_run_time_degrades_once() {
    let root = temp_dir("event-exhausted");
    let (mut state, _) = state_for(&root, Duration::from_millis(500));
    let calls = Arc::new(AtomicUsize::new(0));
    let counter = calls.clone();
    state.on_degraded = Some(Arc::new(move |reason: &str| {
        assert_eq!(reason, exhaustion_reason());
        counter.fetch_add(1, Ordering::SeqCst);
    }));
    state.handle_event(Err(os_error(24)), Instant::now());
    state.handle_event(Err(os_error(24)), Instant::now());
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    assert!(state.stopped);
    assert_eq!(state.shared.degraded.lock().unwrap().clone(), Some(exhaustion_reason()));
}

#[test]
fn the_inotify_limit_warns_without_degrading_and_another_error_closes_its_watch() {
    let root = temp_dir("event-limit");
    let (mut state, _) = state_for(&root, Duration::from_millis(500));
    state.watched.insert(root.join("full"), root.join("full"));
    let limit = notify::Error::new(notify::ErrorKind::MaxFilesWatch).add_path(root.join("full"));
    state.handle_event(Err(limit), Instant::now());
    assert!(state.inotify_limit_warned);
    assert!(!state.stopped);
    assert!(!state.watched.contains_key(&root.join("full")), "the failing watch is closed too");
    state.watched.insert(root.join("sub"), root.join("sub"));
    state.handle_event(Err(notify::Error::generic("gone").add_path(root.join("sub"))), Instant::now());
    assert!(!state.watched.contains_key(&root.join("sub")));
    assert!(state.shared.degraded.lock().unwrap().is_none());
}
