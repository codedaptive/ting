use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use ::builder::{EnsureOutcome, InitAnswer, QueuePlace};
use ::builder_process::BuildEvent;
use ::store::location::{database_path, index_dir, GITIGNORE_CONTENT};
use ::store::{IndexCompletion, Store};
use serde_json::json;

use crate::builder_process_support::{client_options, LIMIT};
use crate::builder_service_support::{in_process, JobLines};
use crate::support::{git, temp_tree, write, TempTree};
use crate::test_client::TestClient;

fn worktrees(name: &str) -> (TempTree, PathBuf, PathBuf) {
    let tree = temp_tree(name);
    let source = tree.root.join("source");
    let target = tree.root.join("target");
    write(&source, "file.rs", "pub fn original() {}\n");
    git(&source, &["init", "-q"]);
    git(&source, &["add", "."]);
    git(&source, &["commit", "-q", "-m", "fixture"]);
    git(&source, &["worktree", "add", "-q", "--detach", target.to_str().unwrap()]);
    (tree, source, target)
}

fn built(reply: serde_json::Value) -> ::builder::BuildAnswer {
    assert_eq!(reply["ok"], true, "{reply}");
    let answer: InitAnswer = serde_json::from_value(reply["result"].clone()).unwrap();
    let InitAnswer::Built { build, schemaless_rebuilt } = answer else {
        panic!("expected Built: {answer:?}");
    };
    assert!(!schemaless_rebuilt);
    assert!(build.success);
    build
}

fn assert_job(jobs: &JobLines, root: &Path, expected: &str, forbidden: &str) {
    let root = root.to_str().unwrap();
    let lines = jobs.all();
    assert!(lines.iter().any(|line| line.ends_with(&format!(" job start {expected} {root}"))), "{lines:?}");
    assert!(!lines.iter().any(|line| line.ends_with(&format!(" job start {forbidden} {root}"))), "{lines:?}");
}

#[test]
fn zit_init_seeds_finished_sibling_and_waits_for_catch_up() {
    let (tree, source, target) = worktrees("init-seed-finished");
    let (mut wire, jobs, serving) = in_process(&tree.root.join("state"));
    built(wire.request("init", json!({"root": source.to_str().unwrap()})));
    assert_eq!(Store::open_reader(&database_path(&source)).unwrap().own_completion().unwrap(), IndexCompletion::Complete);
    write(&target, "file.rs", "pub fn changed_in_target() {}\n");

    let build = built(wire.request("init", json!({"root": target.to_str().unwrap()})));
    assert_job(&jobs, &target, "seed", "cold-build");
    let store = Store::open_reader(&database_path(&target)).unwrap();
    let counts = store.counts().unwrap();
    assert_eq!((build.files_indexed, build.nodes_created, build.edges_created), (counts.files, counts.nodes, counts.edges));
    assert!(!store.nodes_by_name("changed_in_target").unwrap().is_empty());
    assert!(store.nodes_by_name("original").unwrap().is_empty());
    assert!(index_dir(&target).is_dir());
    assert_eq!(std::fs::read_to_string(index_dir(&target).join(".gitignore")).unwrap(), GITIGNORE_CONTENT);
    wire.close();
    serving.join().unwrap();
}

fn cold_init_case(incomplete: bool) {
    let (tree, source, target) = worktrees(if incomplete { "init-incomplete-sibling" } else { "init-no-indexed-sibling" });
    let (mut wire, jobs, serving) = in_process(&tree.root.join("state"));
    if incomplete {
        built(wire.request("init", json!({"root": source.to_str().unwrap()})));
        wire.request("release", json!({"root": source.to_str().unwrap()}));
        let store = Store::open_writer(&database_path(&source)).unwrap();
        store.begin_index_job(1).unwrap();
        assert_eq!(store.own_completion().unwrap(), IndexCompletion::Incomplete);
        store.close().unwrap();
    }
    let build = built(wire.request("init", json!({"root": target.to_str().unwrap()})));
    assert_eq!(build.files_indexed, 1);
    assert_job(&jobs, &target, "cold-build", "seed");
    wire.close();
    serving.join().unwrap();
}

#[test]
fn zit_init_cold_builds_with_incomplete_sibling() {
    cold_init_case(true);
}

#[test]
fn zit_init_cold_builds_without_indexed_sibling() {
    cold_init_case(false);
}

#[test]
fn zit_index_remains_a_full_build_with_finished_sibling() {
    let (tree, source, target) = worktrees("index-with-sibling");
    let (mut wire, jobs, serving) = in_process(&tree.root.join("state"));
    built(wire.request("init", json!({"root": source.to_str().unwrap()})));
    built(wire.request("init", json!({"root": target.to_str().unwrap()})));
    let before = jobs.all().len();
    let reply = wire.request("index", json!({"root": target.to_str().unwrap(), "quiet": false}));
    assert_eq!(reply["ok"], true, "{reply}");
    let build: ::builder::BuildAnswer = serde_json::from_value(reply["result"].clone()).unwrap();
    assert!(build.success);
    let lines = jobs.all();
    let target = target.to_str().unwrap();
    assert!(lines[before..].iter().any(|line| line.ends_with(&format!(" job start cold-build {target}"))), "{lines:?}");
    assert!(!lines[before..].iter().any(|line| line.ends_with(&format!(" job start seed {target}"))), "{lines:?}");
    wire.close();
    serving.join().unwrap();
}

#[test]
fn zit_queued_init_reports_place_before_answer() {
    let tree = temp_tree("init-queued-place");
    let first = tree.root.join("first");
    let waiting = tree.root.join("waiting");
    let idle = tree.root.join("idle");
    write(&first, "file.rs", "pub fn first() {}\n");
    write(&waiting, "file.rs", "pub fn waiting() {}\n");
    write(&idle, "file.rs", "pub fn idle() {}\n");
    let mut options = client_options(&tree.root.join("state"), LIMIT);
    options.envs.push(("CCTING_BUILDER_COLD_BUILD_DELAY_MS".into(), "5000".into()));
    let guard = TestClient::start(options);
    let client = guard.client.as_ref().unwrap();
    let first = first.to_str().unwrap();
    let waiting = waiting.to_str().unwrap();
    assert_eq!(client.queue_place_in(idle.to_str().unwrap(), None).unwrap(), QueuePlace::NotQueued);
    assert_eq!(client.ensure(first, None), EnsureOutcome::Building { root: first.to_string() });
    let deadline = Instant::now() + Duration::from_secs(60);
    while client.queue_place_in(first, None).unwrap() != QueuePlace::Running {
        assert!(Instant::now() < deadline, "first build never started");
    }
    let mut places = Vec::new();
    let answer = client.init_in_with_events(waiting, None, &mut |event| {
        if let BuildEvent::Queued { jobs_ahead } = event {
            places.push(*jobs_ahead);
            if *jobs_ahead >= 1 {
                assert!(matches!(client.queue_place_in(waiting, None).unwrap(), QueuePlace::Queued { jobs_ahead } if jobs_ahead >= 1));
            }
        }
    }).unwrap();
    assert!(matches!(answer, InitAnswer::Built { build, schemaless_rebuilt: false } if build.success));
    assert!(places.iter().any(|ahead| *ahead >= 1), "{places:?}");
}
