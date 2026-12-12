// codechi:test rit
//! The builder queue on a real queue file in a temp state dir: the SYNC class before cold builds, coalesced syncs,
//! a leased job recovered by the next builder, and waiting jobs kept across a restart.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

use ::builder::{BuildSize, BuilderQueue, Runner};
use ::builder::BuilderQueueError;
use ::builder::JobKind;
use ::builder::QueueClock;
use ::builder::BUILDER_QUEUE_FILENAME;

use crate::support::temp_tree;

/// A clock the test sets.
struct HandClock(AtomicU64);

impl QueueClock for HandClock {
    fn now_ms(&self) -> u64 {
        self.0.load(Ordering::SeqCst)
    }
}

fn clock() -> Arc<HandClock> {
    Arc::new(HandClock(AtomicU64::new(1_000)))
}

#[test]
fn a_sync_of_another_root_runs_beside_a_large_cold_build() {
    let state = temp_tree("queue-order");
    let mut queue = BuilderQueue::open(&state.root, clock()).unwrap();
    let cold = queue.enqueue(JobKind::ColdBuild, "/repo-a", None, &[]).unwrap();
    let sync = queue.enqueue(JobKind::WatchSync, "/repo-b", None, &["src/lib.rs".to_string()]).unwrap();
    assert_eq!(queue.lease(Runner::Main).unwrap().id, cold);
    let second = queue.lease(Runner::Second).unwrap();
    assert_eq!((second.id.as_str(), second.kind), (sync.as_str(), JobKind::WatchSync));
    assert_eq!(second.paths, ["src/lib.rs"]);
    assert_eq!(queue.state().running.iter().map(|job| &job.id).collect::<Vec<_>>(), [&cold, &sync]);
    assert!(state.root.join(BUILDER_QUEUE_FILENAME).is_file());
}

#[test]
fn two_syncs_of_one_project_coalesce() {
    let state = temp_tree("queue-coalesce");
    let mut queue = BuilderQueue::open(&state.root, clock()).unwrap();
    let first = queue.enqueue(JobKind::Sync, "/repo", None, &[]).unwrap();
    let second = queue.enqueue(JobKind::Sync, "/repo", None, &[]).unwrap();
    assert_eq!(first, second);
    assert_eq!(queue.state().waiting.len(), 1);
    assert_eq!(queue.lease(Runner::Second).unwrap().id, first);
    queue.complete(&first).unwrap();
    assert!(queue.lease(Runner::Second).is_none(), "the shared job ran once");
}

#[test]
fn a_leased_job_is_recovered_by_the_next_queue_after_the_first_is_dropped() {
    let state = temp_tree("queue-recover");
    let mut first = BuilderQueue::open(&state.root, clock()).unwrap();
    let cold = first.enqueue(JobKind::ColdBuild, "/repo", None, &[]).unwrap();
    assert_eq!(first.lease(Runner::Main).unwrap().id, cold);
    let refused = BuilderQueue::open(&state.root, clock()).err();
    assert!(matches!(refused, Some(BuilderQueueError::Busy { .. })), "one builder at a time");
    drop(first);

    let mut second = BuilderQueue::open(&state.root, clock()).unwrap();
    let recovered = second.lease(Runner::Main).unwrap();
    assert_eq!((recovered.id.as_str(), recovered.kind, recovered.root.as_str()), (cold.as_str(), JobKind::ColdBuild, "/repo"));
    second.complete(&cold).unwrap();
    drop(second);
    let mut third = BuilderQueue::open(&state.root, clock()).unwrap();
    assert!(third.lease(Runner::Main).is_none(), "a completed job is not run again");
}

#[test]
fn a_restart_keeps_the_waiting_jobs_in_their_order() {
    let state = temp_tree("queue-restart");
    let mut first = BuilderQueue::open(&state.root, clock()).unwrap();
    let cold = first.enqueue(JobKind::ColdBuild, "/a", None, &[]).unwrap();
    let open = first.enqueue(JobKind::Open, "/b", None, &[]).unwrap();
    let watch = first.enqueue(JobKind::WatchSync, "/b", None, &["x.rs".to_string(), "y.rs".to_string()]).unwrap();
    let before = first.state();
    drop(first);

    let mut second = BuilderQueue::open(&state.root, clock()).unwrap();
    assert_eq!(second.state(), before);
    assert_eq!(second.lease(Runner::Main).unwrap().id, cold);
    assert_eq!(second.lease(Runner::Second).unwrap().id, open);
    second.complete(&open).unwrap();
    assert_eq!(second.lease(Runner::Second).unwrap().id, watch);
    second.complete(&watch).unwrap();
    second.complete(&cold).unwrap();
}

#[test]
fn root_and_seed_source_are_exclusive_within_a_folder() {
    let tree = temp_tree("queue-root-holds");
    let a = tree.root.join("a");
    let b = tree.root.join("b");
    std::fs::create_dir_all(&a).unwrap();
    std::fs::create_dir_all(&b).unwrap();
    let a = std::fs::canonicalize(a).unwrap().to_string_lossy().into_owned();
    let b = std::fs::canonicalize(b).unwrap().to_string_lossy().into_owned();
    let mut queue = BuilderQueue::open(&tree.root, clock()).unwrap();
    let cold = queue.enqueue(JobKind::ColdBuild, &a, None, &[]).unwrap();
    assert_eq!(queue.lease(Runner::Main).unwrap().id, cold);
    let sync = queue.enqueue(JobKind::Sync, &a, None, &[]).unwrap();
    let seed = queue.enqueue_with_also_roots(JobKind::Seed, &b, None, &[], &[a.clone()]).unwrap();
    assert!(queue.lease(Runner::Second).is_none());
    let other_folder = queue.enqueue(JobKind::Sync, &a, Some("other"), &[]).unwrap();
    assert_eq!(queue.lease(Runner::Second).unwrap().id, other_folder);
    queue.complete(&other_folder).unwrap();
    assert!(queue.lease(Runner::Second).is_none());
    queue.complete(&cold).unwrap();
    assert_eq!(queue.lease(Runner::Second).unwrap().id, sync);
    queue.complete(&sync).unwrap();
    assert_eq!(queue.lease(Runner::Second).unwrap().id, seed);
}

#[test]
fn maintenance_waits_for_cold_builds_and_syncs() {
    let tree = temp_tree("queue-maintenance-priority");
    let mut queue = BuilderQueue::open(&tree.root, clock()).unwrap();
    let maintenance = queue.enqueue(JobKind::MaintainPins, "/maintenance", None, &[]).unwrap();
    let cold = queue.enqueue(JobKind::ColdBuild, "/a", None, &[]).unwrap();
    let sync = queue.enqueue(JobKind::Sync, "/b", None, &[]).unwrap();
    assert_eq!(queue.lease(Runner::Main).unwrap().id, cold);
    assert_eq!(queue.lease(Runner::Second).unwrap().id, sync);
    queue.complete(&cold).unwrap();
    assert!(queue.lease(Runner::Main).is_none());
    queue.complete(&sync).unwrap();
    assert_eq!(queue.lease(Runner::Main).unwrap().id, maintenance);
}

#[test]
fn large_builds_are_serial_and_small_builds_use_second_runner() {
    let tree = temp_tree("queue-build-sizes");
    let mut queue = BuilderQueue::open(&tree.root, clock()).unwrap();
    let first = queue.enqueue_cold_build("/a", None, BuildSize::Large).unwrap();
    let second = queue.enqueue_cold_build("/b", None, BuildSize::Large).unwrap();
    assert_eq!(queue.lease(Runner::Main).unwrap().id, first);
    assert!(queue.lease(Runner::Main).is_none());
    assert!(queue.lease(Runner::Second).is_none());
    let small = queue.enqueue_cold_build("/c", None, BuildSize::Small).unwrap();
    assert_eq!(queue.lease(Runner::Second).unwrap().id, small);
    queue.complete(&first).unwrap();
    assert_eq!(queue.lease(Runner::Main).unwrap().id, second);
}

#[test]
fn jobs_ahead_counts_only_the_waiting_jobs_runner() {
    let tree = temp_tree("queue-jobs-ahead");
    let mut queue = BuilderQueue::open(&tree.root, clock()).unwrap();
    let main_running = queue.enqueue(JobKind::ColdBuild, "/a", None, &[]).unwrap();
    let second_running = queue.enqueue(JobKind::Open, "/b", None, &[]).unwrap();
    assert_eq!(queue.lease(Runner::Main).unwrap().id, main_running);
    assert_eq!(queue.lease(Runner::Second).unwrap().id, second_running);
    let main_waiting = queue.enqueue(JobKind::ColdBuild, "/c", None, &[]).unwrap();
    let second_first = queue.enqueue(JobKind::Open, "/d", None, &[]).unwrap();
    let second_last = queue.enqueue(JobKind::WatchSync, "/e", None, &[]).unwrap();
    for (id, expected) in [(&main_waiting, 1), (&second_first, 1), (&second_last, 2)] {
        assert_eq!(queue.jobs_ahead(id), Some(expected), "{id}");
    }
}
