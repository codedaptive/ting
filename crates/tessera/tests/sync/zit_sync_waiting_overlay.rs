// codechi:test zit

use std::sync::{mpsc, Arc};
use std::time::Duration;

use ::builder::registry::{register_project_over, ProjectKind, RegisterOptions};
use ::builder::{BuilderRequest, BuilderService};
use ::repo_state::GitVcs;

use crate::builder_per_repo_runners::hold_cold_builds;
use crate::builder_process_support::{wait_until, LIMIT};
use crate::builder_service_support::{options, JobLines, EVENT_HANG_GUARD};
use crate::support::{git, temp_tree, write};

#[test]
fn zit_sync_on_an_overlay_without_a_layer_job_answers_at_once() {
    let tree = temp_tree("sync-waiting-overlay");
    let base = tree.root.join("base");
    let layer = tree.root.join("layer");
    let state = tree.root.join("state");
    write(&base, "file.rs", "pub fn base() {}\n");
    git(&base, &["init", "-q"]);
    git(&base, &["add", "."]);
    git(&base, &["commit", "-q", "-m", "fixture"]);
    git(&base, &["worktree", "add", "-q", "--detach", layer.to_str().unwrap(), "HEAD"]);
    register_project_over(&state, &layer, &RegisterOptions {
        base: Some(base.to_str().unwrap().into()), kind: Some(ProjectKind::Overlay), ..Default::default()
    }, &GitVcs::default()).unwrap();
    let root = layer.to_str().unwrap().to_owned();
    let base_root = base.to_str().unwrap().to_owned();
    let (send, messages) = mpsc::channel();
    let jobs = Arc::new(JobLines::default());
    let mut opts = options(&state, send, jobs.clone());
    let (starts, releases) = hold_cold_builds(&mut opts, &[base_root.clone()]);
    let service = BuilderService::start(opts).unwrap();
    service.handle(BuilderRequest::Ensure { id: 1, project_path: base_root.clone(), anchor_root: None, folder: None });
    starts.recv_timeout(EVENT_HANG_GUARD).unwrap();
    let (done, answer) = mpsc::channel();
    let (response, queued, held) = std::thread::scope(|scope| {
        scope.spawn(|| {
            service.handle(BuilderRequest::Sync { id: 2, root: root.clone(), folder: None });
            let _ = done.send(());
        });
        let response = answer.recv_timeout(Duration::from_secs(5)).is_ok();
        let queued = wait_until(|| service.queue_state().waiting.iter().any(|job| job.root == root));
        let held = !jobs.ended_ok("cold-build", &base_root);
        releases[0].send(()).unwrap();
        (response, queued, held)
    });
    assert!(response, "spec 226: sync waited for the base");
    assert!(queued, "spec 226: no layer job queued: {:?}", service.queue_state());
    assert!(held, "spec 226: base was not held");
    let reply = loop {
        let value: serde_json::Value = serde_json::from_str(&messages.recv_timeout(LIMIT).unwrap()).unwrap();
        if value["id"] == 2 { break value; }
    };
    assert_eq!(reply["ok"], false, "spec 226: {reply}");
    service.stop(LIMIT);
}
