// codechi:test rit
use std::time::{Duration, Instant};

use super::degrade_reasons::root_gone_reason;
use super::watcher_test_support::state_for;
use super::ChangeSet;
use ::repo_state::git::temp_dir;

const MS: fn(u64) -> Duration = Duration::from_millis;

#[test]
fn a_burst_is_emitted_once_after_it_goes_quiet() {
    let root = temp_dir("tick-burst");
    for f in ["a.rs", "b.rs", "c.rs"] {
        std::fs::write(root.join(f), "").unwrap();
    }
    let (mut state, emitted) = state_for(&root, MS(1000));
    let t0 = Instant::now();
    state.handle_change("a.rs", true, t0);
    state.handle_change("b.rs", false, t0 + MS(200));
    state.handle_change("c.rs", false, t0 + MS(250));
    state.tick(t0 + MS(600));
    assert!(emitted.lock().unwrap().is_empty(), "three paths keep the full window, re-armed by the last event");
    state.tick(t0 + MS(1250));
    let sets = emitted.lock().unwrap().clone();
    let expected = ChangeSet { added: vec!["a.rs".into()], changed: vec!["b.rs".into(), "c.rs".into()], ..ChangeSet::default() };
    assert_eq!(sets, vec![expected]);
    state.tick(t0 + MS(5000));
    assert_eq!(emitted.lock().unwrap().len(), 1);
}

#[test]
fn a_git_operation_holds_the_burst_until_its_lock_is_gone() {
    let root = temp_dir("tick-git");
    std::fs::create_dir(root.join(".git")).unwrap();
    std::fs::write(root.join(".git/index.lock"), "").unwrap();
    std::fs::write(root.join("a.rs"), "").unwrap();
    let (mut state, emitted) = state_for(&root, MS(500));
    let t0 = Instant::now();
    state.handle_change("a.rs", false, t0);
    state.tick(t0 + MS(300));
    state.tick(t0 + MS(800));
    assert!(emitted.lock().unwrap().is_empty());
    assert_eq!(state.flush_at, Some(t0 + MS(1300)));
    std::fs::remove_file(root.join(".git/index.lock")).unwrap();
    state.tick(t0 + MS(1300));
    assert_eq!(emitted.lock().unwrap().len(), 1);
    assert_eq!(state.quiet_since, None);
}

#[test]
fn a_head_lock_holds_the_burst_until_removed() {
    let root = temp_dir("tick-head-lock");
    std::fs::create_dir(root.join(".git")).unwrap();
    std::fs::write(root.join(".git/HEAD.lock"), "").unwrap();
    std::fs::write(root.join("a.rs"), "").unwrap();
    let (mut state, emitted) = state_for(&root, MS(500));
    let t0 = Instant::now();
    state.handle_change("a.rs", false, t0);
    state.tick(t0 + MS(300));
    assert!(emitted.lock().unwrap().is_empty());
    assert_eq!(state.flush_at, Some(t0 + MS(800)));
    std::fs::remove_file(root.join(".git/HEAD.lock")).unwrap();
    state.tick(t0 + MS(800));
    assert_eq!(emitted.lock().unwrap().clone(), vec![ChangeSet { changed: vec!["a.rs".into()], ..ChangeSet::default() }]);
    assert_eq!(state.flush_at, None);
    state.tick(t0 + MS(1300));
    assert_eq!(emitted.lock().unwrap().len(), 1);
}

#[test]
fn a_gitdir_target_on_the_next_line_holds_the_burst() {
    let root = temp_dir("tick-gitdir-next-line");
    let target = root.join("git-target");
    std::fs::create_dir(&target).unwrap();
    std::fs::write(target.join("index.lock"), "").unwrap();
    std::fs::write(root.join(".git"), format!("gitdir:\n{}\n", target.display())).unwrap();
    std::fs::write(root.join("a.rs"), "").unwrap();
    let (mut state, emitted) = state_for(&root, MS(500));
    let t0 = Instant::now();
    state.handle_change("a.rs", false, t0);
    state.tick(t0 + MS(300));
    assert!(emitted.lock().unwrap().is_empty());
    assert_eq!(state.flush_at, Some(t0 + MS(800)));
}

#[test]
fn an_empty_gitdir_pointer_does_not_hold_a_root_lock() {
    let root = temp_dir("tick-empty-gitdir");
    std::fs::write(root.join(".git"), "gitdir:   \n").unwrap();
    std::fs::write(root.join("index.lock"), "").unwrap();
    std::fs::write(root.join("a.rs"), "").unwrap();
    let (mut state, emitted) = state_for(&root, MS(500));
    let t0 = Instant::now();
    state.handle_change("a.rs", false, t0);
    state.tick(t0 + MS(300));
    assert_eq!(emitted.lock().unwrap().clone(), vec![ChangeSet { changed: vec!["a.rs".into()], ..ChangeSet::default() }]);
    assert_eq!(state.flush_at, None);
}

#[test]
fn a_lock_left_behind_holds_the_burst_at_most_a_minute() {
    let root = temp_dir("tick-stale-lock");
    std::fs::create_dir(root.join(".git")).unwrap();
    std::fs::write(root.join(".git/index.lock"), "").unwrap();
    let (mut state, emitted) = state_for(&root, MS(500));
    let t0 = Instant::now();
    state.handle_change("a.rs", false, t0);
    state.tick(t0 + MS(300));
    state.tick(t0 + MS(30_000));
    assert!(emitted.lock().unwrap().is_empty());
    state.flush_at = Some(t0 + MS(60_300));
    state.tick(t0 + MS(60_300));
    assert_eq!(emitted.lock().unwrap().len(), 1, "a crashed git's lock does not hold changes forever");
    // A later burst under the same leftover lock is not held another minute.
    state.handle_change("b.rs", false, t0 + MS(61_000));
    state.tick(t0 + MS(61_300));
    assert_eq!(emitted.lock().unwrap().len(), 2);
    // Once an emission finds no lock, the next git operation gets a full hold again.
    std::fs::remove_file(root.join(".git/index.lock")).unwrap();
    state.handle_change("c.rs", false, t0 + MS(62_000));
    state.tick(t0 + MS(62_300));
    assert_eq!((emitted.lock().unwrap().len(), state.quiet_since), (3, None));
    std::fs::write(root.join(".git/index.lock"), "").unwrap();
    state.handle_change("d.rs", false, t0 + MS(63_000));
    state.tick(t0 + MS(63_300));
    assert_eq!(emitted.lock().unwrap().len(), 3, "held for the new operation");
}

#[test]
fn a_due_tree_refresh_asks_for_a_rescan() {
    let root = temp_dir("tick-tree");
    let (mut state, emitted) = state_for(&root, MS(500));
    let t0 = Instant::now();
    state.schedule_tree_refresh(t0);
    state.tick(t0 + MS(60));
    assert!(state.pending.full_rescan);
    state.tick(t0 + MS(500));
    assert_eq!(emitted.lock().unwrap().clone(), vec![ChangeSet { full_rescan: true, ..ChangeSet::default() }]);
}

#[test]
fn the_root_gone_degrades_and_a_relinked_folder_is_closed() {
    let base = temp_dir("tick-gone");
    let root = base.join("root");
    std::fs::create_dir_all(root.join("dir")).unwrap();
    let root = std::fs::canonicalize(&root).unwrap();
    let (mut state, _) = state_for(&root, MS(500));
    let t0 = Instant::now();
    state.watched.insert(root.join("dir"), base.join("old-target"));
    state.arm_gone_check(&root.join("dir"), t0);
    state.tick(t0 + MS(250));
    assert!(!state.watched.contains_key(&root.join("dir")));
    assert!(state.tree_refresh_at.is_some());
    state.arm_gone_check(&root, t0);
    std::fs::remove_dir_all(&root).unwrap();
    state.tick(t0 + MS(250));
    assert_eq!(state.shared.degraded.lock().unwrap().clone(), Some(root_gone_reason()));
    assert!(state.stopped);
}
