// codechi:test zit

use std::sync::Arc;

use ::builder::registry::{register_project_over, ProjectKind, RegisterOptions};
use ::repo_state::GitVcs;
use serde_json::json;

use crate::builder_service_support::in_process_with;
use crate::support::{git, temp_tree, write};

#[test]
fn zit_finished_base_job_catches_up_a_held_stale_overlay() {
    let tree = temp_tree("base-job-catches-up-layer");
    let base = tree.root.join("base");
    let layer = tree.root.join("layer");
    let state = tree.root.join("state");
    write(&base, "a.rs", "pub fn before() {}\n");
    git(&base, &["init", "-q"]);
    git(&base, &["add", "."]);
    git(&base, &["commit", "-q", "-m", "before"]);
    git(&base, &["worktree", "add", "-q", "--detach", layer.to_str().unwrap(), "HEAD"]);
    register_project_over(&state, &layer, &RegisterOptions {
        base: Some(base.to_str().unwrap().into()), kind: Some(ProjectKind::Overlay), ..Default::default()
    }, &GitVcs::default()).unwrap();
    let base = std::fs::canonicalize(base).unwrap();
    let layer = std::fs::canonicalize(layer).unwrap();
    let base_root = base.to_str().unwrap();
    let root = layer.to_str().unwrap();
    let (mut wire, jobs, serving) = in_process_with(&state, |options| {
        let watch_options = options.watch_options.clone();
        options.watch_options = Arc::new(move || {
            let mut options = watch_options();
            options.watch.probe.env.get_or_insert_with(Default::default).insert("CCTING_NO_WATCH".into(), "1".into());
            options
        });
        options.env = Arc::new(|_| None);
    });
    assert_eq!(wire.request("ensure", json!({"projectPath": root}))["result"]["kind"], "building");
    assert!(jobs.wait_ended_ok("open", root), "{:?}", jobs.all());
    assert_eq!(wire.request("ensure", json!({"projectPath": base_root}))["result"]["kind"], "ready");
    write(&base, "a.rs", "pub fn after() {}\n");
    git(&base, &["add", "a.rs"]);
    git(&base, &["commit", "-q", "-m", "after"]);
    let before = jobs.all().len();
    assert_eq!(wire.request("catchUpStart", json!({"root": base_root}))["ok"], true);
    assert!(jobs.wait_for(|lines| lines[before..].iter().any(|line|
        line.ends_with(&format!(" job end catch-up {base_root} ok")))), "{:?}", jobs.all());
    assert!(jobs.wait_for(|lines| lines[before..].iter().any(|line|
        line.ends_with(&format!(" job end catch-up {root} ok")))), "{:?}", jobs.all());
    let lines = jobs.all();
    assert!(lines[before..].iter().any(|line| line.ends_with(&format!(" job start catch-up {root}"))), "{lines:?}");
    wire.close();
    serving.join().unwrap();
}
