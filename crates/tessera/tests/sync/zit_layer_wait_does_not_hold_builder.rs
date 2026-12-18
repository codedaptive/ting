// codechi:test zit

use ::builder::registry::{register_project_over, ProjectKind, RegisterOptions};
use ::repo_state::GitVcs;
use ::store::{location::database_path, Store};
use serde_json::json;

use crate::builder_per_repo_runners::hold_cold_builds;
use crate::builder_service_support::{in_process_with, EVENT_HANG_GUARD};
use crate::support::{git, temp_tree, write};

#[test]
fn zit_layer_waiting_for_its_base_does_not_hold_the_overlay_builder() {
    let tree = temp_tree("layer-wait-does-not-hold-builder");
    let base = tree.root.join("base");
    let finished = tree.root.join("finished");
    let layer_a = tree.root.join("layer-a");
    let layer_b = tree.root.join("layer-b");
    let state = tree.root.join("state");
    write(&base, "file.rs", "pub fn base() {}\n");
    git(&base, &["init", "-q"]);
    git(&base, &["add", "."]);
    git(&base, &["commit", "-q", "-m", "fixture"]);
    for folder in [&finished, &layer_a, &layer_b] {
        git(&base, &["worktree", "add", "-q", "--detach", folder.to_str().unwrap(), "HEAD"]);
    }
    let vcs = GitVcs::default();
    register_project_over(&state, &layer_a, &RegisterOptions {
        base: Some(base.to_str().unwrap().into()), kind: Some(ProjectKind::Overlay), ..Default::default()
    }, &vcs).unwrap();
    let base_root = base.to_str().unwrap();
    let root_a = layer_a.to_str().unwrap();
    let root_b = layer_b.to_str().unwrap();
    let mut gate = None;
    let (mut wire, jobs, serving) = in_process_with(&state, |options| {
        gate = Some(hold_cold_builds(options, &[base_root.to_owned()]));
    });
    let (starts, releases) = gate.unwrap();
    let answer_a = wire.request("ensure", json!({"projectPath": root_a}));
    let started = starts.recv_timeout(EVENT_HANG_GUARD).is_ok();
    let store = Store::open_writer(&database_path(&finished)).unwrap();
    let opts = ::index::IndexOptions { git: Some(&vcs), ..Default::default() };
    assert!(::index::index_repo(&finished, &store, &opts, &mut ::index::NoSearchSink, &mut |_| {}, None).unwrap().success);
    store.close().unwrap();
    register_project_over(&state, &layer_b, &RegisterOptions {
        base: Some(finished.to_str().unwrap().into()), kind: Some(ProjectKind::Overlay), ..Default::default()
    }, &vcs).unwrap();
    let answer_b = wire.request("ensure", json!({"projectPath": root_b}));
    let completed_b = jobs.wait_ended_ok("open", root_b);
    let held_lines = jobs.all();
    releases[0].send(()).unwrap();
    assert!(started, "spec 58: {held_lines:?}");
    assert_eq!(answer_a["result"]["kind"], "building", "spec 58: {answer_a}");
    assert_eq!(answer_b["ok"], true, "spec 58: {answer_b}");
    assert!(completed_b, "spec 58: {held_lines:?}");
    assert!(!held_lines.iter().any(|line| line.contains(&format!(" job end cold-build {base_root}"))), "spec 58: {held_lines:?}");
    wire.close();
    serving.join().unwrap();
}
