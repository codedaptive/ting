// codechi:test zit

use ::builder::registry::{register_project_over, ProjectKind, RegisterOptions};
use ::repo_state::GitVcs;
use serde_json::json;

use crate::builder_service_support::in_process;
use crate::support::{git, temp_tree, write};

#[test]
fn zit_layer_over_a_base_with_no_index_queues_the_base_build_and_builds_after_it() {
    let tree = temp_tree("layer-over-unbuilt-base");
    let base = tree.root.join("base");
    let layer = tree.root.join("layer");
    let state = tree.root.join("state");
    write(&base, "file.rs", "pub fn base() {}\n");
    git(&base, &["init", "-q"]);
    git(&base, &["add", "."]);
    git(&base, &["commit", "-q", "-m", "base"]);
    git(&base, &["worktree", "add", "-q", "--detach", layer.to_str().unwrap(), "HEAD"]);
    register_project_over(&state, &layer, &RegisterOptions {
        base: Some(base.to_str().unwrap().into()), kind: Some(ProjectKind::Overlay), ..Default::default()
    }, &GitVcs::default()).unwrap();
    let root = layer.to_str().unwrap();
    let base_root = base.to_str().unwrap();
    let (mut wire, jobs, serving) = in_process(&state);
    let answer = wire.request("ensure", json!({"projectPath": root}));
    assert_eq!(answer["result"]["kind"], "building", "rule 10: {answer}");
    let status = wire.request("layerState", json!({"root": root}));
    assert_ne!(status["result"]["state"], "failed", "rule 10: {status}");
    assert!(jobs.wait_for(|lines| ["cold-build", "seed"].iter().any(|kind|
        lines.iter().any(|line| line.ends_with(&format!(" job end {kind} {base_root} ok"))))), "rule 10: {:?}", jobs.all());
    assert!(jobs.wait_ended_ok("open", root), "rule 10: {:?}", jobs.all());
    let lines = jobs.all();
    let base_end = lines.iter().position(|line| ["cold-build", "seed"].iter().any(|kind|
        line.ends_with(&format!(" job end {kind} {base_root} ok")))).unwrap();
    let layer_end = lines.iter().position(|line| line.ends_with(&format!(" job end open {root} ok"))).unwrap();
    assert!(base_end < layer_end, "rule 10: {lines:?}");
    assert!(!lines.iter().any(|line| line.contains("no index at") ||
        line.contains(&format!(" job end open {root} failed"))), "rule 10: {lines:?}");
    let answer = wire.request("ensure", json!({"projectPath": root}));
    assert_eq!(answer["result"]["kind"], "ready", "rule 10: {answer}");
    wire.close();
    serving.join().unwrap();
}
