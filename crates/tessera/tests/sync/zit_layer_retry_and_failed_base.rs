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
    let commit = store.metadata(::index::INDEXED_AT_COMMIT_KEY).unwrap().unwrap();
    store.set_metadata(::index::INDEXED_AT_COMMIT_KEY, "0000000000000000000000000000000000000001", 1).unwrap();
    store.close().unwrap();
    let (send, messages) = mpsc::channel();
    let jobs = Arc::new(JobLines::default());
    let mut opts = options(&state, send, jobs.clone());
    opts.env = Arc::new(|name| (name == "CCTING_LAYER_JOBS").then(|| "1".into()));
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
    let status = || call(BuilderRequest::LayerState { id: 1, root: root.clone(), folder: None, ask: false });
    release.send(()).unwrap();
    assert!(jobs.wait_for(|lines| lines.iter().any(|line| line.contains(" job end open ") && line.contains(" failed:"))));
    assert!(wait_until(|| service.queue_state().running.is_empty()));
    let failed = status();
    assert_eq!(failed["state"], "failed");
    let store = Store::open_writer(&db).unwrap();
    store.set_metadata(::index::INDEXED_AT_COMMIT_KEY, &commit, 1).unwrap();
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
fn zit_layer_over_a_base_left_marked_waits_and_builds_after_the_base_sync_it_queues() {
    let tree = temp_tree("layer-marked-base");
    let base = tree.root.join("base");
    let layer = tree.root.join("layer");
    let state = tree.root.join("state");
    write(&base, "a.rs", "pub fn fixture() {}\n");
    git(&base, &["init", "-q"]);
    git(&base, &["add", "."]);
    git(&base, &["commit", "-q", "-m", "fixture"]);
    let base = fs::canonicalize(base).unwrap();
    let vcs = ::repo_state::GitVcs::default();
    let db = database_path(&base);
    let store = Store::open_writer(&db).unwrap();
    let opts = ::index::IndexOptions { git: Some(&vcs), ..Default::default() };
    assert!(::index::index_repo(&base, &store, &opts, &mut ::index::NoSearchSink, &mut |_| {}, None).unwrap().success);
    store.close().unwrap();
    git(&base, &["worktree", "add", "-q", "--detach", layer.to_str().unwrap(), "HEAD"]);
    register_project_over(&state, &layer, &RegisterOptions {
        base: Some(base.to_str().unwrap().into()), kind: Some(ProjectKind::Overlay), ..Default::default()
    }, &vcs).unwrap();
    let root = fs::canonicalize(layer).unwrap().to_str().unwrap().to_owned();
    let base = base.to_str().unwrap().to_owned();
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
    let base_for_gate = base.clone();
    opts.job_log = Arc::new(move |line| {
        forward(line);
        if line.ends_with(&format!(" job start catch-up {base_for_gate}"))
            || line.ends_with(&format!(" job start sync {base_for_gate}"))
        {
            let _ = gate.lock().unwrap().recv_timeout(EVENT_HANG_GUARD);
        }
    });
    let service = BuilderService::start(opts).unwrap();
    let call = |req| request(&service, &messages, req);
    let status = || call(BuilderRequest::LayerState { id: 1, root: root.clone(), folder: None, ask: false });
    assert_eq!(call(ensure(&root))["kind"], "building");
    let base_job = |line: &str| {
        line.ends_with(&format!(" job start catch-up {base}"))
            || line.ends_with(&format!(" job start sync {base}"))
    };
    assert!(wait_until(|| jobs.all().iter().any(|line| base_job(line))), "base sync was not queued: {:?}", jobs.all());
    let starts = || jobs.all().iter().filter(|line| line.ends_with(&format!(" job start open {root}"))).count();
    let starts_while_held = starts();
    let queued = status();
    let held_lines = jobs.all();
    let ends_while_held = held_lines.iter().filter(|line| line.ends_with(&format!(" job end open {root} ok"))).count();
    release.send(()).unwrap();
    assert_eq!(queued["state"], "queued");
    assert_eq!(held_lines.iter().filter(|line| line.ends_with(&format!(" job start open {root}"))).count(), starts_while_held);
    assert_eq!(held_lines.iter().filter(|line| base_job(line)).count(), 1);
    assert!(!held_lines.iter().any(|line| line.contains(" failed:")), "{held_lines:?}");
    assert!(wait_until(|| jobs.ended_ok("catch-up", &base) || jobs.ended_ok("sync", &base)));
    assert!(wait_until(|| jobs.all().iter().filter(|line| line.ends_with(&format!(" job end open {root} ok"))).count() == ends_while_held + 1));
    assert!(wait_until(|| status()["state"] == "built"));
    assert_eq!(starts(), starts_while_held + 1);
    assert_eq!(jobs.all().iter().filter(|line| base_job(line)).count(), 1);
    service.stop(EVENT_HANG_GUARD);
}

#[test]
fn zit_failed_first_base_build_without_database_retries_once_as_cold_build() {
    retry_failed_base(false);
}

#[test]
fn zit_failed_first_base_build_with_marked_database_queues_one_catch_up() {
    retry_failed_base(true);
}

fn retry_failed_base(marked: bool) {
    let tree = temp_tree(if marked { "ensure-marked-base" } else { "ensure-retry-base" });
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
    let before = jobs.all().len();
    if marked {
        let store = Store::open_writer(&db).unwrap();
        store.begin_index_job(1).unwrap();
        store.close().unwrap();
        assert_eq!(open()["kind"], "ready");
        assert!(jobs.wait_ended_ok("catch-up", root));
    } else {
        assert_eq!(open()["kind"], "building");
        assert!(jobs.wait_ended_ok("cold-build", root));
    }
    assert_eq!(open()["kind"], "ready");
    assert!(wait_until(|| {
        let queue = service.queue_state();
        queue.waiting.is_empty() && queue.running.is_empty()
    }));
    let lines = jobs.all();
    let starts = |kind: &str| {
        let suffix = format!(" job start {kind} {root}");
        lines[before..].iter().filter(|line| line.ends_with(&suffix)).count()
    };
    if marked {
        assert_eq!(starts("catch-up") + starts("sync"), 1);
        assert_eq!(starts("cold-build"), 0);
    } else {
        assert_eq!(starts("cold-build"), 1);
    }
    service.stop(EVENT_HANG_GUARD);
}
