// codechi:test zit
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::time::Instant;

use ::builder::{BuilderRequest, BuilderService, JobKind, Lane, Runner};
use crate::builder_process::IDLE_EXIT_MS;
use crate::builder_process_support::{client_options, spawn_builder, LIMIT};
use crate::builder_service_support::{options, JobLines, EVENT_HANG_GUARD};
use crate::support::{temp_tree, write, TempTree};
use crate::test_client::TestClient;

fn roots(tree: &TempTree, count: usize) -> Vec<String> {
    (0..count).map(|i| {
        let root = tree.root.join(format!("repo-{i}"));
        write(&root, "file.rs", "pub fn fixture() {}\n");
        std::fs::canonicalize(root).unwrap().to_string_lossy().into_owned()
    }).collect()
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



