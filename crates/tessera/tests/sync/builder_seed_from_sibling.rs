// codechi:test rit
//! Sync integration tests for seeding from a sibling worktree.

use std::{collections::BTreeMap, path::{Path, PathBuf}, process::Command, sync::{mpsc, Arc, Mutex}, time::Duration};
use repo_state::git::temp_dir;
use serde_json::json;
use store::{location::{database_path, index_dir, is_initialized}, schema::{STORE_KIT_ID, STORE_SCHEMA_VERSION}, LayeredStore, Store};
use ::source_files::PROJECT_CONFIG_FILENAME;
use ::builder::{BuilderService, SeedOutcome};
use ::builder::registry::{registered_project_of, PROJECT_FLAG_SEEDED};
use ::builder::seed::{seed_from_sibling, SeedError};

use crate::builder_service_support::{in_process, in_process_with, options, JobLines};
use crate::support::{git, index_folder_content, temp_tree, write, TempTree};
use crate::test_child::TestChild;

fn worktrees(name: &str) -> (TempTree, PathBuf, PathBuf) {
    let tree = temp_tree(name);
    let source = tree.root.join("source");
    let target = tree.root.join("target");
    std::fs::create_dir(&source).unwrap();
    git(&source, &["init", "-q"]);
    write(&source, "file.rs", "fn fixture() {}\n");
    git(&source, &["add", "."]);
    git(&source, &["commit", "-q", "-m", "fixture"]);
    git(&source, &["worktree", "add", "-q", "--detach", "../target"]);
    (tree, source, target)
}

fn index(root: &Path) {
    let store = Store::open_writer(&database_path(root)).unwrap();
    store.finish_index_job(&Default::default(), &[("fixture", "value")], 1).unwrap();
    store.close().unwrap();
    assert!(is_initialized(root));
}

fn abandoned(root: &Path) {
    let store = Store::open_writer(&database_path(root)).unwrap();
    store.set_metadata(::index::INDEX_STATE_KEY, "indexing", 1).unwrap();
    store.set_metadata("fixture", "abandoned", 1).unwrap();
    store.close().unwrap();
    let lock = ::host_lock::writer::writer_pid_path(root, ::host_lock::writer::REBUILD_LOCK_FILE);
    std::fs::write(lock, json!({ "pid": ::shared::test_pids::dead_pid(), "mode": "rebuild" }).to_string()).unwrap();
}

fn metadata(root: &Path, key: &str) -> Option<String> {
    Store::open_reader(&database_path(root)).unwrap().metadata(key).unwrap()
}

fn no_seed_or_cold_build(jobs: &JobLines) {
    assert!(!jobs.all().iter().any(|line| line.contains(" job start seed ") || line.contains(" job start cold-build ")));
}

#[test]
fn zit_sensitive_root_with_sibling_keeps_schema_index() {
    for op in ["ensure", "seedWorktree"] {
        let tree = temp_tree(&format!("sensitive-root-{op}"));
        let home = tree.root.join("home");
        let target = home.join(".ssh");
        let source = tree.root.join("sibling");
        std::fs::create_dir_all(&target).unwrap();
        git(&target, &["init", "-q"]);
        write(&target, "file.rs", "fn fixture() {}\n");
        git(&target, &["add", "."]);
        git(&target, &["commit", "-q", "-m", "fixture"]);
        git(&target, &["worktree", "add", "-q", "--detach", source.to_str().unwrap()]);
        index(&source);
        abandoned(&target);
        let (mut wire, jobs, serving) = in_process_with(&tree.root.join("state"), |options| {
            options.home = Some(home.clone());
            options.env = Arc::new(|_: &str| None);
        });
        let reply = wire.request(op, json!({ "projectPath": target.to_str().unwrap() }));
        assert_eq!(reply["ok"], true, "{op}");
        if op == "ensure" {
            assert_eq!(reply["result"], json!({ "kind": "ready", "root": target.to_str().unwrap() }), "{op}");
        } else {
            assert_eq!(reply["result"]["kind"], "failed", "{op}");
            assert!(reply["result"]["message"].as_str().is_some_and(|message| !message.is_empty()), "{op}");
        }
        assert_eq!(metadata(&target, "fixture").as_deref(), Some("abandoned"), "{op}");
        wire.close();
        serving.join().unwrap();
        no_seed_or_cold_build(&jobs);
    }
}

#[test]
fn zit_ensure_holds_indexed_git_home_but_rejects_unbuilt_home() {
    for (name, has_index) in [("abandoned", true), ("unbuilt", false)] {
        let tree = temp_tree(&format!("git-home-{name}"));
        let home = tree.root.join("home");
        std::fs::create_dir(&home).unwrap();
        git(&home, &["init", "-q"]);
        write(&home, "file.rs", "fn fixture() {}\n");
        git(&home, &["add", "."]);
        git(&home, &["commit", "-q", "-m", "fixture"]);
        if has_index {
            abandoned(&home);
        }
        let (mut wire, jobs, serving) = in_process_with(&tree.root.join("state"), |options| {
            options.home = Some(home.clone());
            options.env = Arc::new(|_: &str| None);
        });
        let root = home.to_str().unwrap();
        let reply = wire.request("ensure", json!({ "projectPath": root }));
        if has_index {
            assert_eq!(reply["result"], json!({ "kind": "ready", "root": root }), "{name}");
            assert_eq!(metadata(&home, "fixture").as_deref(), Some("abandoned"));
        } else {
            assert_eq!(reply["result"], json!({ "kind": "none", "worktree": root }), "{name}");
            assert!(!index_dir(&home).exists());
        }
        wire.close();
        serving.join().unwrap();
        no_seed_or_cold_build(&jobs);
    }
}

#[test]
fn zit_plain_root_under_an_unreadable_git_entry_answers_none() {
    let tree = temp_tree("plain-broken-git-entry");
    let root = tree.root.join("plain");
    let home = tree.root.join("home");
    std::fs::create_dir(&root).unwrap();
    std::fs::create_dir(&home).unwrap();
    std::fs::write(root.join(".git"), format!("gitdir: {}\n", tree.root.join("missing").display())).unwrap();
    let (mut wire, jobs, serving) = in_process_with(&tree.root.join("state"), |options| {
        options.home = Some(home.clone());
        options.env = Arc::new(|_: &str| None);
    });
    let reply = wire.request("ensure", json!({ "projectPath": root.to_str().unwrap() }));
    assert_eq!(reply["result"], json!({ "kind": "none" }));
    assert!(!index_dir(&root).exists());
    wire.close();
    serving.join().unwrap();
    assert!(!jobs.all().iter().any(|line| line.contains(" job start ")));
}

#[test]
fn zit_ensure_rejects_unbuilt_home_and_parent() {
    for (name, parent, reason) in [
        ("home", false, "your home directory"),
        ("parent", true, "a parent of your home directory"),
    ] {
        let tree = temp_tree(&format!("unbuilt-unsafe-{name}"));
        let root = tree.root.join("parent");
        let home = if parent { root.join("child") } else { root.clone() };
        std::fs::create_dir_all(&home).unwrap();
        let (mut wire, jobs, serving) = in_process_with(&tree.root.join("state"), |options| {
            options.home = Some(home.clone());
            options.env = Arc::new(|_: &str| None);
        });
        let root_text = root.to_str().unwrap();
        let reply = wire.request("ensure", json!({ "projectPath": root_text }));
        assert_eq!(reply["result"], json!({ "kind": "none", "unbuilt": { "root": root_text, "unsafe": reason } }), "{name}");
        assert!(!index_dir(&root).exists(), "{name}");
        wire.close();
        serving.join().unwrap();
        no_seed_or_cold_build(&jobs);
    }
}

#[test]
fn zit_no_auto_seed_preserves_worktrees() {
    // Only "1" disables the auto-seed (fork seed.ts:151-153): with "0" the unbuilt worktree is seeded from its sibling.
    for (name, knob) in [("abandoned", "1"), ("unbuilt", "1"), ("healthy", "1"), ("knob-off", "0")] {
        let (tree, source, target) = worktrees(&format!("no-auto-seed-{name}"));
        index(&source);
        match name {
            "abandoned" => abandoned(&target),
            "healthy" => index(&target),
            _ => {},
        }
        let home = tree.root.join("home");
        std::fs::create_dir(&home).unwrap();
        let (mut wire, jobs, serving) = in_process_with(&tree.root.join("state"), |options| {
            options.home = Some(home.clone());
            options.env = Arc::new(move |key| match key {
                "CCTING_NO_AUTO_SEED" => Some(knob.to_owned()),
                _ => None,
            });
        });
        let reply = wire.request("ensure", json!({ "projectPath": target.to_str().unwrap() }));
        match name {
            "abandoned" => {
                assert_eq!(reply["result"], json!({ "kind": "ready", "root": target.to_str().unwrap() }), "{name}");
                assert_eq!(metadata(&target, "fixture").as_deref(), Some("abandoned"), "{name}");
            }
            "unbuilt" => {
                assert_eq!(reply["result"], json!({ "kind": "none" }), "{name}");
                assert!(!index_dir(&target).exists(), "{name}");
            }
            "healthy" => {
                assert_eq!(reply["result"], json!({ "kind": "ready", "root": target.to_str().unwrap() }), "{name}");
                assert_eq!(metadata(&target, "fixture").as_deref(), Some("value"), "{name}");
            }
            "knob-off" => {
                let root = target.to_str().unwrap();
                assert!(reply["result"] == json!({ "kind": "ready", "root": root })
                    || reply["result"] == json!({ "kind": "building", "root": root }), "{name}: {reply}");
                assert!(jobs.wait_ended_ok("seed", root), "{name}");
            }
            _ => unreachable!(),
        }
        if matches!(name, "healthy" | "knob-off") {
            assert!(jobs.wait_ended_ok("catch-up", target.to_str().unwrap()), "{name}: {:?}", jobs.all());
        }
        wire.close();
        serving.join().unwrap();
        if knob == "1" {
            no_seed_or_cold_build(&jobs);
        }
    }
}

#[test]
fn zit_cold_build_requeues_when_the_selected_sibling_is_busy_at_copy() {
    use ::host_lock::writer::{writer_pid_path, WRITER_LOCK_FILE};

    let (tree, source, target) = worktrees("seed-busy-at-copy");
    let root = target.canonicalize().unwrap().to_string_lossy().into_owned();
    let start = format!(" job start cold-build {root}");
    let end = format!(" job end cold-build {root} ok");
    let (mut wire, jobs, serving) = in_process_with(&tree.root.join("state"), |opts| {
        let forward = opts.job_log.clone();
        opts.job_log = Arc::new(move |line| {
            if line.ends_with(&start) && !database_path(&source).exists() {
                index(&source);
                let writer = json!({ "pid": std::process::id(), "mode": "direct", "startedAt": 1 });
                std::fs::write(writer_pid_path(&source, WRITER_LOCK_FILE), writer.to_string()).unwrap();
            }
            forward(line);
        });
    });
    let reply = wire.request("ensure", json!({ "projectPath": root }));
    assert_eq!(reply["ok"], true, "{reply}");
    assert!(jobs.wait_for(|lines| lines.iter().filter(|line| line.ends_with(&end)).count() == 2), "{:?}", jobs.all());
    assert!(is_initialized(&target));
    assert_eq!(metadata(&target, "fixture"), None);
    assert!(!writer_pid_path(&target, WRITER_LOCK_FILE).exists());
    wire.close();
    serving.join().unwrap();
}

#[test]
fn zit_queued_cold_build_seeds_from_sibling_finished_before_start() {
    let (tree, blocker, target) = worktrees("seed-finished-while-queued");
    git(&target, &["worktree", "add", "-q", "--detach", "../sibling"]);
    let source = tree.root.join("sibling");
    index(&target);
    let target_root = std::fs::canonicalize(&target).unwrap().to_string_lossy().into_owned();
    let blocker_root = std::fs::canonicalize(&blocker).unwrap().to_string_lossy().into_owned();
    let source_root = std::fs::canonicalize(&source).unwrap().to_string_lossy().into_owned();
    let (send, _messages) = mpsc::channel();
    let jobs = Arc::new(JobLines::default());
    let mut opts = options(&tree.root.join("state"), send, jobs.clone());
    let logs = Arc::new(Mutex::new(Vec::<String>::new()));
    let captured = logs.clone();
    opts.log = Arc::new(move |line| captured.lock().unwrap().push(line.to_owned()));
    let (entered, started) = mpsc::channel();
    let (release, released) = mpsc::channel::<()>();
    let released = Mutex::new(released);
    let forward = opts.job_log.clone();
    let start = format!(" job start seed {blocker_root}");
    opts.job_log = Arc::new(move |line| {
        forward(line);
        if line.ends_with(&start) {
            let _ = entered.send(());
            let _ = released.lock().unwrap().recv_timeout(Duration::from_secs(60));
        }
    });
    let service = BuilderService::start(opts).unwrap();
    std::thread::scope(|scope| {
        let service_ref = &service;
        scope.spawn(move || service_ref.seed_worktree(Path::new(&blocker_root)));
        started.recv_timeout(Duration::from_secs(60)).unwrap();
        std::fs::remove_file(database_path(&target)).unwrap();
        let service_ref = &service;
        let root = target_root.clone();
        scope.spawn(move || service_ref.handle(::builder::BuilderRequest::Ensure {
            id: 1, project_path: root, anchor_root: None, folder: None,
        }));
        let queued = crate::builder_process_support::wait_until(|| service.queue_state().waiting.iter().any(|job| job.root == target_root && job.kind == ::builder::JobKind::ColdBuild));
        assert!(queued, "target cold build was not queued: {:?}", service.queue_state());
        index(&source);
        release.send(()).unwrap();
    });
    assert!(jobs.wait_for(|lines| lines.iter().any(|line| line.contains(" job end ") && line.contains(&target_root))));
    service.stop(Duration::from_secs(60));
    let expected = format!("Seeded the index of {target_root} from {source_root} (");
    let lines = logs.lock().unwrap().clone();
    assert!(lines.iter().any(|line| line.starts_with(&expected)), "{lines:?}");
    assert_eq!(metadata(&target, "fixture").as_deref(), Some("value"));
}

#[test]
fn zit_queued_explicit_init_seeds_from_sibling_finished_before_start() {
    let (tree, blocker, target) = worktrees("explicit-init-seed-finished-while-queued");
    git(&target, &["worktree", "add", "-q", "--detach", "../sibling"]);
    let source = tree.root.join("sibling");
    index(&target);
    let target_root = std::fs::canonicalize(&target).unwrap().to_string_lossy().into_owned();
    let blocker_root = std::fs::canonicalize(&blocker).unwrap().to_string_lossy().into_owned();
    let source_root = std::fs::canonicalize(&source).unwrap().to_string_lossy().into_owned();
    let (send, messages) = mpsc::channel();
    let jobs = Arc::new(JobLines::default());
    let mut opts = options(&tree.root.join("state"), send, jobs);
    let logs = Arc::new(Mutex::new(Vec::<String>::new()));
    let captured = logs.clone();
    opts.log = Arc::new(move |line| captured.lock().unwrap().push(line.to_owned()));
    let (entered, started) = mpsc::channel();
    let (release, released) = mpsc::channel::<()>();
    let released = Mutex::new(released);
    let forward = opts.job_log.clone();
    let start = format!(" job start seed {blocker_root}");
    opts.job_log = Arc::new(move |line| {
        forward(line);
        if line.ends_with(&start) {
            let _ = entered.send(());
            let _ = released.lock().unwrap().recv_timeout(Duration::from_secs(60));
        }
    });
    let service = BuilderService::start(opts).unwrap();
    let reply = std::thread::scope(|scope| {
        let service_ref = &service;
        scope.spawn(move || service_ref.seed_worktree(Path::new(&blocker_root)));
        started.recv_timeout(Duration::from_secs(60)).unwrap();
        std::fs::remove_file(database_path(&target)).unwrap();
        let service_ref = &service;
        let root = target_root.clone();
        scope.spawn(move || service_ref.handle(::builder::BuilderRequest::Init { id: 1, root, folder: None }));
        assert!(crate::builder_process_support::wait_until(|| service.queue_state().waiting.iter().any(|job| job.root == target_root && job.kind == ::builder::JobKind::ColdBuild)), "target cold build was not queued: {:?}", service.queue_state());
        index(&source);
        release.send(()).unwrap();
        loop {
            let line = messages.recv_timeout(Duration::from_secs(60)).unwrap();
            let value: serde_json::Value = serde_json::from_str(&line).unwrap();
            if value["id"] == 1 { break value; }
        }
    });
    assert_eq!(reply["ok"], true, "{reply}");
    let answer: ::builder::InitAnswer = serde_json::from_value(reply["result"].clone()).unwrap();
    assert!(matches!(answer, ::builder::InitAnswer::Built { .. }), "{answer:?}");
    let expected = format!("Seeded the index of {target_root} from {source_root} (");
    let lines = logs.lock().unwrap().clone();
    assert!(lines.iter().any(|line| line.starts_with(&expected)), "{lines:?}");
    assert_eq!(metadata(&target, "fixture").as_deref(), Some("value"));
    service.stop(Duration::from_secs(60));
    assert!(!::host_lock::writer::writer_pid_path(&target, ::host_lock::writer::WRITER_LOCK_FILE).exists());
}

#[test]
fn zit_seeded_worktree_catches_up_its_edit() {
    let cases: Vec<_> = ["ensure", "seedWorktree"].into_iter().map(|op| {
        (op, std::thread::spawn(move || {
            let tree = temp_tree(&format!("seed-catch-up-{op}"));
            let source = tree.root.join("source");
            let target = tree.root.join("target");
            std::fs::create_dir(&source).unwrap();
            git(&source, &["init", "-q"]);
            write(&source, "lib.rs", "pub fn fixture_one() {}\n");
            git(&source, &["add", "."]);
            git(&source, &["commit", "-q", "-m", "fixture"]);
            let logs = Arc::new(Mutex::new(Vec::<String>::new()));
            let (mut wire, jobs, serving) = in_process_with(&tree.root.join("state"), |options| {
                let logs = logs.clone();
                options.log = Arc::new(move |line: &str| logs.lock().unwrap().push(line.to_owned()));
            });
            let source_root = source.to_str().unwrap();
            assert_eq!(wire.request("ensure", json!({ "projectPath": source_root }))["ok"], true, "{op}");
            assert!(jobs.wait_ended_ok("cold-build", source_root), "{op}: source cold build: {:?}, {:?}", jobs.all(), logs.lock().unwrap());
            git(&source, &["worktree", "add", "-q", "--detach", "../target"]);
            write(&target, "lib.rs", "pub fn fixture_one() {}\npub fn seeded_worktree_marker() {}\n");
            let root = target.to_str().unwrap();
            assert_eq!(wire.request(op, json!({ "projectPath": root }))["ok"], true, "{op}");
            // Both requests hold the seeded root, and its catch-up follows the hold. The `ensure` row sends a second
            // `ensure` in place of the parity scenario's fresh status call
            // (`crates/tessera/tests/parity/scenarios/worktree-copy.sh:41-42`); the `seedWorktree` row waits for the
            // catch-up with no further request.
            if op == "ensure" {
                assert_eq!(wire.request("ensure", json!({ "projectPath": root }))["ok"], true, "{op}");
            }
            assert!(jobs.wait_ended_ok("catch-up", root), "{op}: catch-up did not end ok\njob lines: {:#?}\ndiagnostic lines: {:#?}", jobs.all(), logs.lock().unwrap());
            assert!(jobs.ended_ok("seed", root), "{op}: {:?}", jobs.all());
            assert!(!jobs.all().iter().any(|line| line.ends_with(&format!(" job start cold-build {root}"))), "{op}: {:?}", jobs.all());
            assert!(!Store::open_reader(&database_path(&target)).unwrap().nodes_by_name("seeded_worktree_marker").unwrap().is_empty(), "{op}: target missing edited symbol");
            assert!(Store::open_reader(&database_path(&source)).unwrap().nodes_by_name("seeded_worktree_marker").unwrap().is_empty(), "{op}: source contains target edit");
            wire.close();
            serving.join().unwrap();
            eprintln!("{op}: PASS");
        }))
    }).collect();
    let failed: Vec<_> = cases.into_iter().filter_map(|(op, case)| case.join().err().map(|_| op)).collect();
    assert!(failed.is_empty(), "failed cases: {failed:?}");
}

#[test]
fn zit_done15_seed_keeps_sibling_state_until_catch_up() {
    let (_tree, source, target) = worktrees("seed-state-before-catch-up");
    let vcs = ::repo_state::GitVcs::default();
    let options = ::index::IndexOptions { git: Some(&vcs), threads: 1, files_per_batch: 1, resolve: false, ..Default::default() };
    let source_head = git(&source, &["rev-parse", "HEAD"]);
    assert!(::index::build_project_index(&source, &database_path(&source), &options, Duration::ZERO, &mut |_| {}, None).unwrap().success);
    let source_store = Store::open_reader(&database_path(&source)).unwrap();
    let source_count = source_store.write_count().unwrap();
    assert_eq!(source_store.metadata(::index::INDEXED_AT_COMMIT_KEY).unwrap(), Some(source_head.clone()));
    assert_eq!(source_count, 1);
    source_store.close().unwrap();

    write(&target, "file.rs", "pub fn target_revision() {}\n");
    git(&target, &["add", "file.rs"]);
    git(&target, &["commit", "-q", "-m", "target edit"]);
    let target_head = git(&target, &["rev-parse", "HEAD"]);
    assert_ne!(source_head, target_head);

    seed_from_sibling(&target, &source, None, None).unwrap();
    let seeded = Store::open_reader(&database_path(&target)).unwrap();
    assert_eq!(seeded.metadata(::index::INDEXED_AT_COMMIT_KEY).unwrap(), Some(source_head));
    assert_eq!(seeded.write_count().unwrap(), source_count);
    seeded.close().unwrap();

    let result = ::index::sync_project_index(&target, &database_path(&target), &options, Duration::ZERO, &mut |_| {}, None).unwrap();
    assert!(result.success, "{result:?}");
    let caught_up = Store::open_reader(&database_path(&target)).unwrap();
    assert_eq!(caught_up.metadata(::index::INDEXED_AT_COMMIT_KEY).unwrap(), Some(target_head));
    assert_eq!(caught_up.write_count().unwrap(), source_count + 1);
    assert!(!caught_up.nodes_by_name("target_revision").unwrap().is_empty());
}

#[test]
fn zit_a_copy_names_the_siblings_revision_until_its_catch_up_finishes() {
    let cases: Vec<_> = ["fold", "whole-tree"].into_iter().map(|name| {
        (name, std::thread::spawn(move || {
            let (_tree, source, target) = worktrees(&format!("seed-mid-catch-up-{name}"));
            let vcs = ::repo_state::GitVcs::default();
            let options = ::index::IndexOptions { git: Some(&vcs), threads: 1, files_per_batch: 1, resolve: false, ..Default::default() };
            let source_head = git(&source, &["rev-parse", "HEAD"]);
            assert!(::index::build_project_index(&source, &database_path(&source), &options, Duration::ZERO, &mut |_| {}, None).unwrap().success, "{name}");
            let source_store = Store::open_reader(&database_path(&source)).unwrap();
            let source_count = source_store.write_count().unwrap();
            assert_eq!(source_store.metadata(::index::INDEXED_AT_COMMIT_KEY).unwrap(), Some(source_head.clone()), "{name}");
            source_store.close().unwrap();

            if name == "fold" {
                git(&target, &["checkout", "-q", "-b", "target-branch"]);
            }
            write(&target, "file.rs", "pub fn target_revision() {}\n");
            if name == "fold" {
                git(&target, &["add", "file.rs"]);
                git(&target, &["commit", "-q", "-m", "target edit"]);
            } else {
                // A changed scope selects the owned whole-tree path rather than a fold of the dirty file.
                write(&target, PROJECT_CONFIG_FILENAME, "{}\n");
            }
            let target_head = git(&target, &["rev-parse", "HEAD"]);
            assert_eq!(target_head == source_head, name == "whole-tree", "{name}");
            seed_from_sibling(&target, &source, None, None).unwrap();
            let db = database_path(&target);
            let store = Store::open_writer(&db).unwrap();
            assert_eq!(store.metadata(::index::INDEXED_AT_COMMIT_KEY).unwrap(), Some(source_head.clone()), "{name}: seeded revision");
            assert_eq!(store.write_count().unwrap(), source_count, "{name}: seeded count");
            let mut mid_job = None;
            let mut progress = |_: &::index::IndexProgress| {
                if mid_job.is_none() {
                    let reader = Store::open_reader(&db).unwrap();
                    let completion = reader.completion().unwrap();
                    if completion == ::store::IndexCompletion::Incomplete {
                        mid_job = Some((completion, reader.metadata(::index::INDEXED_AT_COMMIT_KEY).unwrap()));
                    }
                    reader.close().unwrap();
                }
            };
            let result = ::index::overlay::sync_base(&target, &store, &mut None, &vcs, &options, &mut progress, None).unwrap();
            assert!(result.success && !result.cancelled, "{name}: {result:?}");
            assert!(mid_job.is_some(), "{name}: no progress event observed an incomplete job");
            assert_eq!(mid_job, Some((::store::IndexCompletion::Incomplete, Some(source_head))), "{name}: mid-job revision");
            assert_eq!(store.completion().unwrap(), ::store::IndexCompletion::Complete, "{name}");
            assert_eq!(store.metadata(::index::INDEXED_AT_COMMIT_KEY).unwrap(), Some(target_head), "{name}");
            assert_eq!(store.write_count().unwrap(), source_count + 1, "{name}");
            store.close().unwrap();
            eprintln!("{name}: PASS");
        }))
    }).collect();
    let failed: Vec<_> = cases.into_iter().filter_map(|(name, case)| case.join().err().map(|_| name)).collect();
    assert!(failed.is_empty(), "failed cases: {failed:?}");
}

#[test]
fn zit_seed_skips_nearer_overlay_for_full_sibling() {
    let (tree, far, target) = worktrees("seed-skips-near-overlay");
    index(&far);
    let store = Store::open_writer(&database_path(&far)).unwrap();
    store.set_metadata("fixture", "far-full-index", 1).unwrap();
    store.close().unwrap();
    git(&far, &["worktree", "add", "-q", "--detach", "../near"]);
    let near = tree.root.join("near");
    write(&near, "file.rs", "fn second_commit() {}\n");
    git(&near, &["add", "file.rs"]);
    git(&near, &["commit", "-q", "-m", "second"]);
    let second = git(&near, &["rev-parse", "HEAD"]);
    git(&target, &["checkout", "-q", "--detach", &second]);
    drop(LayeredStore::create(&database_path(&near), Box::new(Store::open_reader(&database_path(&far)).unwrap())).unwrap());
    assert!(is_initialized(&near));

    let (mut wire, jobs, serving) = in_process(&tree.root.join("state"));
    let root = target.to_str().unwrap();
    let reply = wire.request("seedWorktree", json!({ "projectPath": root }));
    assert_eq!(reply["result"], json!({ "kind": "seeded", "root": root }));
    assert_eq!(metadata(&target, "fixture").as_deref(), Some("far-full-index"));
    assert!(jobs.wait_ended_ok("seed", root));
    assert!(jobs.wait_ended_ok("catch-up", root), "{:?}", jobs.all());
    wire.close();
    serving.join().unwrap();
}

#[test]
fn zit_ensure_cold_builds_when_only_sibling_index_is_overlay() {
    let (tree, source, target) = worktrees("seed-overlay-only");
    let base = tree.root.join("base");
    std::fs::create_dir(&base).unwrap();
    index(&base);
    drop(LayeredStore::create(&database_path(&source), Box::new(Store::open_reader(&database_path(&base)).unwrap())).unwrap());
    assert!(is_initialized(&source));

    let (mut wire, jobs, serving) = in_process(&tree.root.join("state"));
    let root = target.to_str().unwrap();
    let reply = wire.request("ensure", json!({ "projectPath": root }));
    assert!(!jobs.all().iter().any(|line| line.contains(" job start seed ")), "{:?}", jobs.all());
    assert_eq!(reply["result"], json!({ "kind": "building", "root": root }));
    assert!(jobs.wait_ended_ok("cold-build", root));
    assert!(jobs.all().iter().any(|line| line.ends_with(&format!(" job start cold-build {root}"))));
    wire.close();
    serving.join().unwrap();
}

#[test]
fn zit_ensure_cold_builds_when_sibling_overlay_is_another_version() {
    let (tree, source, target) = worktrees("seed-overlay-another-version");
    let base = tree.root.join("base");
    std::fs::create_dir(&base).unwrap();
    index(&base);
    drop(LayeredStore::create(&database_path(&source), Box::new(Store::open_reader(&database_path(&base)).unwrap())).unwrap());
    assert_eq!(rusqlite::Connection::open(database_path(&source)).unwrap().execute(
        "UPDATE \"_storagekit_migrations\" SET \"version\" = ?1 WHERE \"kit_id\" = ?2",
        rusqlite::params![STORE_SCHEMA_VERSION - 1, STORE_KIT_ID],
    ).unwrap(), 1);
    assert!(is_initialized(&source));
    assert!(matches!(Store::open_reader(&database_path(&source)),
        Err(::store::StoreError::SchemaVersion { found: 10, .. } | ::store::StoreError::OverlayNeedsBase { .. })));
    assert!(::store::Store::needs_rebuild(&database_path(&source)));

    let (mut wire, jobs, serving) = in_process(&tree.root.join("state"));
    let root = target.to_str().unwrap();
    let reply = wire.request("ensure", json!({ "projectPath": root }));
    assert_eq!(reply["result"], json!({ "kind": "building", "root": root }));
    assert!(!jobs.all().iter().any(|line| line.contains(" job start seed ")), "{:?}", jobs.all());
    assert!(jobs.wait_ended_ok("cold-build", root));
    wire.close();
    serving.join().unwrap();
}

#[test]
fn zit_abandoned_ensure_keeps_index_with_sibling() {
    let (tree, source, target) = worktrees("abandoned-ensure-keep");
    index(&source);
    abandoned(&target);
    let (mut wire, jobs, serving) = in_process(&tree.root.join("state"));
    let root = target.to_str().unwrap();
    let reply = wire.request("ensure", json!({ "projectPath": root }));
    assert_eq!(reply["result"], json!({ "kind": "ready", "root": root }));
    assert_eq!(metadata(&target, "fixture").as_deref(), Some("abandoned"));
    assert!(jobs.wait_ended_ok("catch-up", root), "{:?}", jobs.all());
    no_seed_or_cold_build(&jobs);
    wire.close();
    serving.join().unwrap();
}

#[test]
fn zit_abandoned_seed_worktree_keeps_index_with_sibling() {
    let (tree, source, target) = worktrees("abandoned-explicit-keep");
    index(&source);
    abandoned(&target);
    let (mut wire, jobs, serving) = in_process(&tree.root.join("state"));
    let root = target.to_str().unwrap();
    let reply = wire.request("seedWorktree", json!({ "projectPath": root }));
    assert_eq!(reply["result"], json!({ "kind": "alreadyIndexed", "root": root }));
    assert_eq!(metadata(&target, "fixture").as_deref(), Some("abandoned"));
    no_seed_or_cold_build(&jobs);
    wire.close();
    serving.join().unwrap();
}

#[test]
fn zit_abandoned_ensure_keeps_index_without_sibling() {
    let (tree, _source, target) = worktrees("abandoned-ensure-keep-no-sibling");
    abandoned(&target);
    let (mut wire, jobs, serving) = in_process(&tree.root.join("state"));
    let root = target.to_str().unwrap();
    let reply = wire.request("ensure", json!({ "projectPath": root }));
    assert_eq!(reply["result"], json!({ "kind": "ready", "root": root }));
    assert_eq!(metadata(&target, "fixture").as_deref(), Some("abandoned"));
    assert!(jobs.wait_ended_ok("catch-up", root), "{:?}", jobs.all());
    no_seed_or_cold_build(&jobs);
    wire.close();
    serving.join().unwrap();
}

#[test]
fn zit_abandoned_schemaless_ensure_replaces_index() {
    for has_sibling in [false, true] {
        let (tree, source, target) = worktrees(&format!("abandoned-schemaless-{has_sibling}"));
        if has_sibling { index(&source); }
        abandoned(&target);
        std::fs::write(database_path(&target), []).unwrap();
        let (mut wire, jobs, serving) = in_process(&tree.root.join("state"));
        let root = target.to_str().unwrap();
        let reply = wire.request("ensure", json!({ "projectPath": root }));
        let kind = if has_sibling { "seed" } else { "cold-build" };
        assert!(reply["result"] == json!({ "kind": "building", "root": root })
            || (has_sibling && reply["result"] == json!({ "kind": "ready", "root": root })), "{kind}: {reply}");
        assert!(jobs.wait_ended_ok(kind, root), "{kind}: {:?}", jobs.all());
        if has_sibling { assert_eq!(metadata(&target, "fixture").as_deref(), Some("value")); }
        wire.close();
        serving.join().unwrap();
    }
}

#[test]
fn zit_abandoned_seed_worktree_without_sibling_keeps_index() {
    let (tree, _source, target) = worktrees("abandoned-explicit-no-sibling");
    abandoned(&target);
    let (mut wire, jobs, serving) = in_process(&tree.root.join("state"));
    let reply = wire.request("seedWorktree", json!({ "projectPath": target.to_str().unwrap() }));
    assert_eq!(reply["result"], json!({ "kind": "alreadyIndexed", "root": target.to_str().unwrap() }));
    assert!(database_path(&target).is_file());
    assert_eq!(metadata(&target, "fixture").as_deref(), Some("abandoned"));
    assert_eq!(metadata(&target, ::index::INDEX_STATE_KEY).as_deref(), Some("indexing"));
    assert!(!jobs.all().iter().any(|line| line.contains(" job start ")));
    wire.close();
    serving.join().unwrap();
}

#[test]
fn zit_abandoned_root_another_process_rebuilds_is_kept() {
    let (tree, source, target) = worktrees("abandoned-rebuilding");
    index(&source);
    abandoned(&target);
    let other = TestChild(Command::new("sleep").arg("600").spawn().unwrap());
    let lock = ::host_lock::writer::writer_pid_path(&target, ::host_lock::writer::REBUILD_LOCK_FILE);
    std::fs::write(lock, json!({ "pid": other.0.id(), "mode": "rebuild" }).to_string()).unwrap();
    let (mut wire, jobs, serving) = in_process(&tree.root.join("state"));
    let root = target.to_str().unwrap();
    let reply = wire.request("ensure", json!({ "projectPath": root }));
    assert_eq!(reply["result"], json!({ "kind": "building", "root": root }));
    assert!(database_path(&target).is_file());
    assert_eq!(metadata(&target, "fixture").as_deref(), Some("abandoned"));
    no_seed_or_cold_build(&jobs);
    wire.close();
    serving.join().unwrap();
}

#[test]
fn zit_abandoned_plain_directory_is_kept() {
    let tree = temp_tree("abandoned-plain");
    let target = tree.root.join("plain");
    std::fs::create_dir(&target).unwrap();
    abandoned(&target);
    let (mut wire, jobs, serving) = in_process(&tree.root.join("state"));
    let root = target.to_str().unwrap();
    let reply = wire.request("ensure", json!({ "projectPath": root }));
    assert_eq!(reply["result"], json!({ "kind": "ready", "root": root }));
    assert!(database_path(&target).is_file());
    assert_eq!(metadata(&target, "fixture").as_deref(), Some("abandoned"));
    no_seed_or_cold_build(&jobs);
    wire.close();
    serving.join().unwrap();
}

#[test]
fn zit_abandoned_parent_index_is_kept() {
    let tree = temp_tree("abandoned-parent");
    let parent = tree.root.join("parent");
    std::fs::create_dir(&parent).unwrap();
    git(&parent, &["init", "-q"]);
    write(&parent, "file.rs", "fn fixture() {}\n");
    git(&parent, &["add", "."]);
    git(&parent, &["commit", "-q", "-m", "fixture"]);
    git(&parent, &["worktree", "add", "-q", "--detach", "wt"]);
    abandoned(&parent);
    let (mut wire, jobs, serving) = in_process(&tree.root.join("state"));
    let reply = wire.request("ensure", json!({ "projectPath": parent.join("wt").to_str().unwrap() }));
    assert_eq!(reply["result"], json!({ "kind": "ready", "root": parent.to_str().unwrap() }));
    assert_eq!(metadata(&parent, "fixture").as_deref(), Some("abandoned"));
    no_seed_or_cold_build(&jobs);
    wire.close();
    serving.join().unwrap();
}

#[test]
fn zit_seed_worktree_seeded_over_wire() {
    let (tree, source, target) = worktrees("seed-wire");
    index(&source);
    let state = tree.root.join("state");
    let (mut wire, jobs, serving) = in_process(&state);
    let root = target.to_str().unwrap();
    let reply = wire.request("seedWorktree", json!({ "projectPath": root }));
    assert_eq!(reply["ok"], true);
    assert_eq!(reply["result"], json!({ "kind": "seeded", "root": root }));
    assert!(is_initialized(&target));
    let record = registered_project_of(&state, &target).unwrap();
    assert_eq!(record.root, root);
    assert_ne!(record.flags & PROJECT_FLAG_SEEDED, 0);
    assert!(jobs.ended_ok("seed", root));
    assert!(!jobs.all().iter().any(|line| line.contains(" job start cold-build ")));
    // The held root queues a catch-up; stop gives a running job its grace to finish, then leaves it held.
    assert!(jobs.wait_ended_ok("catch-up", root), "{:?}", jobs.all());
    wire.close();
    serving.join().unwrap();
}

#[cfg(unix)]
#[test]
fn zit_poll_releases_seeded_hold_and_writer_when_database_disappears() {
    use crate::builder_process_support::{wait_for, writer_pid};

    let (tree, source, target) = worktrees("seed-lost-database");
    index(&source);
    let (send, _messages) = mpsc::channel();
    let jobs = Arc::new(JobLines::default());
    let service = BuilderService::start(options(&tree.root.join("state"), send, jobs.clone())).unwrap();
    let root = target.to_str().unwrap();
    assert_eq!(service.seed_worktree(&target), SeedOutcome::Seeded { root: root.into() });
    assert!(jobs.wait_ended_ok("catch-up", root), "{:?}", jobs.all());
    assert!(service.freshness(&target).is_some());
    assert_eq!(writer_pid(&target), Some(std::process::id()));
    std::fs::remove_file(database_path(&target)).unwrap();
    assert!(wait_for(|| service.freshness(&target).is_none() && writer_pid(&target).is_none()));
    service.stop(Duration::from_secs(60));
}

#[test]
fn zit_seed_worktree_already_indexed() {
    let (tree, _source, target) = worktrees("seed-already-indexed");
    index(&target);
    let (send, _messages) = mpsc::channel();
    let jobs = Arc::new(JobLines::default());
    let service = BuilderService::start(options(&tree.root.join("state"), send, jobs.clone())).unwrap();
    assert_eq!(service.seed_worktree(&target), SeedOutcome::AlreadyIndexed {
        root: target.to_str().unwrap().to_owned(),
    });
    assert!(!jobs.all().iter().any(|line| line.contains(" job start seed ")));
    service.stop(Duration::from_secs(60));
}

#[test]
fn zit_seed_worktree_no_indexed_sibling() {
    let (tree, _source, target) = worktrees("seed-no-sibling");
    let (send, _messages) = mpsc::channel();
    let jobs = Arc::new(JobLines::default());
    let service = BuilderService::start(options(&tree.root.join("state"), send, jobs.clone())).unwrap();
    assert_eq!(service.seed_worktree(&target), SeedOutcome::NoSibling);
    assert!(!jobs.all().iter().any(|line| line.contains(" job start cold-build ")));
    assert!(!is_initialized(&target));
    service.stop(Duration::from_secs(60));
}

#[test]
fn zit_seed_worktree_failed_over_wire() {
    let (tree, source, target) = worktrees("seed-failed");
    index(&source);
    std::fs::create_dir(index_dir(&target)).unwrap();
    let mut wal = database_path(&target).into_os_string();
    wal.push("-wal");
    let wal = PathBuf::from(wal);
    std::fs::create_dir(&wal).unwrap();
    assert!(is_initialized(&source));
    let (mut wire, jobs, serving) = in_process(&tree.root.join("state"));
    let reply = wire.request("seedWorktree", json!({ "projectPath": target.to_str().unwrap() }));
    assert_eq!(reply["ok"], true);
    assert_eq!(reply["result"]["kind"], "failed");
    assert!(reply["result"]["message"].as_str().is_some_and(|message| !message.is_empty()));
    assert!(jobs.all().iter().any(|line| line.contains(" job start seed ")));
    assert!(!jobs.all().iter().any(|line| line.contains(" job start cold-build ")));
    assert!(!is_initialized(&target));
    assert!(wal.is_dir());
    wire.close();
    serving.join().unwrap();
}

fn snapshot(dir: &Path) -> BTreeMap<std::ffi::OsString, Vec<u8>> {
    std::fs::read_dir(dir).unwrap().map(|entry| {
        let entry = entry.unwrap();
        (entry.file_name(), std::fs::read(entry.path()).unwrap())
    }).collect()
}

#[test]
fn rit_s124_seed_rejects_indexed_target_without_changing_any_target_files() {
    let root = temp_dir("seed-target-taken");
    let source = root.join("source");
    let target = root.join("target");
    std::fs::create_dir(&source).unwrap();
    std::fs::create_dir(&target).unwrap();
    for path in [&source, &target] {
        let store = Store::open_writer(&database_path(path)).unwrap();
        store.set_metadata("fixture", "value", 1).unwrap();
    }
    let dir = index_dir(&target);
    std::fs::write(dir.join("foreign"), b"foreign").unwrap();
    let before = index_folder_content(&dir);
    assert_eq!(seed_from_sibling(&target, &source, None, None), Err(SeedError::TargetTaken(target.clone())));
    assert_eq!(index_folder_content(&dir), before);
}

#[test]
fn rit_s124_seed_failure_keeps_preexisting_target_files() {
    let root = temp_dir("seed-failure-existing");
    let source = root.join("source");
    let target = root.join("target");
    std::fs::create_dir(&source).unwrap();
    std::fs::create_dir(&target).unwrap();
    let source_db = database_path(&source);
    std::fs::create_dir_all(source_db.parent().unwrap()).unwrap();
    std::fs::write(source_db, b"not a database").unwrap();
    let dir = index_dir(&target);
    std::fs::create_dir(&dir).unwrap();
    std::fs::write(dir.join(".gitignore"), b"user ignore").unwrap();
    std::fs::write(dir.join("foreign"), b"foreign").unwrap();
    let before = snapshot(&dir);
    assert!(seed_from_sibling(&target, &source, None, None).is_err());
    assert_eq!(snapshot(&dir), before);
}

#[test]
fn rit_s124_seed_failure_removes_new_empty_data_directory() {
    let root = temp_dir("seed-failure-new");
    let source = root.join("source");
    let target = root.join("target");
    std::fs::create_dir(&source).unwrap();
    std::fs::create_dir(&target).unwrap();
    let source_db = database_path(&source);
    std::fs::create_dir_all(source_db.parent().unwrap()).unwrap();
    std::fs::write(source_db, b"not a database").unwrap();
    assert!(seed_from_sibling(&target, &source, None, None).is_err());
    assert!(!index_dir(&target).exists());
}
