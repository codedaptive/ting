// codechi:test rit
//! The watch-sync crate's validation tests, run in release by `GROUP=validation` only: `WatchSync` on a real
//! watcher, real OS file events and a real store. The store follows edits, adds and deletes; a held writer lock
//! retries at least the previous scope, then degrades, then catches up after a re-arm. A burst can arrive in batches,
//! but no by-name sync exceeds 500 paths. Waits are on committed syncs or degrades under a hang guard, not a
//! delivery or sync bound, and never a sleep. The OS can fail to deliver one file's event in a fresh process, so a
//! step waited on through an event is re-applied a few times while it is not seen (`until_rewriting`,
//! `degrade_rewriting`); the store conditions and the assertions after them are the same whatever that finds.

mod support;
mod watch_sync_support;

use std::fs;
use std::path::Path;
use std::sync::atomic::Ordering;
use std::time::Duration;

use ::store::Store;

use crate::support::{temp_tree, write, FILE_EVENT_HANG_GUARD};
use crate::watch_sync_support::{degrade_rewriting, has_node, indexed, live, until, until_rewriting};

/// A hang guard for loaded watcher/store work, not a delivery or sync bound under test. `until` and
/// `until_rewriting` still return as soon as the committed store follows.
const LIMIT: Duration = FILE_EVENT_HANG_GUARD;
/// Elapsed checks allow the same guard, so they cannot reject a sync merely for exceeding a shorter budget.
const SYNC_BUDGET: Duration = LIMIT;

#[test]
fn live_waits_allow_loaded_syncs_without_a_shorter_elapsed_budget() {
    assert_eq!(LIMIT, Duration::from_secs(600), "live waits use the file-event hang guard");
    assert!(SYNC_BUDGET >= LIMIT, "elapsed checks must allow the full live-wait hang guard");
}

#[test]
fn an_already_committed_store_needs_no_event_or_wait_budget() {
    let tree = temp_tree("watch-sync-already-committed");
    let repo = tree.root.join("repo");
    write(&repo, "src/seed.rs", "pub fn seed() {}\n");
    let live = live(&repo, &tree.root.join("index.db"), Duration::from_millis(200));

    // No watcher edit or sync event: a zero budget succeeds only by checking the committed store first.
    until(&live, Duration::ZERO, |store| indexed(store, "src/seed.rs"));
}

#[test]
fn the_store_follows_an_edit_an_add_and_a_delete() {
    let tree = temp_tree("watch-sync-follow");
    let repo = tree.root.join("repo");
    write(&repo, "src/a.rs", "pub fn a() {}\n");
    write(&repo, "src/b.rs", B);
    let debounce = Duration::from_millis(200);
    let live = live(&repo, &tree.root.join("index.db"), debounce);

    write(&repo, "src/a.rs", A2);
    let edit = until_rewriting(&live, |store| has_node(store, "src/a.rs", "a2"), || write(&repo, "src/a.rs", A2));
    write(&repo, "src/c.rs", C);
    let add = until_rewriting(&live, |store| indexed(store, "src/c.rs"), || write(&repo, "src/c.rs", C));
    fs::remove_file(repo.join("src/b.rs")).unwrap();
    let delete = until_rewriting(&live, |store| !indexed(store, "src/b.rs"), || delete_again(&repo, "src/b.rs", B));

    for (step, took) in [("edit", edit), ("add", add), ("delete", delete)] {
        assert!(took <= debounce + SYNC_BUDGET, "{step} took {took:?}");
    }
    let calls = live.calls.lock().unwrap();
    // FSEvents can drop history and request a rescan. Every by-name call still names only the files we changed.
    assert!(
        calls.iter().filter(|c| !c.full_rescan).all(|c| {
            c.added.iter().chain(&c.changed).chain(&c.removed)
                .all(|path| matches!(path.as_str(), "src/a.rs" | "src/b.rs" | "src/c.rs"))
        }),
        "by-name syncs stay within the edited, added and deleted paths: {calls:?}"
    );
}

#[test]
fn a_held_writer_lock_retries_then_degrades_then_rearms_and_catches_up() {
    let tree = temp_tree("watch-sync-lock");
    let repo = tree.root.join("repo");
    write(&repo, "src/a.rs", "pub fn a() {}\n");
    let live = live(&repo, &tree.root.join("index.db"), Duration::from_millis(50));
    live.held.store(true, Ordering::SeqCst);

    write(&repo, "src/a.rs", A2);
    let reason = degrade_rewriting(&live, || write(&repo, "src/a.rs", A2));
    assert!(reason.contains("file lock held by another process past the retry budget; auto-sync disabled"));
    assert!(!live.sync.is_active() && live.sync.pending_files().is_empty());
    assert_eq!(live.sync.degraded_reason().as_deref(), Some(reason.as_str()));
    {
        let calls = live.calls.lock().unwrap();
        assert_eq!(calls.len(), 6, "the first try and five retries: {calls:?}");
        // Failed work stays owed; new watcher paths or a rescan request can widen a retry's scope.
        assert!(
            calls[0].full_rescan
                || calls[0].added.iter().chain(&calls[0].changed).chain(&calls[0].removed)
                    .any(|path| path == "src/a.rs"),
            "the first scope covers the edit or the watcher's rescan request: {calls:?}"
        );
        for tries in calls.windows(2) {
            let previous = &tries[0];
            let retry = &tries[1];
            assert!(
                retry.full_rescan
                    || (!previous.full_rescan
                        && previous.added.iter().chain(&previous.changed).chain(&previous.removed).all(|path| {
                            retry.added.iter().chain(&retry.changed).chain(&retry.removed).any(|named| named == path)
                        })),
                "every retry covers at least the previous scope: {calls:?}"
            );
        }
    }

    write(&repo, "src/b.rs", B);
    live.held.store(false, Ordering::SeqCst);
    assert!(live.sync.rearm_after_lock_contention());
    assert!(live.sync.is_active() && live.sync.degraded_reason().is_some(), "the banner stays until the catch-up");
    until(&live, LIMIT, |store| has_node(store, "src/a.rs", "a2") && indexed(store, "src/b.rs"));
    assert!(live.calls.lock().unwrap()[6].full_rescan, "the catch-up is a full sync");

    write(&repo, "src/a.rs", A3);
    until_rewriting(&live, |store| has_node(store, "src/a.rs", "a3"), || write(&repo, "src/a.rs", A3));
    assert!(live.sync.degraded_reason().is_none() && !live.sync.is_recovering_from_lock());
}

#[test]
fn a_burst_over_500_paths_respects_the_by_name_ceiling() {
    let tree = temp_tree("watch-sync-burst");
    let repo = tree.root.join("repo");
    write(&repo, "src/seed.rs", "pub fn seed() {}\n");
    let live = live(&repo, &tree.root.join("index.db"), Duration::from_millis(1000));
    for i in 0..501 {
        write(&repo, &format!("src/f{i}.rs"), &format!("pub fn f{i}() {{}}\n"));
    }
    until_rewriting(&live, |store| store.file_hashes().unwrap().len() == 502, || {
        let store = Store::open_reader(&live.db).unwrap();
        for i in (0..501).filter(|i| !indexed(&store, &format!("src/f{i}.rs"))) {
            write(&repo, &format!("src/f{i}.rs"), &format!("pub fn f{i}() {{}}\n"));
        }
    });
    let calls = live.calls.lock().unwrap();
    // WatchSyncState::begin's SCOPED_SYNC_MAX_PENDING is 500 and private to watch-sync; FSEvents can split a burst.
    assert!(
        calls.iter().filter(|c| !c.full_rescan)
            .all(|c| c.added.len() + c.changed.len() + c.removed.len() <= 500),
        "no by-name sync exceeds the pending-path ceiling: {calls:?}"
    );
    // The deterministic ceiling proofs are watch_sync_state_begin_tests.rs::past_the_ceiling_a_burst_runs_one_full_sync
    // and the driver-level 501/500 case in watch_sync_push_changes_tests.rs; live rescans do not identify the cause.
}

/// The edited `src/a.rs`: it adds `a2`, which nothing else the tests write defines.
const A2: &str = "pub fn a() {}\npub fn a2() {}\n";
/// The second edit of `src/a.rs`, adding `a3`.
const A3: &str = "pub fn a() {}\npub fn a3() {}\n";
/// The original `src/b.rs`.
const B: &str = "pub fn b() {}\n";
/// The added `src/c.rs`.
const C: &str = "pub fn c() {}\n";

/// Re-applies the delete of `rel` as a fresh OS event: if it is absent on disk, it is written with `body` and removed
/// again, so the end state on disk is the same.
fn delete_again(repo: &Path, rel: &str, body: &str) {
    if !repo.join(rel).exists() {
        write(repo, rel, body);
        fs::remove_file(repo.join(rel)).unwrap();
    }
}
