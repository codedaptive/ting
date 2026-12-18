// codechi:test zit

use std::sync::{mpsc, Arc, Mutex};

use ::builder::registry::{register_project_over, ProjectKind, RegisterOptions};
use ::repo_state::GitVcs;
use ::store::{location::database_path, Store};
use serde_json::json;

use crate::builder_service_support::{in_process_with, EVENT_HANG_GUARD};
use crate::support::{git, temp_tree, write};

#[test]
fn zit_layer_build_waits_while_a_job_writes_its_base() {
    let tree = temp_tree("layer-waits-while-base-written");
    let base = tree.root.join("base");
    let layer = tree.root.join("layer");
    let state = tree.root.join("state");
    write(&base, "file.rs", "pub fn base() {}\n");
    git(&base, &["init", "-q"]);
    git(&base, &["add", "."]);
    git(&base, &["commit", "-q", "-m", "base"]);
    git(&base, &["worktree", "add", "-q", "--detach", layer.to_str().unwrap(), "HEAD"]);
    let vcs = GitVcs::default();
    let store = Store::open_writer(&database_path(&base)).unwrap();
    let opts = ::index::IndexOptions { git: Some(&vcs), ..Default::default() };
    assert!(::index::index_repo(&base, &store, &opts, &mut ::index::NoSearchSink, &mut |_| {}, None).unwrap().success);
    store.begin_index_job(1).unwrap();
    store.close().unwrap();
    register_project_over(&state, &layer, &RegisterOptions {
        base: Some(base.to_str().unwrap().into()), kind: Some(ProjectKind::Overlay), ..Default::default()
    }, &vcs).unwrap();
    let base_root = base.to_str().unwrap();
    let root = layer.to_str().unwrap();
    let (started, starts) = mpsc::channel();
    let (release, released) = mpsc::channel::<()>();
    let released = Mutex::new(released);
    let (mut wire, jobs, serving) = in_process_with(&state, |opts| {
        let start = format!(" job start catch-up {base_root}");
        let forward = opts.job_log.clone();
        opts.job_log = Arc::new(move |line| {
            forward(line);
            if line.ends_with(&start) {
                let _ = started.send(());
                let _ = released.lock().unwrap().recv_timeout(EVENT_HANG_GUARD);
            }
        });
    });
    wire.request("ensure", json!({"projectPath": base_root}));
    starts.recv_timeout(EVENT_HANG_GUARD).unwrap();
    let answer = wire.request("ensure", json!({"projectPath": root}));
    let mut states = Vec::new();
    for _ in 0..100 {
        let status = wire.request("layerState", json!({"root": root}));
        let failed = status["result"]["state"] == "failed";
        states.push(status);
        if failed { break; }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    let held_lines = jobs.all();
    release.send(()).unwrap();
    assert_eq!(answer["result"]["kind"], "building", "rule 10: {answer}, {held_lines:?}");
    for status in states {
        assert!(matches!(status["result"]["state"].as_str(), Some("queued" | "running")), "rule 10: {status}, {held_lines:?}");
    }
    assert!(!held_lines.iter().any(|line| line.contains(&format!(" job end catch-up {base_root}"))), "rule 10: {held_lines:?}");
    assert!(jobs.wait_ended_ok("catch-up", base_root), "rule 10: {:?}", jobs.all());
    let deadline = std::time::Instant::now() + EVENT_HANG_GUARD;
    let status = loop {
        let status = wire.request("layerState", json!({"root": root}));
        if status["result"]["state"] != "queued" && status["result"]["state"] != "running" {
            break status;
        }
        assert!(std::time::Instant::now() < deadline, "rule 10: {status}, {:?}", jobs.all());
        std::thread::sleep(std::time::Duration::from_millis(20));
    };
    assert_eq!(status["result"]["state"], "built", "rule 10: {status}, {:?}", jobs.all());
    let lines = jobs.all();
    assert!(!lines.iter().any(|line| line.contains(&format!(" job end open {root} failed")) || line.contains("is being written")), "rule 10: {lines:?}");
    wire.close();
    serving.join().unwrap();
}
