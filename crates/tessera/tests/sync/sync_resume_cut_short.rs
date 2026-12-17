// codechi:test rit
use std::path::Path;
use std::sync::{mpsc, Arc, Mutex};
use std::time::Duration;

use ::index::{IndexOptions, IndexPhase, NoSearchSink};
use ::store::{location::database_path, IndexCompletion, Store};
use serde_json::json;

use crate::builder_service_support::{in_process_with, EVENT_HANG_GUARD};
use crate::support::{git, temp_tree, write};

fn pending_fixture(root: &Path) {
    write(root, "caller.rs", "pub fn caller() { target(); }\n");
    write(root, "target.rs", "pub fn target() {}\n");
    git(root, &["init", "-q"]);
    git(root, &["add", "."]);
    git(root, &["commit", "-q", "-m", "fixture"]);
    let vcs = ::repo_state::GitVcs::default();
    let options = IndexOptions { git: Some(&vcs), resolve: false, threads: 1, ..Default::default() };
    assert!(::index::build_project_index(root, &database_path(root), &options, Duration::ZERO, &mut |_| {}, None).unwrap().success);
    let store = Store::open_reader(&database_path(root)).unwrap();
    assert_eq!(store.own_completion().unwrap(), IndexCompletion::Complete);
    assert!(store.counts().unwrap().pending_references > 0);
}

fn hold_twice(root: &Path, state: &Path) {
    let (started_tx, started_rx) = mpsc::channel();
    let (release_tx, release_rx) = mpsc::channel::<()>();
    let release_rx = Mutex::new(release_rx);
    let (mut wire, jobs, serving) = in_process_with(state, |options| {
        options.env = Arc::new(|_| None);
        let log = options.job_log.clone();
        options.job_log = Arc::new(move |line| {
            log(line);
            if line.contains(" job start catch-up ") {
                let _ = started_tx.send(());
                let _ = release_rx.lock().unwrap().recv();
            }
        });
    });
    let release = release_tx;
    let root = root.to_str().unwrap();
    let ready = json!({ "kind": "ready", "root": root });
    assert_eq!(wire.request("ensure", json!({ "projectPath": root }))["result"], ready);
    assert!(started_rx.recv_timeout(EVENT_HANG_GUARD).is_ok(), "{:?}", jobs.all());
    assert_eq!(wire.request("ensure", json!({ "projectPath": root }))["result"], ready);
    release.send(()).unwrap();
    assert!(jobs.wait_ended_ok("catch-up", root), "{:?}", jobs.all());
    wire.close();
    serving.join().unwrap();
    let lines = jobs.all();
    assert_eq!(lines.iter().filter(|line| line.ends_with(&format!(" job start catch-up {root}"))).count(), 1, "{lines:?}");
}

#[test]
fn zit_marked_pending_index_catches_up_once() {
    let tree = temp_tree("resume-marked-pending");
    let root = tree.root.join("project");
    pending_fixture(&root);
    let db = database_path(&root);
    let store = Store::open_writer(&db).unwrap();
    store.set_metadata(::index::INDEX_STATE_KEY, "indexing", 1).unwrap();
    store.begin_index_job(1).unwrap();
    assert_eq!(store.own_completion().unwrap(), IndexCompletion::Incomplete);
    store.close().unwrap();
    hold_twice(&root, &tree.root.join("state"));
    let store = Store::open_reader(&db).unwrap();
    assert_eq!(store.own_completion().unwrap(), IndexCompletion::Complete);
    assert_eq!(store.counts().unwrap().pending_references, 0);
}

#[test]
fn zit_unmarked_pending_index_is_incomplete_during_resolution() {
    let tree = temp_tree("resume-unmarked-pending");
    let root = tree.root.join("project");
    pending_fixture(&root);
    let db = database_path(&root);
    let store = Store::open_writer(&db).unwrap();
    let mut resolving = false;
    let result = ::index::sync_repo(&root, &store, &IndexOptions::default(), &mut NoSearchSink, &mut |progress| {
        if progress.phase == IndexPhase::Resolving {
            resolving = true;
            let reader = Store::open_reader(&db).unwrap();
            assert_ne!(reader.own_completion().unwrap(), IndexCompletion::Complete);
        }
    }, None).unwrap();
    assert!(result.success);
    assert!(resolving, "pending references must trigger resolution");
    assert_eq!(store.counts().unwrap().pending_references, 0);
    assert_eq!(store.own_completion().unwrap(), IndexCompletion::Complete);
    store.close().unwrap();

    let held = tree.root.join("held");
    pending_fixture(&held);
    hold_twice(&held, &tree.root.join("state"));
    let store = Store::open_reader(&database_path(&held)).unwrap();
    assert_eq!(store.counts().unwrap().pending_references, 0);
    assert_eq!(store.own_completion().unwrap(), IndexCompletion::Complete);
}

#[test]
fn zit_interrupted_resolution_leaves_pending_index_incomplete() {
    let tree = temp_tree("resume-interrupted-resolution");
    let root = tree.root.join("project");
    pending_fixture(&root);
    let db = database_path(&root);
    let store = Store::open_writer(&db).unwrap();
    let stopped = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        ::index::sync_repo(&root, &store, &IndexOptions::default(), &mut NoSearchSink, &mut |progress| {
            if progress.phase == IndexPhase::Resolving {
                panic!("interrupt resolution");
            }
        }, None)
    }));
    assert!(stopped.is_err(), "pending references must trigger resolution");
    store.close().unwrap();
    let store = Store::open_reader(&db).unwrap();
    assert_ne!(store.own_completion().unwrap(), IndexCompletion::Complete);
    assert!(store.counts().unwrap().pending_references > 0);
}
