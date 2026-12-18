// codechi:test zit
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::time::Instant;

use ::builder::{BuildSize, BuilderQueue, BuilderRequest, BuilderService, InitAnswer, QueueClock, Runner, StandInMachine};

use crate::builder_process_support::{big_cold_build_fixture, LIMIT};
use crate::builder_service_support::{options, JobLines, EVENT_HANG_GUARD};
use crate::support::temp_tree;

fn reply(messages: &mpsc::Receiver<String>, id: u64) {
    loop {
        let line = messages.recv_timeout(EVENT_HANG_GUARD).expect("init reply");
        let value: serde_json::Value = serde_json::from_str(&line).unwrap();
        if value["id"] == id {
            assert_eq!(value["ok"], true, "{value}");
            let answer: InitAnswer = serde_json::from_value(value["result"].clone()).unwrap();
            assert!(matches!(answer, InitAnswer::Built { build, .. } if build.success));
            return;
        }
    }
}

fn cold_builds(cores: usize, memory: u64, measured: bool, parallel: bool) {
    let tree = temp_tree("parallel-cold-builds");
    let roots: Vec<String> = ["a", "b", "c"].into_iter().map(|name| {
        let path = tree.root.join(name);
        big_cold_build_fixture(&path);
        std::fs::canonicalize(path).unwrap().to_string_lossy().into_owned()
    }).collect();
    let machine = Arc::new(StandInMachine {
        cores: AtomicUsize::new(cores),
        available_memory: AtomicU64::new(memory),
        resident_memory: AtomicU64::new(1_073_741_824),
    });
    let (send, messages) = mpsc::channel();
    let jobs = Arc::new(JobLines::default());
    let mut opts = options(&tree.root.join("state"), send, jobs.clone());
    opts.machine = machine.clone();
    let (started, starts) = mpsc::channel();
    let (release_b, released_b) = mpsc::channel::<()>();
    let (release_c, released_c) = mpsc::channel::<()>();
    let released_b = Mutex::new(released_b);
    let released_c = Mutex::new(released_c);
    let forward = opts.job_log.clone();
    let starts_for = roots.clone();
    opts.job_log = Arc::new(move |line: &str| {
        forward(line);
        for (index, root) in starts_for.iter().enumerate() {
            if line.ends_with(&format!(" job start cold-build {root}")) {
                if index == 0 {
                    machine.resident_memory.store(3_221_225_472, Ordering::SeqCst);
                } else {
                    started.send(index).unwrap();
                    let gate = if index == 1 { &released_b } else { &released_c };
                    let _ = gate.lock().unwrap().recv_timeout(EVENT_HANG_GUARD);
                }
            }
        }
    });
    let service = BuilderService::start(opts).unwrap();
    std::thread::scope(|scope| {
        let release_b = release_b;
        let release_c = release_c;
        if measured {
            let root = roots[0].clone();
            let service = &service;
            scope.spawn(move || service.handle(BuilderRequest::Init { id: 1, root, folder: None }));
            reply(&messages, 1);
            assert!(jobs.wait_ended_ok("cold-build", &roots[0]));
        }
        let root = roots[1].clone();
        let service_ref = &service;
        scope.spawn(move || service_ref.handle(BuilderRequest::Init { id: 2, root, folder: None }));
        assert_eq!(starts.recv_timeout(EVENT_HANG_GUARD).unwrap(), 1);
        let root = roots[2].clone();
        let service_ref = &service;
        scope.spawn(move || service_ref.handle(BuilderRequest::Init { id: 3, root, folder: None }));
        if parallel {
            assert_eq!(starts.recv_timeout(EVENT_HANG_GUARD).unwrap(), 2);
            let lines = jobs.all();
            for root in &roots[1..] {
                assert!(lines.iter().any(|line| line.ends_with(&format!(" job start cold-build {root}"))));
                assert!(!lines.iter().any(|line| line.contains(&format!(" job end cold-build {root}"))));
            }
        } else {
            let deadline = Instant::now() + EVENT_HANG_GUARD;
            loop {
                let state = service.queue_state();
                if state.running.iter().any(|job| job.root == roots[1])
                    && state.waiting.iter().any(|job| job.root == roots[2]) {
                    break;
                }
                assert!(!jobs.all().iter().any(|line| line.ends_with(&format!(" job start cold-build {}", roots[2]))), "C started while B ran");
                assert!(Instant::now() < deadline, "C did not wait while B ran: {state:?}");
                std::thread::yield_now();
            }
        }
        release_b.send(()).unwrap();
        if !parallel {
            assert_eq!(starts.recv_timeout(EVENT_HANG_GUARD).unwrap(), 2);
        }
        reply(&messages, 2);
        release_c.send(()).unwrap();
        reply(&messages, 3);
        assert!(jobs.wait_ended_ok("cold-build", &roots[1]));
        assert!(jobs.wait_ended_ok("cold-build", &roots[2]));
        if !parallel {
            let lines = jobs.all();
            let b_end = lines.iter().position(|line| line.ends_with(&format!(" job end cold-build {} ok", roots[1]))).unwrap();
            let c_start = lines.iter().position(|line| line.ends_with(&format!(" job start cold-build {}", roots[2]))).unwrap();
            assert!(b_end < c_start, "{lines:?}");
        }
    });
    service.stop(LIMIT);
}

macro_rules! cold_build_case {
    ($name:ident, $cores:expr, $memory:expr, $measured:expr, $parallel:expr) => {
        #[test]
        fn $name() {
            cold_builds($cores, $memory, $measured, $parallel);
        }
    };
}
cold_build_case!(zit_two_cold_builds_run_together, 2, 8_589_934_592, true, true);
cold_build_case!(zit_one_core_bounds_cold_builds, 1, 8_589_934_592, true, false);
cold_build_case!(zit_available_memory_bounds_cold_builds, 2, 1_073_741_824, true, false);
cold_build_case!(zit_unmeasured_peak_bounds_cold_builds, 2, 8_589_934_592, false, false);

struct HandClock;
impl QueueClock for HandClock {
    fn now_ms(&self) -> u64 { 1_000 }
}

fn lease_beside_case(runner: Runner, next_root: &str, size: BuildSize, allowed: bool) {
    let tree = temp_tree("lease-beside");
    let mut queue = BuilderQueue::open(&tree.root, Arc::new(HandClock)).unwrap();
    let first = queue.enqueue_cold_build("/a", None, size).unwrap();
    assert_eq!(queue.lease(runner).unwrap().id, first);
    let next = queue.enqueue_cold_build(next_root, None, size).unwrap();
    assert_ne!(first, next);
    assert_eq!(queue.state().waiting.len(), 1);
    let leased = queue.lease_beside(runner, |_| true);
    assert_eq!(leased.as_ref().map(|job| job.id.as_str()), allowed.then_some(next.as_str()));
}

macro_rules! lease_case {
    ($name:ident, $runner:expr, $root:expr, $size:expr, $allowed:expr) => {
        #[test]
        fn $name() {
            lease_beside_case($runner, $root, $size, $allowed);
        }
    };
}
lease_case!(zit_lease_beside_different_roots, Runner::Main, "/b", BuildSize::Large, true);
lease_case!(zit_lease_beside_same_root_waits, Runner::Main, "/a", BuildSize::Large, false);
lease_case!(zit_lease_beside_second_runner_waits, Runner::Second, "/b", BuildSize::Small, false);
