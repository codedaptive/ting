// codechi:test zit

use std::path::Path;
use std::sync::{mpsc, Arc, Mutex};

use ::builder::registry::{register_project_over, ProjectKind, RegisterOptions};
use ::index::overlay::OVERLAY_BUILD_KEY;
use ::repo_state::GitVcs;
use ::store::{location::database_path, LayeredStore, Store};
use serde_json::json;

use crate::builder_service_support::{in_process_with, EVENT_HANG_GUARD};
use crate::support::{git, temp_tree, write};

#[test]
fn zit_layer_build_finishes_while_a_job_writes_its_base() {
    for (kind, job) in [(ProjectKind::Index, "catch-up"), (ProjectKind::Overlay, "open")] {
        build_while_held(kind, job);
    }
}

fn build_while_held(kind: ProjectKind, job: &str) {
    let tree = temp_tree("layer-builds-while-base-written");
    let repo = tree.root.join("repo");
    let layer = tree.root.join("layer");
    let state = tree.root.join("state");
    write(&repo, "file.rs", "pub fn base() {}\n");
    git(&repo, &["init", "-q"]);
    git(&repo, &["add", "."]);
    git(&repo, &["commit", "-q", "-m", "base"]);
    let vcs = GitVcs::default();
    let register = |root: &Path, base: &Path| {
        git(&repo, &["worktree", "add", "-q", "--detach", root.to_str().unwrap(), "HEAD"]);
        register_project_over(&state, root, &RegisterOptions {
            base: Some(base.to_str().unwrap().into()), kind: Some(ProjectKind::Overlay), ..Default::default()
        }, &vcs).unwrap();
    };
    let store = Store::open_writer(&database_path(&repo)).unwrap();
    let opts = ::index::IndexOptions { git: Some(&vcs), ..Default::default() };
    assert!(::index::index_repo(&repo, &store, &opts, &mut ::index::NoSearchSink, &mut |_| {}, None).unwrap().success);
    let overlay = tree.root.join("overlay");
    let (base, store) = if kind == ProjectKind::Overlay {
        register(&overlay, &repo);
        let parent = LayeredStore::create(&database_path(&overlay), Box::new(store)).unwrap();
        let commit = git(&repo, &["rev-parse", "HEAD"]);
        parent.finish_index_job(&Default::default(), &[(::index::INDEXED_AT_COMMIT_KEY, &commit)], 1).unwrap();
        let handle = parent.into_store();
        handle.set_metadata(OVERLAY_BUILD_KEY, "1", 2).unwrap();
        (&overlay, handle)
    } else {
        (&repo, store)
    };
    store.begin_index_job(3).unwrap();
    store.close().unwrap();
    let base_root = base.to_str().unwrap();
    let root = layer.to_str().unwrap();
    let (started, starts) = mpsc::channel();
    let (release, released) = mpsc::channel::<()>();
    let released = Mutex::new(released);
    let (mut wire, jobs, serving) = in_process_with(&state, |opts| {
        let start = format!(" job start {job} {base_root}");
        let forward = opts.job_log.clone();
        opts.job_log = Arc::new(move |line| {
            forward(line);
            if line.ends_with(&start) {
                let _ = started.send(());
                let _ = released.lock().unwrap().recv();
            }
        });
    });
    wire.request("ensure", json!({"projectPath": base_root}));
    starts.recv_timeout(EVENT_HANG_GUARD).unwrap();
    register(&layer, base);
    let answer = wire.request("ensure", json!({"projectPath": root}));
    let layer_finished = jobs.wait_ended_ok("open", root);
    let held_lines = jobs.all();
    let status = wire.request("layerState", json!({"root": root}));
    release.send(()).unwrap();
    let base_finished = jobs.wait_ended_ok(job, base_root);
    wire.close();
    serving.join().unwrap();
    assert!(matches!(answer["result"]["kind"].as_str(), Some("building" | "ready")), "{answer}");
    assert!(layer_finished, "layer must finish while base {job} is held: {held_lines:?}");
    assert_eq!(status["result"]["state"], "built", "{status}");
    assert!(!held_lines.iter().any(|line| line.contains(&format!(" job end {job} {base_root}"))), "{held_lines:?}");
    assert!(base_finished, "{job} {base_root}");
}
