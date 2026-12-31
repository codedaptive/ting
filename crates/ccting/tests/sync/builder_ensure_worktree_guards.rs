// codechi:test rit

use std::{path::{Path, PathBuf}, process::Command, sync::{mpsc, Arc}, time::Duration};
use serde_json::json;
use store::{location::{database_path, index_dir, is_initialized}, Store};
use ::builder::{BuilderRequest, BuilderService};

use crate::builder_service_support::{in_process, in_process_with, options, JobLines};
use crate::support::{git, temp_tree, write, TempTree};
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

fn no_cold_build(jobs: &JobLines) {
    assert!(!jobs.all().iter().any(|line| line.contains(" job start cold-build ")));
}

#[test]
fn zit_sensitive_root_with_sibling_keeps_schema_index() {
    for op in ["ensure"] {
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
        let root = std::fs::canonicalize(&target).unwrap().to_string_lossy().into_owned();
        let refusal = format!("Refusing to operate on sensitive directory: {root}");
        assert_eq!(reply["result"], json!({ "kind": "none", "unbuilt": { "root": root, "unsafe": refusal } }), "{op}");
        assert_eq!(metadata(&target, "fixture").as_deref(), Some("abandoned"), "{op}");
        wire.close();
        serving.join().unwrap();
        no_cold_build(&jobs);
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
            assert_eq!(reply["result"], json!({ "kind": "none", "unbuilt": { "root": root, "unsafe": "your home directory" } }), "{name}");
            assert!(!index_dir(&home).exists());
        }
        wire.close();
        serving.join().unwrap();
        no_cold_build(&jobs);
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
        no_cold_build(&jobs);
    }
}

#[test]
fn zit_no_auto_seed_preserves_worktrees() {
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
                assert!(jobs.wait_ended_ok("cold-build", root), "{name}");
            }
            _ => unreachable!(),
        }
        wire.close();
        serving.join().unwrap();
        if knob == "1" {
            no_cold_build(&jobs);
        }
    }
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
    no_cold_build(&jobs);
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
    no_cold_build(&jobs);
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
        assert_eq!(reply["result"], json!({ "kind": "building", "root": root }), "{reply}");
        assert!(jobs.wait_ended_ok("cold-build", root), "{:?}", jobs.all());
        assert_eq!(metadata(&target, "fixture"), None);
        wire.close();
        serving.join().unwrap();
    }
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
    no_cold_build(&jobs);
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
    no_cold_build(&jobs);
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
    no_cold_build(&jobs);
    wire.close();
    serving.join().unwrap();
}


#[cfg(unix)]
#[test]
fn zit_poll_releases_hold_and_writer_when_database_disappears() {
    use crate::builder_process_support::{wait_for, writer_pid};

    let (tree, _source, target) = worktrees("lost-database");
    index(&target);
    let (send, messages) = mpsc::channel();
    let jobs = Arc::new(JobLines::default());
    let service = BuilderService::start(options(&tree.root.join("state"), send, jobs.clone())).unwrap();
    let root = target.to_str().unwrap();
    service.handle(BuilderRequest::Ensure { id: 1, project_path: root.into(), anchor_root: None, folder: None });
    let reply = std::iter::from_fn(|| messages.recv_timeout(Duration::from_secs(60)).ok())
        .map(|line| serde_json::from_str::<serde_json::Value>(&line).unwrap())
        .find(|message| message["id"] == 1)
        .unwrap();
    assert_eq!(reply["result"], json!({ "kind": "ready", "root": root }));
    assert!(service.freshness(&target).is_some());
    assert_eq!(writer_pid(&target), Some(std::process::id()));
    std::fs::remove_file(database_path(&target)).unwrap();
    assert!(wait_for(|| service.freshness(&target).is_none() && writer_pid(&target).is_none()));
    service.stop(Duration::from_secs(60));
}







