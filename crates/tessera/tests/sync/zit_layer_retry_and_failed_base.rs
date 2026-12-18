// codechi:test zit
use std::fs;
use std::sync::{mpsc, Arc, Mutex};

use ::builder::registry::{register_project_over, ProjectKind, RegisterOptions};
use ::builder::{BuilderRequest, BuilderService, JobKind};
use ::store::location::database_path;
use ::store::Store;
use serde_json::Value;

use crate::builder_process_support::wait_until;
use crate::builder_service_support::{options, JobLines, EVENT_HANG_GUARD};
use crate::support::{git, temp_tree, write};

fn request(service: &BuilderService, messages: &mpsc::Receiver<String>, req: BuilderRequest) -> Value {
    service.handle(req);
    loop {
        let value: Value = serde_json::from_str(&messages.recv_timeout(EVENT_HANG_GUARD).unwrap()).unwrap();
        if value["id"] == 1 {
            assert_eq!(value["ok"], true, "{value}");
            return value["result"].clone();
        }
    }
}

fn ensure(root: &str) -> BuilderRequest {
    BuilderRequest::Ensure { id: 1, project_path: root.into(), anchor_root: None, folder: None }
}

#[test]
fn zit_ensure_retries_a_failed_layer_once_and_keeps_the_failure_until_start() {
    let tree = temp_tree("ensure-retry-layer");
    let base = tree.root.join("base");
    write(&base, "a.rs", "pub fn fixture() {}\n");
    git(&base, &["init", "-q"]);
    git(&base, &["add", "."]);
    git(&base, &["commit", "-q", "-m", "fixture"]);
    let base = fs::canonicalize(base).unwrap();
    let state = tree.root.join("state");
    let vcs = ::repo_state::GitVcs::default();
    let db = database_path(&base);
    let store = Store::open_writer(&db).unwrap();
    let opts = ::index::IndexOptions { git: Some(&vcs), ..Default::default() };
    assert!(::index::index_repo(&base, &store, &opts, &mut ::index::NoSearchSink, &mut |_| {}, None).unwrap().success);
    store.close().unwrap();
    let overlay = |name: &str| {
        let path = tree.root.join(name);
        git(&base, &["worktree", "add", "-q", "--detach", path.to_str().unwrap(), "HEAD"]);
        let registration = RegisterOptions {
            base: Some(base.to_str().unwrap().into()), kind: Some(ProjectKind::Overlay), ..Default::default()
        };
        register_project_over(&state, &path, &registration, &vcs).unwrap();
        fs::canonicalize(path).unwrap().to_str().unwrap().to_owned()
    };
    let root = overlay("layer");
    let store = Store::open_writer(&db).unwrap();
    store.begin_index_job(1).unwrap();
    store.close().unwrap();
    let (send, messages) = mpsc::channel();
    let jobs = Arc::new(JobLines::default());
    let mut opts = options(&state, send, jobs.clone());
    opts.env = Arc::new(|_| None);
    let (release, gate) = mpsc::channel();
    let gate = Mutex::new(gate);
    let forward = opts.job_log.clone();
    opts.job_log = Arc::new(move |line| {
        forward(line);
        if line.contains(" job start open ") {
            let _ = gate.lock().unwrap().recv_timeout(EVENT_HANG_GUARD);
        }
    });
    let service = BuilderService::start(opts).unwrap();
    let call = |req| request(&service, &messages, req);
    let status = || call(BuilderRequest::LayerState { id: 1, root: root.clone(), folder: None });
    release.send(()).unwrap();
    assert!(jobs.wait_for(|lines| lines.iter().any(|line| line.contains(" job end open ") && line.contains(" failed:"))));
    assert!(wait_until(|| service.queue_state().running.is_empty()));
    let failed = status();
    assert_eq!(failed["state"], "failed");
    let store = Store::open_writer(&db).unwrap();
    store.finish_index_job(&Default::default(), &[], 1).unwrap();
    store.close().unwrap();
    let blocker = overlay("blocker");
    assert_eq!(call(ensure(&blocker))["kind"], "building");
    assert!(jobs.wait_for(|lines| lines.iter().any(|line| line.ends_with(&format!(" job start open {blocker}")))));
    for _ in 0..2 {
        assert_eq!(call(ensure(&root))["kind"], "building");
        assert_eq!(status(), failed);
        let queue = service.queue_state();
        assert_eq!(queue.waiting.iter().filter(|job| job.kind == JobKind::Open && job.root == root).count(), 1);
    }
    release.send(()).unwrap();
    let starts = || jobs.all().iter().filter(|line| line.ends_with(&format!(" job start open {root}"))).count();
    assert!(wait_until(|| starts() == 2));
    assert_eq!(status()["state"], "running");
    assert_eq!(call(ensure(&root))["kind"], "building");
    drop(release);
    assert!(jobs.wait_ended_ok("open", &root));
    assert!(wait_until(|| status()["state"] == "built"));
    assert_eq!(starts(), 2);
    service.stop(EVENT_HANG_GUARD);
}

#[test]
fn zit_next_open_after_failed_first_base_build_queues_one_catch_up() {
    let tree = temp_tree("ensure-retry-base");
    let root = tree.root.join("base");
    write(&root, "a.rs", "pub fn recovered() {}\n");
    let root = fs::canonicalize(root).unwrap();
    let db = database_path(&root);
    fs::create_dir_all(&db).unwrap();
    let (send, messages) = mpsc::channel();
    let jobs = Arc::new(JobLines::default());
    let mut opts = options(&tree.root.join("state"), send, jobs.clone());
    opts.env = Arc::new(|_| None);
    let service = BuilderService::start(opts).unwrap();
    let root = root.to_str().unwrap();
    let open = || request(&service, &messages, ensure(root));
    assert_eq!(open()["kind"], "building");
    assert!(jobs.wait_for(|lines| lines.iter().any(|line| line.contains(" job end cold-build ") && line.contains(" failed:"))));
    fs::remove_dir(&db).unwrap();
    assert_eq!(open()["kind"], "ready");
    assert!(jobs.wait_ended_ok("catch-up", root));
    assert_eq!(open()["kind"], "ready");
    assert!(wait_until(|| {
        let queue = service.queue_state();
        queue.waiting.is_empty() && queue.running.is_empty()
    }));
    let starts = jobs.all();
    assert_eq!(starts.iter().filter(|line| line.contains(" job start catch-up ") || line.contains(" job start sync ")).count(), 1);
    assert_eq!(starts.iter().filter(|line| line.contains(" job start cold-build ")).count(), 1);
    service.stop(EVENT_HANG_GUARD);
}
