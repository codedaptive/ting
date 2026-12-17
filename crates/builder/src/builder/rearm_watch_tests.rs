// codechi:test rit
use super::rearm_watch;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use ::repo_state::git::test_dir::TestDir;

use super::test_service::TestService;
use super::builder_test_support::{fast_watch, fast_watch_with_rearm_clock, indexed_repo, service_with, write, OtherProcess, Recorded, HANG};
use super::caught_up::caught_up;
use super::ensure_root::ensure_root;
use super::hold_result::HoldResult;
use super::hold_root::hold_root;
use super::root_key::root_key;
use ::watcher::ChangeSet;
use super::{BuilderFreshness, BuilderPush, BuilderServiceOptions, BuilderToServer, EnsureOutcome};
use ::host_lock::writer::WRITER_LOCK_FILE;
use super::builder_test_support::default_key;

/// The freshness states pushed after the first `from` messages.
fn states_after(sent: &[BuilderToServer], from: usize) -> Vec<BuilderFreshness> {
    sent.iter()
        .skip(from)
        .filter_map(|message| match message {
            BuilderToServer::Push(BuilderPush::Freshness { state, .. }) => Some(state.clone()),
            _ => None,
        })
        .collect()
}

/// Moves `path`'s mtime one hour past its current one: the edits here keep the file's size (`a2` to `a3`), so only
/// the mtime keeps a rewrite in the same millisecond as the recorded one from passing as unchanged unread.
fn later(path: &Path) {
    let modified = std::fs::metadata(path).unwrap().modified().unwrap();
    let file = std::fs::File::options().write(true).open(path).unwrap();
    let times = std::fs::FileTimes::new().set_modified(modified + std::time::Duration::from_secs(3_600));
    file.set_times(times).unwrap();
}

fn parked_by_contention(state: &BuilderFreshness) -> bool {
    state.degraded_reason.as_deref().is_some_and(|reason| reason.contains("auto-sync disabled"))
}

/// Parks the held root's real driver by lock contention, feeding its change set directly so this tests retries
/// and re-arm rather than OS event delivery. The edit stays on disk for catch-up; the other writer is gone on return.
fn park(service: &TestService, recorded: &Recorded, root: &Path, body: &str) {
    assert_eq!(hold_root(&service.shared, root, None), HoldResult::Held, "the root is held before contention");
    assert!(service.freshness(root).unwrap().watching, "the held root is watching before contention");
    let watch = service.shared.lock().holds.get(&default_key(&root_key(root))).and_then(|hold| hold.watch.clone()).expect("the held root has a watcher");
    let from = recorded.sent.all().len();
    let other = OtherProcess::start();
    other.holds(root, WRITER_LOCK_FILE);
    write(root, "src/a.rs", body);
    later(&root.join("src/a.rs"));
    watch.push_changes(ChangeSet { changed: vec!["src/a.rs".into()], ..ChangeSet::default() });
    let parked = recorded.sent.wait_for_within(HANG, |sent| states_after(sent, from).iter().any(parked_by_contention));
    assert!(parked, "the contention parks the watcher");
}

/// A held root whose watcher is parked by contention.
fn parked(name: &str, edit: impl FnOnce(&mut BuilderServiceOptions)) -> (TestDir, TestService, Recorded) {
    let root = indexed_repo(&format!("{name}-repo"));
    let (service, recorded) = service_with(name, edit);
    hold_root(&service.shared, &root, None);
    caught_up(&service.shared, &root.to_string_lossy(), None);
    park(&service, &recorded, &root, "pub fn a() {}\npub fn a2() {}\n");
    (root, service, recorded)
}

fn rearms(recorded: &Recorded, root: &Path) -> usize {
    let line = format!("Re-armed file watcher for {}; full catch-up pending.", root.to_string_lossy());
    recorded.logs.all().iter().filter(|l| **l == line).count()
}

mod integration {
    use super::*;

    #[test]
    fn rit_an_ensure_rearms_a_parked_watcher_and_one_parked_again_within_the_cooldown_is_not_rearmed() {
        // slow: contention retries and catch-up commits run through the real builder queue.
        let clock = Arc::new(Mutex::new(Instant::now()));
        let held_clock = clock.clone();
        let (root, service, recorded) = parked("rearm-ensure", |options| {
            fast_watch_with_rearm_clock(options, Arc::new(move || *held_clock.lock().unwrap()));
        });
        let key = root.to_string_lossy().into_owned();
        let from = recorded.sent.all().len();
        assert_eq!(ensure_root(&service.shared, &key, None), EnsureOutcome::Ready { root: key.clone() });
        assert_eq!(rearms(&recorded, &root), 1);
        assert!(service.freshness(&root).unwrap().watching, "watching again");
        // The catch-up clears the reason; the held clock keeps the second park within the cooldown regardless of load.
        let cleared = |sent: &[BuilderToServer]| states_after(sent, from).iter().any(|s| s.watching && s.degraded_reason.is_none());
        assert!(recorded.sent.wait_for_within(HANG, cleared), "the catch-up after the re-arm commits");
        park(&service, &recorded, &root, "pub fn a() {}\npub fn a3() {}\n");
        assert_eq!(ensure_root(&service.shared, &key, None), EnsureOutcome::Ready { root: key.clone() });
        assert_eq!(rearms(&recorded, &root), 1, "the watcher's cooldown holds the second re-arm");
        assert!(!service.freshness(&root).unwrap().watching, "still parked");

        // watch-sync's private LOCK_REARM_COOLDOWN is 30 s; advance past it without a wall-clock wait.
        *clock.lock().unwrap() += Duration::from_secs(31);
        assert_eq!(ensure_root(&service.shared, &key, None), EnsureOutcome::Ready { root: key.clone() });
        assert_eq!(rearms(&recorded, &root), 2, "the elapsed cooldown permits another re-arm");
        assert!(service.freshness(&root).unwrap().watching, "watching after the cooldown");
    }

    #[test]
    fn rit_a_caught_up_rearms_a_parked_watcher() {
        // slow: real contention retries park the watcher before catch-up re-arms it.
        let (root, service, recorded) = parked("rearm-caught-up", fast_watch);
        caught_up(&service.shared, &root.to_string_lossy(), None);
        assert_eq!(rearms(&recorded, &root), 1);
        assert!(service.freshness(&root).unwrap().watching);
    }

    #[test]
    fn a_root_not_held_has_nothing_to_rearm() {
        let (service, recorded) = service_with("rearm-unheld", fast_watch);
        super::rearm_watch::rearm_watch(&service.shared, Path::new("/nowhere"), None);
        assert!(recorded.logs.all().is_empty());
    }
}
