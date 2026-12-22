// codechi:test zit
use std::sync::{mpsc, Arc, Mutex};
use ::builder::registry::{register_project_over, ProjectKind, RegisterOptions};
use ::builder::{BuilderRequest, BuilderService};
use crate::builder_process_support::LIMIT;
use crate::builder_service_support::{options, JobLines, EVENT_HANG_GUARD};
use crate::support::{git, temp_tree, write};

#[test]
fn two_overlays_of_one_repository_run_together() {
    let tree = temp_tree("two-overlays-at-once");
    let base = tree.root.join("base");
    write(&base, "file.rs", "pub fn fixture() {}\n");
    git(&base, &["init", "-q"]);
    git(&base, &["add", "."]);
    git(&base, &["commit", "-q", "-m", "fixture"]);
    let base = std::fs::canonicalize(base).unwrap();
    let vcs = ::repo_state::GitVcs::default();
    let store = ::store::Store::open_writer(&::store::location::database_path(&base)).unwrap();
    let opts = ::index::IndexOptions { git: Some(&vcs), ..Default::default() };
    assert!(::index::index_repo(&base, &store, &opts, &mut ::index::NoSearchSink, &mut |_| {}, None).unwrap().success);
    store.close().unwrap();
    let layers: Vec<_> = ["one", "two"].into_iter().map(|name| {
        let layer = tree.root.join(name);
        git(&base, &["worktree", "add", "-q", "--detach", layer.to_str().unwrap(), "HEAD"]);
        let layer = std::fs::canonicalize(layer).unwrap();
        register_project_over(&tree.root.join("state"), &layer, &RegisterOptions {
            base: Some(base.to_str().unwrap().into()), kind: Some(ProjectKind::Overlay), ..Default::default()
        }, &vcs).unwrap();
        layer
    }).collect();
    let (send, _messages) = mpsc::channel();
    let jobs = Arc::new(JobLines::default());
    let mut opts = options(&tree.root.join("state"), send, jobs.clone());
    opts.env = Arc::new(|name| (name == "CCTING_LAYER_JOBS").then(|| "2".into()));
    let (started, starts) = mpsc::channel();
    let (release, released) = mpsc::channel::<()>();
    let released = Mutex::new(released);
    let first = layers[0].to_str().unwrap().to_owned();
    let second = layers[1].to_str().unwrap().to_owned();
    let start = format!(" job start open {first}");
    let forward = opts.job_log.clone();
    opts.job_log = Arc::new(move |line| {
        forward(line);
        if line.ends_with(&start) {
            let _ = started.send(());
            let _ = released.lock().unwrap().recv_timeout(EVENT_HANG_GUARD);
        }
    });
    let service = BuilderService::start(opts).unwrap();
    std::thread::scope(|scope| {
        let service = &service;
        let root = &first;
        scope.spawn(move || service.handle(BuilderRequest::Ensure { id: 1, project_path: root.clone(), anchor_root: None, folder: None }));
        starts.recv_timeout(EVENT_HANG_GUARD).unwrap();
        let root = &second;
        scope.spawn(move || service.handle(BuilderRequest::Ensure { id: 2, project_path: root.clone(), anchor_root: None, folder: None }));
        assert!(jobs.wait_ended_ok("open", &second));
        assert!(!jobs.ended_ok("open", &first));
        release.send(()).unwrap();
    });
    assert!(jobs.wait_ended_ok("open", &first));
    service.stop(LIMIT);
}

#[test]
fn queue_place_counts_another_layers_waiting_job_for_the_last_slot() {
    let tree = temp_tree("layer-queue-place-shared-slot");
    let base = tree.root.join("base");
    write(&base, "file.rs", "pub fn fixture() {}\n");
    git(&base, &["init", "-q"]);
    git(&base, &["add", "."]);
    git(&base, &["commit", "-q", "-m", "fixture"]);
    let base = std::fs::canonicalize(base).unwrap();
    let vcs = ::repo_state::GitVcs::default();
    let store = ::store::Store::open_writer(&::store::location::database_path(&base)).unwrap();
    let opts = ::index::IndexOptions { git: Some(&vcs), ..Default::default() };
    assert!(::index::index_repo(&base, &store, &opts, &mut ::index::NoSearchSink, &mut |_| {}, None).unwrap().success);
    store.close().unwrap();
    let layers: Vec<_> = ["one", "two"].into_iter().map(|name| {
        let layer = tree.root.join(name);
        git(&base, &["worktree", "add", "-q", "--detach", layer.to_str().unwrap(), "HEAD"]);
        std::fs::canonicalize(layer).unwrap().to_str().unwrap().to_owned()
    }).collect();
    let register = |layer: &str| {
        register_project_over(&tree.root.join("state"), std::path::Path::new(layer), &RegisterOptions {
            base: Some(base.to_str().unwrap().into()), kind: Some(ProjectKind::Overlay), ..Default::default()
        }, &vcs).unwrap();
    };
    register(&layers[0]);
    let (send, messages) = mpsc::channel();
    let jobs = Arc::new(JobLines::default());
    let mut opts = options(&tree.root.join("state"), send, jobs.clone());
    opts.env = Arc::new(|name| (name == "CCTING_LAYER_JOBS").then(|| "1".into()));
    let (started, starts) = mpsc::channel();
    let (release, released) = mpsc::channel::<()>();
    let released = Mutex::new(released);
    let start = format!(" job start sync {}", layers[0]);
    let forward = opts.job_log.clone();
    opts.job_log = Arc::new(move |line| {
        forward(line);
        if line.ends_with(&start) {
            let _ = started.send(());
            let _ = released.lock().unwrap().recv_timeout(EVENT_HANG_GUARD);
        }
    });
    let service = BuilderService::start(opts).unwrap();
    service.handle(BuilderRequest::Ensure { id: 1, project_path: layers[0].clone(), anchor_root: None, folder: None });
    assert!(jobs.wait_ended_ok("open", &layers[0]));
    std::thread::scope(|scope| {
        let service_ref = &service;
        let root = &layers[0];
        scope.spawn(move || service_ref.handle(BuilderRequest::Sync { id: 2, root: root.clone(), folder: None }));
        starts.recv_timeout(EVENT_HANG_GUARD).unwrap();
        let service_ref = &service;
        let root = &layers[0];
        scope.spawn(move || service_ref.handle(BuilderRequest::Sync { id: 3, root: root.clone(), folder: None }));
        let deadline = std::time::Instant::now() + EVENT_HANG_GUARD;
        loop {
            let state = service.queue_state();
            if state.waiting.iter().any(|job| job.kind == ::builder::JobKind::Sync && job.root == layers[0]) { break; }
            assert!(std::time::Instant::now() < deadline, "first layer sync did not wait: {state:?}");
            std::thread::yield_now();
        }
        register(&layers[1]);
        let service_ref = &service;
        let root = &layers[1];
        scope.spawn(move || service_ref.handle(BuilderRequest::Ensure { id: 4, project_path: root.clone(), anchor_root: None, folder: None }));
        let deadline = std::time::Instant::now() + EVENT_HANG_GUARD;
        loop {
            let state = service.queue_state();
            if state.waiting.iter().any(|job| job.kind == ::builder::JobKind::Open && job.root == layers[1]) { break; }
            assert!(std::time::Instant::now() < deadline, "second layer open did not wait: {state:?} {:?}", jobs.all());
            std::thread::yield_now();
        }
        service.handle(BuilderRequest::QueuePlace { id: 5, root: layers[1].clone(), folder: None, ask: false });
        release.send(()).unwrap();
        starts.recv_timeout(EVENT_HANG_GUARD).unwrap();
        release.send(()).unwrap();
    });
    assert!(jobs.wait_ended_ok("open", &layers[1]));
    assert!(jobs.wait_for(|lines| lines.iter().filter(|line| line.ends_with(&format!(" job end sync {} ok", layers[0]))).count() == 2));
    let mut replies = Vec::new();
    while replies.len() < 5 {
        let value: serde_json::Value = serde_json::from_str(&messages.recv_timeout(EVENT_HANG_GUARD).unwrap()).unwrap();
        if value["id"].is_u64() { replies.push(value); }
    }
    assert!(replies.iter().all(|reply| reply["ok"] == true), "{replies:?}");
    let place = replies.iter().find(|reply| reply["id"] == 5).unwrap();
    assert_eq!(place["result"], serde_json::json!({"place": "queued", "jobsAhead": 1, "coldBuildsAhead": 0}));
    service.stop(LIMIT);
}
