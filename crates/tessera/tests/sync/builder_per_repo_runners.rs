// codechi:test zit
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::time::Instant;

use ::builder::registry::{register_project_over, ProjectKind, RegisterOptions};
use ::builder::{BuilderRequest, BuilderService, JobKind, Lane, Runner};
use crate::builder_process::IDLE_EXIT_MS;
use crate::builder_process_support::{client_options, spawn_builder, LIMIT};
use crate::builder_service_support::{options, JobLines, EVENT_HANG_GUARD};
use crate::support::{git, temp_tree, write, TempTree};
use crate::test_client::TestClient;

fn roots(tree: &TempTree, count: usize) -> Vec<String> {
    (0..count).map(|i| {
        let root = tree.root.join(format!("repo-{i}"));
        write(&root, "file.rs", "pub fn fixture() {}\n");
        std::fs::canonicalize(root).unwrap().to_string_lossy().into_owned()
    }).collect()
}

fn overlay(name: &str, indexed: bool) -> (TempTree, PathBuf, PathBuf) {
    let tree = temp_tree(name);
    let base = tree.root.join("base");
    write(&base, "file.rs", "pub fn fixture() {}\n");
    git(&base, &["init", "-q"]);
    git(&base, &["add", "."]);
    git(&base, &["commit", "-q", "-m", "fixture"]);
    let base = std::fs::canonicalize(base).unwrap();
    let layer = tree.root.join("layer");
    git(&base, &["worktree", "add", "-q", "--detach", layer.to_str().unwrap(), "HEAD"]);
    let layer = std::fs::canonicalize(layer).unwrap();
    let vcs = ::repo_state::GitVcs::default();
    if indexed {
        let store = ::store::Store::open_writer(&::store::location::database_path(&base)).unwrap();
        let opts = ::index::IndexOptions { git: Some(&vcs), ..Default::default() };
        assert!(::index::index_repo(&base, &store, &opts, &mut ::index::NoSearchSink, &mut |_| {}, None).unwrap().success);
        store.close().unwrap();
    }
    register_project_over(&tree.root.join("state"), &layer, &RegisterOptions {
        base: Some(base.to_str().unwrap().into()), kind: Some(ProjectKind::Overlay), ..Default::default()
    }, &vcs).unwrap();
    (tree, base, layer)
}

pub(crate) fn hold_cold_builds(opts: &mut ::builder::BuilderServiceOptions, roots: &[String]) -> (mpsc::Receiver<usize>, Vec<mpsc::Sender<()>>) {
    let (started, starts) = mpsc::channel();
    let mut releases = Vec::new();
    let gates: Vec<_> = roots.iter().map(|root| {
        let (release, released) = mpsc::channel::<()>();
        releases.push(release);
        (format!(" job start cold-build {root}"), AtomicBool::new(false), Mutex::new(released))
    }).collect();
    let forward = opts.job_log.clone();
    opts.job_log = Arc::new(move |line| {
        forward(line);
        for (i, (start, seen, gate)) in gates.iter().enumerate() {
            if line.ends_with(start) && !seen.swap(true, Ordering::SeqCst) {
                let _ = started.send(i);
                let _ = gate.lock().unwrap().recv_timeout(EVENT_HANG_GUARD);
            }
        }
    });
    (starts, releases)
}

fn init(service: &BuilderService, id: u64, root: &str) {
    service.handle(BuilderRequest::Init { id, root: root.into(), folder: None });
}

fn ensure(service: &BuilderService, id: u64, root: &Path) {
    service.handle(BuilderRequest::Ensure {
        id, project_path: root.to_str().unwrap().into(), anchor_root: None, folder: None,
    });
}

fn wait_for_start(jobs: &JobLines, kind: &str, root: &str) {
    assert!(jobs.wait_for(|lines| lines.iter().any(|line| line.ends_with(&format!(" job start {kind} {root}")))));
}

fn no_end(jobs: &JobLines, kind: &str, root: &str) {
    assert!(!jobs.all().iter().any(|line| line.contains(&format!(" job end {kind} {root}"))));
}

#[test]
fn zit_idle_builder_exits_with_code_three() {
    let tree = temp_tree("builder-process-idle-exit");
    let mut child = spawn_builder(&tree.root.join("state"), None, &[(IDLE_EXIT_MS, Path::new("200"))]);
    let deadline = Instant::now() + EVENT_HANG_GUARD;
    let status = loop {
        if let Some(status) = child.0.try_wait().unwrap() { break status; }
        assert!(Instant::now() < deadline, "builder did not exit idle");
        std::thread::yield_now();
    };
    assert_eq!(status.code(), Some(3));
}

#[test]
fn zit_client_starts_a_new_builder_on_demand_after_idle_exit() {
    let tree = temp_tree("builder-client-idle-exit");
    let first = tree.root.join("first");
    let second = tree.root.join("second");
    write(&first, "a.rs", "pub fn a() {}\n");
    write(&second, "b.rs", "pub fn b() {}\n");
    let mut options = client_options(&tree.root.join("state"), LIMIT);
    options.envs.push((IDLE_EXIT_MS.into(), "200".into()));
    let guard = TestClient::start(options);
    let client = guard.client.as_ref().unwrap();
    assert!(matches!(client.init(first.to_str().unwrap()).unwrap(), ::builder::InitAnswer::Built { build, .. } if build.success));
    let first_pid = client.pid().unwrap();
    let deadline = Instant::now() + EVENT_HANG_GUARD;
    while client.pid().is_some() {
        assert!(Instant::now() < deadline, "builder did not exit idle");
        std::thread::yield_now();
    }
    assert!(matches!(client.init(second.to_str().unwrap()).unwrap(), ::builder::InitAnswer::Built { build, .. } if build.success));
    assert_ne!(client.pid(), Some(first_pid));
    assert!(client.pid().is_some());
}

#[test]
fn zit_layer_cold_build_waits_for_its_unfinished_base() {
    let (tree, base, layer) = overlay("per-repo-layer-cold-wait", false);
    let base_root = base.to_str().unwrap().to_owned();
    let layer_root = layer.to_str().unwrap().to_owned();
    let (send, messages) = mpsc::channel();
    let jobs = Arc::new(JobLines::default());
    let mut opts = options(&tree.root.join("state"), send, jobs.clone());
    let (starts, releases) = hold_cold_builds(&mut opts, &[base_root.clone()]);
    let service = BuilderService::start(opts).unwrap();
    std::thread::scope(|scope| {
        let releases = releases;
        let service_ref = &service;
        let root = &base_root;
        scope.spawn(move || init(service_ref, 1, root));
        assert_eq!(starts.recv_timeout(EVENT_HANG_GUARD).unwrap(), 0);
        let deadline = Instant::now() + EVENT_HANG_GUARD;
        loop {
            let state = service.queue_state();
            if state.waiting.iter().any(|job| job.kind == JobKind::Open && job.root == layer_root) { break; }
            assert!(Instant::now() < deadline, "layer open did not wait: {state:?}");
            std::thread::yield_now();
        }
        let service_ref = &service;
        let root = &layer_root;
        scope.spawn(move || init(service_ref, 2, root));
        loop {
            let value: serde_json::Value = serde_json::from_str(&messages.recv_timeout(EVENT_HANG_GUARD).unwrap()).unwrap();
            if value["id"] == 2 {
                assert_eq!(value["ok"], false);
                assert_eq!(value["errorName"], "NotHeldError");
                let note = value["error"].as_str().unwrap();
                assert_eq!(note, format!("{layer_root} is not held by the index builder"));
                break;
            }
        }
        assert!(!jobs.all().iter().any(|line| line.ends_with(&format!(" job start open {layer_root}"))));
        service.handle(BuilderRequest::QueuePlace { id: 3, root: layer_root.clone(), folder: None, ask: false });
        loop {
            let value: serde_json::Value = serde_json::from_str(&messages.recv_timeout(EVENT_HANG_GUARD).unwrap()).unwrap();
            if value["id"] == 3 {
                assert_eq!((&value["result"]["place"], &value["result"]["jobsAhead"]), (&serde_json::json!("queued"), &serde_json::json!(0)));
                break;
            }
        }
        releases[0].send(()).unwrap();
        assert!(jobs.wait_ended_ok("cold-build", &base_root));
        assert!(jobs.wait_ended_ok("open", &layer_root));
        let lines = jobs.all();
        let base_end = lines.iter().position(|line| line.ends_with(&format!(" job end cold-build {base_root} ok"))).unwrap();
        let layer_start = lines.iter().position(|line| line.ends_with(&format!(" job start open {layer_root}"))).unwrap();
        assert!(base_end < layer_start, "{lines:?}");
    });
    service.stop(LIMIT);
}

#[test]
fn zit_cold_builds_of_two_repos_run_together() {
    let tree = temp_tree("per-repo-parallel");
    let roots = roots(&tree, 2);
    let (send, _messages) = mpsc::channel();
    let jobs = Arc::new(JobLines::default());
    let mut opts = options(&tree.root.join("state"), send, jobs.clone());
    let (starts, releases) = hold_cold_builds(&mut opts, &roots);
    let service = BuilderService::start(opts).unwrap();
    std::thread::scope(|scope| {
        let releases = releases;
        for (i, root) in roots.iter().enumerate() {
            let service = &service;
            scope.spawn(move || init(service, (i + 1) as u64, root));
        }
        let mut seen = vec![starts.recv_timeout(EVENT_HANG_GUARD).unwrap(), starts.recv_timeout(EVENT_HANG_GUARD).unwrap()];
        seen.sort();
        assert_eq!(seen, [0, 1]);
        for root in &roots { no_end(&jobs, "cold-build", root); }
        for release in releases { release.send(()).unwrap(); }
    });
    for root in &roots { assert!(jobs.wait_ended_ok("cold-build", root)); }
    service.stop(LIMIT);
}

#[test]
fn zit_overlay_open_finishes_while_same_repo_base_sync_is_held() {
    let (tree, base, layer) = overlay("per-repo-overlay", true);
    let base_root = base.to_str().unwrap().to_owned();
    let layer_root = layer.to_str().unwrap();
    let (send, _messages) = mpsc::channel();
    let jobs = Arc::new(JobLines::default());
    let mut opts = options(&tree.root.join("state"), send, jobs.clone());
    let (started, starts) = mpsc::channel();
    let (release, released) = mpsc::channel::<()>();
    let released = Mutex::new(released);
    let start = format!(" job start sync {base_root}");
    let forward = opts.job_log.clone();
    opts.job_log = Arc::new(move |line| {
        forward(line);
        if line.ends_with(&start) {
            let _ = started.send(());
            let _ = released.lock().unwrap().recv_timeout(EVENT_HANG_GUARD);
        }
    });
    let service = BuilderService::start(opts).unwrap();
    ensure(&service, 1, &base);
    service.handle(BuilderRequest::CaughtUp { id: 2, root: base_root.clone(), folder: None });
    std::thread::scope(|scope| {
        let service_ref = &service;
        let root = base_root.clone();
        scope.spawn(move || service_ref.handle(BuilderRequest::Sync { id: 3, root, folder: None }));
        starts.recv_timeout(EVENT_HANG_GUARD).unwrap();
        let service_ref = &service;
        let layer_ref = &layer;
        scope.spawn(move || ensure(service_ref, 4, layer_ref));
        wait_for_start(&jobs, "open", layer_root);
        assert!(jobs.wait_ended_ok("open", layer_root));
        no_end(&jobs, "sync", &base_root);
        release.send(()).unwrap();
    });
    assert!(jobs.wait_ended_ok("sync", &base_root));
    service.stop(LIMIT);
}

#[test]
fn zit_fourth_cold_build_waits_for_a_machine_slot() {
    let tree = temp_tree("per-repo-cap");
    let roots = roots(&tree, 5);
    let (send, messages) = mpsc::channel();
    let jobs = Arc::new(JobLines::default());
    let mut opts = options(&tree.root.join("state"), send, jobs.clone());
    let (starts, releases) = hold_cold_builds(&mut opts, &roots);
    let service = BuilderService::start(opts).unwrap();
    std::thread::scope(|scope| {
        let releases = releases;
        for i in 0..3 {
            let service = &service;
            let root = &roots[i];
            scope.spawn(move || init(service, (i + 1) as u64, root));
        }
        let mut seen = (0..3).map(|_| starts.recv_timeout(EVENT_HANG_GUARD).unwrap()).collect::<Vec<_>>();
        seen.sort();
        assert_eq!(seen, [0, 1, 2]);
        let service_ref = &service;
        let fourth = &roots[3];
        scope.spawn(move || init(service_ref, 4, fourth));
        let deadline = Instant::now() + EVENT_HANG_GUARD;
        loop {
            let state = service.queue_state();
            if state.waiting.iter().any(|job| job.kind == JobKind::ColdBuild && job.root == roots[3]) { break; }
            assert!(Instant::now() < deadline, "fourth build did not wait: {state:?}");
            std::thread::yield_now();
        }
        assert!(!jobs.all().iter().any(|line| line.ends_with(&format!(" job start cold-build {}", roots[3]))));
        let service_ref = &service;
        let fifth = &roots[4];
        scope.spawn(move || init(service_ref, 5, fifth));
        loop {
            let state = service.queue_state();
            if state.waiting.iter().any(|job| job.kind == JobKind::ColdBuild && job.root == roots[4]) { break; }
            assert!(Instant::now() < deadline, "fifth build did not wait: {state:?}");
            std::thread::yield_now();
        }
        service.handle(BuilderRequest::QueuePlace { id: 6, root: roots[4].clone(), folder: None, ask: false });
        loop {
            let value: serde_json::Value = serde_json::from_str(&messages.recv_timeout(EVENT_HANG_GUARD).unwrap()).unwrap();
            if value["id"] == 6 {
                assert_eq!(value["result"], serde_json::json!({"place": "queued", "jobsAhead": 0, "coldBuildsAhead": 1}));
                break;
            }
        }
        releases[0].send(()).unwrap();
        assert_eq!(starts.recv_timeout(EVENT_HANG_GUARD).unwrap(), 3);
        releases[1].send(()).unwrap();
        assert_eq!(starts.recv_timeout(EVENT_HANG_GUARD).unwrap(), 4);
        for release in &releases[2..] { release.send(()).unwrap(); }
    });
    for root in &roots { assert!(jobs.wait_ended_ok("cold-build", root)); }
    service.stop(LIMIT);
}

#[test]
fn zit_idle_repo_runner_ends_after_its_job() {
    let tree = temp_tree("per-repo-idle");
    let roots = roots(&tree, 1);
    let (send, _messages) = mpsc::channel();
    let jobs = Arc::new(JobLines::default());
    let mut opts = options(&tree.root.join("state"), send, jobs.clone());
    let (starts, releases) = hold_cold_builds(&mut opts, &roots);
    let service = BuilderService::start(opts).unwrap();
    std::thread::scope(|scope| {
        let releases = releases;
        let service = &service;
        let root = &roots[0];
        scope.spawn(move || init(service, 1, root));
        assert_eq!(starts.recv_timeout(EVENT_HANG_GUARD).unwrap(), 0);
        assert_eq!(service.runners(), vec![Runner { repo: roots[0].clone(), lane: Lane::Base, root: roots[0].clone(), folder: None }]);
        releases[0].send(()).unwrap();
    });
    assert!(jobs.wait_ended_ok("cold-build", &roots[0]));
    let deadline = Instant::now() + EVENT_HANG_GUARD;
    while !service.runners().is_empty() {
        assert!(Instant::now() < deadline, "runner did not end: {:?}", service.runners());
        std::thread::yield_now();
    }
    ensure(&service, 2, Path::new(&roots[0]));
    assert_eq!(service.runners(), vec![Runner { repo: roots[0].clone(), lane: Lane::Base, root: roots[0].clone(), folder: None }]);
    service.handle(BuilderRequest::Release { id: 3, root: roots[0].clone(), folder: None });
    let deadline = Instant::now() + EVENT_HANG_GUARD;
    while !service.runners().is_empty() {
        assert!(Instant::now() < deadline, "released runner did not end: {:?}", service.runners());
        std::thread::yield_now();
    }
    service.stop(LIMIT);
}

#[test]
fn zit_job_gate_holds_base_and_overlay_runners_until_file_exists() {
    let (tree, _base, layer) = overlay("per-repo-gate", true);
    let cold = roots(&tree, 1).remove(0);
    let layer_root = layer.to_str().unwrap();
    let gate = tree.root.join("gate");
    let (send, _messages) = mpsc::channel();
    let jobs = Arc::new(JobLines::default());
    let mut opts = options(&tree.root.join("state"), send, jobs.clone());
    let gate_value = gate.to_str().unwrap().to_owned();
    opts.env = Arc::new(move |name| (name == "CCTING_BUILDER_PROCESS_TEST_JOB_GATE").then(|| gate_value.clone()));
    let service = BuilderService::start(opts).unwrap();
    std::thread::scope(|scope| {
        let service_ref = &service;
        let cold_ref = &cold;
        scope.spawn(move || init(service_ref, 1, cold_ref));
        let service_ref = &service;
        let layer_ref = &layer;
        scope.spawn(move || ensure(service_ref, 2, layer_ref));
        wait_for_start(&jobs, "cold-build", &cold);
        wait_for_start(&jobs, "open", layer_root);
        no_end(&jobs, "cold-build", &cold);
        no_end(&jobs, "open", layer_root);
        std::fs::write(&gate, b"go").unwrap();
    });
    assert!(jobs.wait_ended_ok("cold-build", &cold));
    assert!(jobs.wait_ended_ok("open", layer_root));
    service.stop(LIMIT);
}

#[test]
fn zit_base_runner_syncs_while_its_cold_build_waits_for_a_slot() {
    let (tree, base, _layer) = overlay("per-repo-slot-skip", true);
    let sync = tree.root.join("plain-worktree");
    git(&base, &["worktree", "add", "-q", "--detach", sync.to_str().unwrap(), "HEAD"]);
    let sync = std::fs::canonicalize(sync).unwrap();
    crate::builder_process_support::index(&sync);
    let root = base.to_str().unwrap().to_owned();
    let sync_root = sync.to_str().unwrap().to_owned();
    let cold_roots = roots(&tree, 3);
    let (send, _messages) = mpsc::channel();
    let jobs = Arc::new(JobLines::default());
    let mut opts = options(&tree.root.join("state"), send, jobs.clone());
    let (starts, releases) = hold_cold_builds(&mut opts, &cold_roots);
    let service = BuilderService::start(opts).unwrap();
    ensure(&service, 1, &sync);
    service.handle(BuilderRequest::CaughtUp { id: 2, root: sync_root.clone(), folder: None });
    std::thread::scope(|scope| {
        let releases = releases;
        for (i, cold) in cold_roots.iter().enumerate() {
            let service_ref = &service;
            scope.spawn(move || init(service_ref, (i + 3) as u64, cold));
        }
        for _ in 0..3 { starts.recv_timeout(EVENT_HANG_GUARD).unwrap(); }
        let service_ref = &service;
        let index_root = root.clone();
        scope.spawn(move || service_ref.handle(BuilderRequest::Index { id: 6, root: index_root, folder: None, quiet: false }));
        let deadline = Instant::now() + EVENT_HANG_GUARD;
        loop {
            let state = service.queue_state();
            if state.waiting.iter().any(|job| job.kind == JobKind::ColdBuild && job.root == root) { break; }
            assert!(Instant::now() < deadline, "base build did not wait: {state:?}");
            std::thread::yield_now();
        }
        let service_ref = &service;
        let sync_target = sync_root.clone();
        scope.spawn(move || service_ref.handle(BuilderRequest::Sync { id: 7, root: sync_target, folder: None }));
        assert!(jobs.wait_ended_ok("sync", &sync_root));
        assert!(!jobs.all().iter().any(|line| line.ends_with(&format!(" job start cold-build {root}"))));
        for release in releases { release.send(()).unwrap(); }
    });
    assert!(jobs.wait_ended_ok("cold-build", &root));
    service.stop(LIMIT);
}

#[test]
fn zit_layer_waits_for_its_unfinished_base_but_not_another_repo() {
    let (tree, base, layer) = overlay("per-repo-unfinished-base", false);
    let (_other_tree, other_base, other_layer) = overlay("per-repo-finished-base", true);
    register_project_over(&tree.root.join("state"), &other_layer, &RegisterOptions {
        base: Some(other_base.to_str().unwrap().into()), kind: Some(ProjectKind::Overlay), ..Default::default()
    }, &::repo_state::GitVcs::default()).unwrap();
    let base_root = base.to_str().unwrap().to_owned();
    let layer_root = layer.to_str().unwrap();
    let other_root = other_layer.to_str().unwrap();
    let (send, _messages) = mpsc::channel();
    let jobs = Arc::new(JobLines::default());
    let mut opts = options(&tree.root.join("state"), send, jobs.clone());
    let (starts, releases) = hold_cold_builds(&mut opts, &[base_root.clone()]);
    let service = BuilderService::start(opts).unwrap();
    std::thread::scope(|scope| {
        let releases = releases;
        let service_ref = &service;
        let root = &base_root;
        scope.spawn(move || init(service_ref, 1, root));
        assert_eq!(starts.recv_timeout(EVENT_HANG_GUARD).unwrap(), 0);
        let service_ref = &service;
        let root = &layer;
        scope.spawn(move || ensure(service_ref, 2, root));
        let deadline = Instant::now() + EVENT_HANG_GUARD;
        loop {
            let state = service.queue_state();
            if state.waiting.iter().any(|job| job.root == layer_root) { break; }
            assert!(Instant::now() < deadline, "layer did not wait: {state:?}");
            std::thread::yield_now();
        }
        let service_ref = &service;
        let root = &other_layer;
        scope.spawn(move || ensure(service_ref, 3, root));
        wait_for_start(&jobs, "open", other_root);
        assert!(jobs.wait_ended_ok("open", other_root));
        assert!(!jobs.all().iter().any(|line| line.ends_with(&format!(" job start open {layer_root}"))), "rule 10: {:?}", jobs.all());
        no_end(&jobs, "cold-build", &base_root);
        releases[0].send(()).unwrap();
        assert!(jobs.wait_ended_ok("open", layer_root));
    });
    service.stop(LIMIT);
}
