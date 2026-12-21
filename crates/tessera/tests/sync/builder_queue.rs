// codechi:test rit
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

use ::builder::{BuilderQueue, BuilderQueueError, JobKind, Lane, QueueClock, Runner, BUILDER_QUEUE_FILENAME};
use crate::support::temp_tree;

struct HandClock(AtomicU64);

impl QueueClock for HandClock {
    fn now_ms(&self) -> u64 { self.0.load(Ordering::SeqCst) }
}

fn clock() -> Arc<HandClock> { Arc::new(HandClock(AtomicU64::new(1_000))) }

fn runner(root: &str) -> Runner { Runner { repo: root.into(), lane: Lane::Base, root: root.into(), folder: None } }

#[test]
fn a_sync_of_another_root_runs_beside_a_cold_build() {
    let state = temp_tree("queue-order");
    let mut queue = BuilderQueue::open(&state.root, clock()).unwrap();
    let cold = queue.enqueue(JobKind::ColdBuild, "/repo-a", None, &[]).unwrap();
    let sync = queue.enqueue(JobKind::WatchSync, "/repo-b", None, &["src/lib.rs".to_string()]).unwrap();
    assert_eq!(queue.lease(&runner("/repo-a")).unwrap().id, cold);
    let second = queue.lease(&runner("/repo-b")).unwrap();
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
    assert_eq!(queue.lease(&runner("/repo")).unwrap().id, first);
    queue.complete(&first).unwrap();
    assert!(queue.lease(&runner("/repo")).is_none());
}

#[test]
fn a_leased_job_is_recovered_by_the_next_queue_after_the_first_is_dropped() {
    let state = temp_tree("queue-recover");
    let mut first = BuilderQueue::open(&state.root, clock()).unwrap();
    let cold = first.enqueue(JobKind::ColdBuild, "/repo", None, &[]).unwrap();
    assert_eq!(first.lease(&runner("/repo")).unwrap().id, cold);
    assert!(matches!(BuilderQueue::open(&state.root, clock()).err(), Some(BuilderQueueError::Busy { .. })));
    drop(first);
    let mut second = BuilderQueue::open(&state.root, clock()).unwrap();
    let recovered = second.lease(&runner("/repo")).unwrap();
    assert_eq!((recovered.id.as_str(), recovered.kind, recovered.root.as_str()), (cold.as_str(), JobKind::ColdBuild, "/repo"));
    second.complete(&cold).unwrap();
    drop(second);
    let mut third = BuilderQueue::open(&state.root, clock()).unwrap();
    assert!(third.lease(&runner("/repo")).is_none());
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
    assert_eq!(second.lease(&runner("/a")).unwrap().id, cold);
    assert_eq!(second.lease(&runner("/b")).unwrap().id, open);
    second.complete(&open).unwrap();
    assert_eq!(second.lease(&runner("/b")).unwrap().id, watch);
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
    assert_eq!(queue.lease(&runner(&a)).unwrap().id, cold);
    let sync = queue.enqueue(JobKind::Sync, &a, None, &[]).unwrap();
    let seed = queue.enqueue_with_also_roots(JobKind::Seed, &b, None, &[], &[a.clone()]).unwrap();
    assert!(queue.lease(&runner(&a)).is_none());
    assert!(queue.lease(&runner(&b)).is_none());
    queue.complete(&cold).unwrap();
    assert_eq!(queue.lease(&runner(&a)).unwrap().id, sync);
    assert!(queue.lease(&runner(&b)).is_none());
    queue.complete(&sync).unwrap();
    assert_eq!(queue.lease(&runner(&b)).unwrap().id, seed);
}

#[test]
fn maintenance_waits_for_cold_builds_and_syncs() {
    let tree = temp_tree("queue-maintenance-priority");
    let mut queue = BuilderQueue::open(&tree.root, clock()).unwrap();
    let maintenance = queue.enqueue(JobKind::MaintainPins, "/a", None, &[]).unwrap();
    let cold = queue.enqueue(JobKind::ColdBuild, "/a", None, &[]).unwrap();
    let sync = queue.enqueue(JobKind::Sync, "/a", None, &[]).unwrap();
    assert_eq!(queue.lease(&runner("/a")).unwrap().id, cold);
    queue.complete(&cold).unwrap();
    assert_eq!(queue.lease(&runner("/a")).unwrap().id, sync);
    queue.complete(&sync).unwrap();
    assert_eq!(queue.lease(&runner("/a")).unwrap().id, maintenance);
}

#[test]
fn jobs_ahead_is_zero_for_the_first_waiter_in_each_folder_and_repository() {
    let tree = temp_tree("queue-jobs-ahead");
    let mut queue = BuilderQueue::open(&tree.root, clock()).unwrap();
    let running = queue.enqueue(JobKind::ColdBuild, "/a", None, &[]).unwrap();
    assert_eq!(queue.lease(&runner("/a")).unwrap().id, running);
    let last = queue.enqueue(JobKind::ColdBuild, "/a", Some("other"), &[]).unwrap();
    let first = queue.enqueue(JobKind::Open, "/a", None, &[]).unwrap();
    let unrelated = queue.enqueue(JobKind::Open, "/b", None, &[]).unwrap();
    for (id, expected) in [(&last, 0), (&first, 0), (&unrelated, 0)] {
        assert_eq!(queue.jobs_ahead(id), Some(expected), "{id}");
    }
}
