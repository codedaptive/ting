// codechi:test rit
//! Named-path sync through a real builder process, including scope refusals and a foreign writer.

use std::path::Path;
use std::sync::mpsc;
use std::time::Duration;

use ::builder::{EnsureOutcome, PathsSync, RefusalReason, RefusedPath};
use ::builder_process::{BuilderClient, BuilderClientOptions};
use ::source_files::PROJECT_CONFIG_FILENAME;
use ::store::{location::database_path, Store};
use ::watch_sync::WatchSyncError;

use crate::builder_process_support::{
    builder_log, client_options, force_kill, index, wait_until, writer_pid, BUILDER_NO_WATCH, LIMIT,
};
use crate::builder_service_support::OtherBuilder;
use crate::support::{snapshot, temp_tree, write};
use crate::test_client::TestClient;

// Disable the watcher where its own sync would race exact counts, job assertions or the rows of an edited file the
// request does not name.
fn unwatched(state: &Path) -> BuilderClientOptions {
    let mut options = client_options(state, LIMIT);
    options.envs.push((BUILDER_NO_WATCH.into(), "1".into()));
    options
}

fn held(client: &BuilderClient, root: &str) {
    assert_eq!(client.ensure(root, None), EnsureOutcome::Ready { root: root.to_string() });
    client.caught_up(root);
}

fn sync(client: &BuilderClient, root: &str, paths: &[String]) -> Result<PathsSync, WatchSyncError> {
    let pid = client.pid().unwrap();
    let (cancel, cancelled) = mpsc::channel::<()>();
    let watchdog = std::thread::spawn(move || {
        if matches!(cancelled.recv_timeout(Duration::from_secs(600)), Err(mpsc::RecvTimeoutError::Timeout)) {
            force_kill(pid);
            true
        } else {
            false
        }
    });
    let result = client.sync_paths(root, paths);
    drop(cancel);
    assert!(!watchdog.join().unwrap(), "the named-path request exceeded its hang guard");
    result
}

#[test]
fn zit_named_change_is_fresh_on_return() {
    let tree = temp_tree("builder-sync-paths-fresh");
    let (repo, state) = (tree.root.join("repo"), tree.root.join("state"));
    write(&repo, "src/a.rs", "pub fn old_a() {}\n");
    index(&repo);
    let root = repo.to_string_lossy().into_owned();
    let guard = TestClient::start(unwatched(&state));
    let client = guard.client.as_ref().unwrap();
    held(client, &root);

    write(&repo, "src/a.rs", "pub fn fresh_a() {}\n");
    assert_eq!(sync(client, &root, &["src/a.rs".into()]), Ok(PathsSync {
        accepted: vec!["src/a.rs".into()], refused: vec![], changed: 1,
    }));
    let store = Store::open_reader(&database_path(&repo)).unwrap();
    assert!(store.nodes_by_name("fresh_a").unwrap().iter().any(|node| node.file_path == "src/a.rs"));
    assert!(store.nodes_by_name("old_a").unwrap().is_empty());
}

/// A live watcher's sync may race the named request, but the store must be fresh when it returns.
#[test]
fn zit_named_change_is_fresh_on_return_with_a_live_watcher() {
    let tree = temp_tree("builder-sync-paths-live-watcher");
    let (repo, state) = (tree.root.join("repo"), tree.root.join("state"));
    write(&repo, "src/a.rs", "pub fn old_a() {}\n");
    index(&repo);
    let root = repo.to_string_lossy().into_owned();
    let guard = TestClient::start(client_options(&state, LIMIT));
    let client = guard.client.as_ref().unwrap();
    held(client, &root);
    assert!(wait_until(|| client.freshness(&root).is_some_and(|f| f.watching)), "the live watcher is on");

    write(&repo, "src/a.rs", "pub fn fresh_a() {}\n");
    let result = sync(client, &root, &["src/a.rs".into()]).unwrap();
    assert_eq!(result.accepted, vec!["src/a.rs"]);
    assert!(result.refused.is_empty());
    let store = Store::open_reader(&database_path(&repo)).unwrap();
    assert!(store.nodes_by_name("fresh_a").unwrap().iter().any(|node| node.file_path == "src/a.rs"));
    assert!(store.nodes_by_name("old_a").unwrap().is_empty());
}

#[test]
fn zit_unnamed_change_keeps_its_rows_and_hash() {
    let tree = temp_tree("builder-sync-paths-unnamed");
    let (repo, state) = (tree.root.join("repo"), tree.root.join("state"));
    write(&repo, "src/a.rs", "pub fn old_a() {}\n");
    write(&repo, "src/b.rs", "pub fn old_b() {}\n");
    index(&repo);
    let root = repo.to_string_lossy().into_owned();
    let guard = TestClient::start(unwatched(&state));
    let client = guard.client.as_ref().unwrap();
    held(client, &root);
    let store = Store::open_reader(&database_path(&repo)).unwrap();
    let before_nodes = store.nodes_by_file("src/b.rs").unwrap();
    let before_file = store.file_by_path("src/b.rs").unwrap().unwrap();
    assert!(before_nodes.iter().any(|node| node.name == "old_b"));
    drop(store);

    write(&repo, "src/a.rs", "pub fn fresh_a() {}\n");
    write(&repo, "src/b.rs", "pub fn fresh_b() {}\n");
    assert_eq!(sync(client, &root, &["src/a.rs".into()]), Ok(PathsSync {
        accepted: vec!["src/a.rs".into()], refused: vec![], changed: 1,
    }));
    let store = Store::open_reader(&database_path(&repo)).unwrap();
    assert!(store.nodes_by_name("fresh_a").unwrap().iter().any(|node| node.file_path == "src/a.rs"));
    assert_eq!(store.nodes_by_file("src/b.rs").unwrap(), before_nodes);
    assert_eq!(store.file_by_path("src/b.rs").unwrap().unwrap(), before_file);
    assert!(store.nodes_by_name("fresh_b").unwrap().is_empty());
}

#[test]
#[cfg(unix)]
fn zit_refused_paths_leave_the_store_unchanged() {
    let tree = temp_tree("builder-sync-paths-refused");
    let (repo, state) = (tree.root.join("repo"), tree.root.join("state"));
    write(&repo, "src/a.rs", "pub fn a() {}\n");
    write(&repo, "ignored/skip.rs", "pub fn skip() {}\n");
    write(&repo, PROJECT_CONFIG_FILENAME, r#"{"exclude":["ignored/"]}"#);
    write(&repo, "README.txt", "not source\n");
    write(&tree.root, "outside.rs", "pub fn outside() {}\n");
    std::os::unix::fs::symlink(tree.root.join("outside.rs"), repo.join("src/escape.rs")).unwrap();
    std::os::unix::fs::symlink(tree.root.join("missing.rs"), repo.join("src/dangling.rs")).unwrap();
    index(&repo);
    let root = repo.to_string_lossy().into_owned();
    let guard = TestClient::start(unwatched(&state));
    let client = guard.client.as_ref().unwrap();
    held(client, &root);
    let before = snapshot(&Store::open_reader(&database_path(&repo)).unwrap());
    let cases = [
        ("/abs/path.rs", RefusalReason::OutsideRoot),
        ("../outside.rs", RefusalReason::OutsideRoot),
        ("src/escape.rs", RefusalReason::OutsideRoot),
        ("src/dangling.rs", RefusalReason::OutsideRoot),
        ("ignored/skip.rs", RefusalReason::Ignored),
        ("README.txt", RefusalReason::NotIndexable),
    ];
    let paths = cases.iter().map(|(path, _)| (*path).to_string()).collect::<Vec<_>>();
    let refused = cases.into_iter().map(|(path, reason)| RefusedPath { path: path.into(), reason }).collect();

    write(&repo, "src/a.rs", "pub fn changed_a_body() {}\n");
    assert_eq!(sync(client, &root, &paths), Ok(PathsSync { accepted: vec![], refused, changed: 0 }));
    assert_eq!(snapshot(&Store::open_reader(&database_path(&repo)).unwrap()), before);
    assert!(!builder_log(&state).iter().any(|line| line.contains(" job start watch-sync ")));
}

#[test]
fn zit_foreign_writer_refuses_and_starts_no_job() {
    let tree = temp_tree("builder-sync-paths-foreign");
    let (repo, state) = (tree.root.join("repo"), tree.root.join("second-state"));
    write(&repo, "src/a.rs", "pub fn old_a() {}\n");
    index(&repo);
    let root = repo.to_string_lossy().into_owned();
    let mut owner = OtherBuilder::start(&tree.root.join("first-state"));
    assert_eq!(owner.wire.request("ensure", serde_json::json!({ "projectPath": root }))["result"]["kind"], "ready");
    assert_eq!(owner.wire.request("caughtUp", serde_json::json!({ "root": root }))["ok"], true);
    assert_ne!(writer_pid(&repo), Some(std::process::id()));
    assert!(writer_pid(&repo).is_some());
    let guard = TestClient::start(unwatched(&state));
    let client = guard.client.as_ref().unwrap();
    assert_eq!(client.ensure(&root, None), EnsureOutcome::Ready { root: root.clone() });

    // No edit: the owner watches this repo and would sync one itself. The proof is the `LockUnavailable` answer and
    // no watch-sync job start in this builder's log.
    assert!(matches!(sync(client, &root, &["src/a.rs".into()]), Err(WatchSyncError::LockUnavailable(_))));
    assert!(!builder_log(&state).iter().any(|line| line.contains(" job start watch-sync ")));
}
