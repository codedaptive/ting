//! A held cut-short index is caught up in place, not replaced by a seed or cold build.

use std::sync::{mpsc, Arc, Mutex};
use std::time::Duration;

use serde_json::json;
use ::store_location::database_path;
use ::store_types::IndexCompletion;
use ::store_handle::Store;

use crate::builder_service_support::{in_process_with, EVENT_HANG_GUARD};
use crate::support::{git, temp_tree, write};

pub(crate) fn cases(cases: &mut crate::Cases) {
    cases.check("zit_builder_keeps_cut_short_index", move || {
        let cases: Vec<_> = [("cold-no-sibling", false, false), ("cold-with-sibling", true, false), ("sync", false, true)]
            .into_iter().map(|(name, sibling, finished)| (name, std::thread::spawn(move || {
                let tree = temp_tree(&format!("keep-cut-short-{name}"));
                let source = tree.root.join("source");
                let target = tree.root.join("target");
                std::fs::create_dir(&source).unwrap();
                git(&source, &["init", "-q"]);
                write(&source, "first.rs", "pub fn already_present() {}\n");
                git(&source, &["add", "."]);
                git(&source, &["commit", "-q", "-m", "fixture"]);
                git(&source, &["worktree", "add", "-q", "--detach", "../target"]);
                let vcs = ::repo_state_git::GitVcs::default();
                let options = ::index_types::IndexOptions { git: Some(&vcs), threads: 1, files_per_batch: 1, resolve: false, ..Default::default() };
                for root in [sibling.then_some(&source), finished.then_some(&target)].into_iter().flatten() {
                    assert!(::index_project::build_project_index(root, &database_path(root), &options, Duration::ZERO, &mut |_| {}, None).unwrap().success, "{name}");
                }
                write(&target, "missed.rs", "pub fn missed_by_cut_short_job() {}\n");
                let db = database_path(&target);
                let store = Store::open_writer(&db).unwrap();
                store.set_metadata("fixture", "original", 1).unwrap();
                store.set_metadata(::index_status::INDEX_STATE_KEY, "indexing", 1).unwrap();
                store.begin_index_job(1).unwrap();
                assert_eq!(store.own_completion().unwrap(), IndexCompletion::Incomplete, "{name}");
                store.close().unwrap();
                if !finished {
                    let lock = ::host_lock::writer::writer_pid_path(&target, ::host_lock::writer::REBUILD_LOCK_FILE);
                    std::fs::write(lock, json!({ "pid": ::shared::test_pids::dead_pid(), "mode": "rebuild" }).to_string()).unwrap();
                }
                let (started_tx, started_rx) = mpsc::channel();
                let (release_tx, release_rx) = mpsc::channel::<()>();
                let release_rx = Mutex::new(release_rx);
                let (mut wire, jobs, serving) = in_process_with(&tree.root.join("state"), |options| {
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
                // Drop the release before the serving guard even when an assertion unwinds.
                let release = release_tx;
                let root = target.to_str().unwrap();
                let ready = json!({ "kind": "ready", "root": root });
                assert_eq!(wire.request("ensure", json!({ "projectPath": root }))["result"], ready, "{name}");
                assert!(started_rx.recv_timeout(EVENT_HANG_GUARD).is_ok(), "{name}: {:?}", jobs.all());
                assert_eq!(wire.request("ensure", json!({ "projectPath": root }))["result"], ready, "{name}");
                let store = Store::open_reader(&db).unwrap();
                assert_eq!(store.metadata("fixture").unwrap().as_deref(), Some("original"), "{name}");
                assert_eq!(store.own_completion().unwrap(), IndexCompletion::Incomplete, "{name}");
                store.close().unwrap();
                release.send(()).unwrap();
                assert!(jobs.wait_ended_ok("catch-up", root), "{name}: {:?}", jobs.all());
                wire.close();
                serving.join().unwrap();
                let lines = jobs.all();
                assert_eq!(lines.iter().filter(|line| line.ends_with(&format!(" job start catch-up {root}"))).count(), 1, "{name}: {lines:?}");
                assert!(!lines.iter().any(|line| line.contains(" job start seed ") || line.contains(" job start cold-build ")), "{name}: {lines:?}");
                let store = Store::open_reader(&db).unwrap();
                assert_eq!(store.metadata("fixture").unwrap().as_deref(), Some("original"), "{name}");
                assert_eq!(store.own_completion().unwrap(), IndexCompletion::Complete, "{name}");
                assert!(!store.nodes_by_name("missed_by_cut_short_job").unwrap().is_empty(), "{name}");
            }))).collect();
        let failed: Vec<_> = cases.into_iter().filter_map(|(name, case)| case.join().err().map(|_| name)).collect();
        assert!(failed.is_empty(), "failed cases: {failed:?}");
    });
}
