// codechi:test rit
//! The builder crate's validation tests, run in release by `GROUP=validation` only: real OS file events through the
//! builder's watcher to the store. Over JSON lines on a temp repository, `ensure` builds a fresh repository
//! (`building`, then `ready`), with or without the root's configured excludes, and an edit reaches the store through
//! the watcher and a queued `watch-sync` job, with any pending file pushed as `freshness` cleared afterward and no
//! state pushed twice in a row. The OS can fail to deliver a file's event, so `wait_for_watch_edit` writes the edit
//! and, while no sign of it is seen, rewrites the same bodies a few times, each a fresh event, before the asserted
//! wait. Waits observe a message or a job line under a hang guard; elapsed time alone never proves work happened. A
//! failed edit wait shows the job lines, the service's log lines and the root's freshness states.

mod builder_service_support;
mod support;
mod test_service_thread;
mod test_service_thread_drop;
mod test_service_thread_finish;
mod test_service_thread_join;

use std::path::Path;
use std::time::Duration;

use serde_json::json;
use ::store::location::database_path;
use ::store::Store;

use crate::builder_service_support::{in_process, JobLines, Wire};
use crate::support::{temp_tree, write};

fn has_node(root: &Path, file: &str, name: &str) -> bool {
    let store = Store::open_reader(&database_path(root)).unwrap();
    store.nodes_by_file(file).unwrap().iter().any(|node| node.name == name)
}

#[test]
fn ensure_builds_a_fresh_repository_and_an_edit_reaches_the_store_through_a_queued_watch_sync() {
    let tree = temp_tree("builder-service");
    let repo = tree.root.join("repo");
    write(&repo, "src/a.rs", "pub fn a() {}\n");
    let root = repo.to_string_lossy().into_owned();
    let (mut wire, jobs, log, serving) = in_process(&tree.root.join("state"));

    let first = wire.request("ensure", json!({ "projectPath": root }));
    assert_eq!(first["result"], json!({ "kind": "building", "root": root }), "{first}");
    assert!(jobs.wait_ended_ok("cold-build", &root), "the cold build ran: {:?}", jobs.all());
    assert!(has_node(&repo, "src/a.rs", "a"));
    let ready = wire.request("ensure", json!({ "projectPath": root }));
    assert_eq!(ready["result"], json!({ "kind": "ready", "root": root }), "{ready}");
    assert_eq!(wire.request("caughtUp", json!({ "root": root }))["ok"], true);
    wait_for_watch_edit(&mut wire, &jobs, &log, &root, &repo, &[("src/a.rs", A2)]);
    assert!(jobs.ended_ok("watch-sync", &root), "the edit went through a watch-sync job: {:?}", jobs.all());
    assert!(has_node(&repo, "src/a.rs", "a2"));

    let states = wire.freshness(&root);
    assert!(states.windows(2).all(|pair| pair[0] != pair[1]), "a state is never pushed twice in a row: {states:?}");
    assert!(states.iter().all(|s| s["watching"] == true && s["degradedReason"].is_null()));
    wire.close();
    serving.join().unwrap();
}

#[test]
fn scan_config_ensure_builds_without_the_root_excluded_files() {
    let tree = temp_tree("builder-service-scan-config");
    let repo = tree.root.join("repo");
    write(&repo, "src/a.rs", "pub fn a() {}\n");
    write(&repo, "gen/b.rs", "pub fn b() {}\n");
    write(&repo, "ccting.json", r#"{"exclude":["gen/"]}"#);
    let root = repo.to_string_lossy().into_owned();
    let (mut wire, jobs, log, serving) = in_process(&tree.root.join("state"));

    assert_eq!(wire.request("ensure", json!({ "projectPath": root }))["result"], json!({ "kind": "building", "root": root }));
    assert!(jobs.wait_ended_ok("cold-build", &root), "the cold build ran: {:?}", jobs.all());
    assert!(has_node(&repo, "src/a.rs", "a"));
    assert!(!has_node(&repo, "gen/b.rs", "b"), "the builder's cold build follows the root's exclude");
    assert_eq!(wire.request("ensure", json!({ "projectPath": root }))["result"]["kind"], "ready");
    assert_eq!(wire.request("caughtUp", json!({ "root": root }))["ok"], true);
    wait_for_watch_edit(&mut wire, &jobs, &log, &root, &repo, &[("gen/b.rs", "pub fn b() {}\npub fn b2() {}\n"), ("src/a.rs", A2)]);
    assert!(jobs.ended_ok("watch-sync", &root), "the configured watcher queued the sync: {:?}", jobs.all());
    assert!(has_node(&repo, "src/a.rs", "a2"));
    assert!(!has_node(&repo, "gen/b.rs", "b2"), "the watch-sync shares the cold build's scope");
    wire.close();
    serving.join().unwrap();
}

/// The edited `src/a.rs`: it adds `a2`, which nothing else the tests write defines, so `a2` in the store comes only
/// from the edit.
const A2: &str = "pub fn a() {}\npub fn a2() {}\n";

/// How long one write of the edit is waited on for a sign it was seen before the same bodies are written again. A
/// rewrite cadence, not a delivery bound under test: an edit seen later still counts, and only `EVENT_HANG_GUARD` ends
/// the asserted wait.
const REWRITE_WAIT: Duration = Duration::from_secs(5);

/// Most rewrites of the edit after its first write. Mirrors `MAX_PROBES` in the watcher's validation support: each
/// rewrite is a fresh write the OS must report, so a stream that stays silent past them is not one dropped event.
const MAX_REWRITES: usize = 3;

/// Writes `edit`, `(relative path, body)` pairs in order, then waits for it to reach the store as `a2` through a
/// watch-sync job and for freshness to clear. FSEvents can fail to deliver a file's event in a fresh process even
/// while the stream delivers others, so the edit is first rewritten while no sign of it is seen
/// (`write_until_seen`); the asserted wait after it is the same whatever that finds. A dropped OS history can request
/// a full rescan without naming `src/a.rs`, so only by-name pushes need clearing. Job lines wake the store check even
/// when that full rescan leaves freshness unchanged.
fn wait_for_watch_edit(wire: &mut Wire, jobs: &JobLines, log: &JobLines, root: &str, repo: &Path, edit: &[(&str, &str)]) {
    write_until_seen(wire, jobs, root, repo, edit);
    let end = format!(" job end watch-sync {root} ok");
    assert!(
        jobs.wait_for(|lines| lines.iter().any(|line| line.ends_with(&end)) && has_node(repo, "src/a.rs", "a2")),
        "the edit reaches the store through a watch-sync job: {}", diagnosis(wire, jobs, log, root)
    );
    // Read pushes already sent before this reply; caughtUp does not request a sync of the edit.
    assert_eq!(wire.request("caughtUp", json!({ "root": root }))["ok"], true);
    assert!(wire.wait_for(|seen| {
        seen.iter().rev().find(|m| m["op"] == "freshness" && m["state"]["root"] == root)
            .is_some_and(|m| m["state"]["pendingFiles"] == json!([]))
    }), "pendingFiles ends empty: {}", diagnosis(wire, jobs, log, root));
    let states = wire.freshness(root);
    // Both live-edit tests share this conditional because OS history can request a rescan without named paths.
    // Deterministic proofs: builder's rit_a_named_watch_change_pushes_pending_then_cleared_after_commit and
    // watch-sync's push_changes_keeps_named_paths_pending_until_the_covering_sync_commits.
    for (at, state) in states.iter().enumerate() {
        if state["pendingFiles"].as_array().is_some_and(|files| files.contains(&json!("src/a.rs"))) {
            assert!(states[at + 1..].iter().any(|state| state["pendingFiles"] == json!([])),
                "every pushed pending src/a.rs is followed by an empty pendingFiles: {states:?}");
        }
    }
}

/// Writes `edit` and waits up to `REWRITE_WAIT` for a sign it was seen: a freshness push, after the first write, with
/// `src/a.rs` pending, or a watch-sync job end after which the store has `a2`. Without one it writes the same bodies
/// to the same paths again, a fresh mtime and a fresh OS event, at most `MAX_REWRITES` times, then reports the outcome
/// and returns either way.
fn write_until_seen(wire: &mut Wire, jobs: &JobLines, root: &str, repo: &Path, edit: &[(&str, &str)]) {
    let end = format!(" job end watch-sync {root} ok");
    wire.drain();
    let before = wire.freshness(root).len();
    for rewrites in 0..=MAX_REWRITES {
        for (path, body) in edit {
            write(repo, path, body);
        }
        let synced = jobs.wait_for_within(REWRITE_WAIT, |lines| {
            lines.iter().any(|line| line.ends_with(&end)) && has_node(repo, "src/a.rs", "a2")
        });
        wire.drain();
        let pending = wire.freshness(root)[before..].iter().filter_map(|state| state["pendingFiles"].as_array())
            .any(|files| files.contains(&json!("src/a.rs")));
        if synced || pending {
            eprintln!("outcome: the edit was seen after {rewrites} rewrite(s)");
            return;
        }
    }
    eprintln!("outcome: no sign of the edit after {MAX_REWRITES} rewrites; waiting under the hang guard");
}

/// Every message pushed so far is read first, so the freshness states are all the root's states up to the failure.
fn diagnosis(wire: &mut Wire, jobs: &JobLines, log: &JobLines, root: &str) -> String {
    wire.drain();
    format!("job lines {:?}; log lines {:?}; freshness {:?}", jobs.all(), log.all(), wire.freshness(root))
}
