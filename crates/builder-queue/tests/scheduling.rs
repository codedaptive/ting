//! Exercise scheduling and recovery against a durable queue and a clock the test controls.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

use ::repo_state::git::temp_dir;
use ::repo_state::git::test_dir::TestDir;
use builder_queue::{BuilderQueue, BuilderQueueError, JobKind::*, QueueClock};

/// A clock the test sets.
struct TestClock(AtomicU64);

impl TestClock {
    fn at(ms: u64) -> Arc<TestClock> {
        Arc::new(TestClock(AtomicU64::new(ms)))
    }

    fn set(&self, ms: u64) {
        self.0.store(ms, Ordering::SeqCst);
    }
}

impl QueueClock for TestClock {
    fn now_ms(&self) -> u64 {
        self.0.load(Ordering::SeqCst)
    }
}

/// A fresh state dir and a queue opened on it, with its clock at 1000 ms.
fn open_queue(name: &str) -> (TestDir, Arc<TestClock>, BuilderQueue) {
    let dir = temp_dir(&format!("queue-{name}"));
    let clock = TestClock::at(1_000);
    let queue = BuilderQueue::open(&dir, clock.clone()).unwrap();
    (dir, clock, queue)
}

use watch_sync::WatchSyncError;

#[test]
fn ready_work_is_fifo_within_priority_and_does_not_preempt() {
    let (_dir, _, mut q) = open_queue("priority");
    let first = q.enqueue(ColdBuild, "/busy", None, &[]).unwrap();
    assert_eq!(q.lease().unwrap().id, first);
    for kind in [MaintainCleanUp, ColdBuild, WatchSync, MaintainPins, Open, Seed, CatchUp, Sync] {
        q.enqueue(kind, "/root", None, &[]).unwrap();
    }
    assert!(q.lease().is_none());
    assert!(matches!(q.complete("wrong"), Err(BuilderQueueError::NotRunning { .. })));
    q.complete(&first).unwrap();
    let order = [WatchSync, Open, Seed, CatchUp, Sync, ColdBuild, MaintainCleanUp, MaintainPins];
    assert_eq!(q.state().waiting.iter().map(|j| j.kind).collect::<Vec<_>>(), order);
    for expected in order {
        let job = q.lease().unwrap();
        assert_eq!(job.kind, expected);
        q.complete(&job.id).unwrap();
    }
}

#[test]
fn only_waiting_full_syncs_of_the_same_root_and_folder_coalesce() {
    let (_dir, _, mut q) = open_queue("coalesce");
    let first = q.enqueue(Sync, "/a", None, &[]).unwrap();
    assert_eq!(q.enqueue(Sync, "/a", None, &[]).unwrap(), first);
    q.lease().unwrap();
    q.enqueue(Sync, "/a", None, &[]).unwrap();
    q.enqueue(Sync, "/a", Some("alternate"), &[]).unwrap();
    q.enqueue(Sync, "/b", None, &[]).unwrap();
    for _ in 0..2 {
        q.enqueue(WatchSync, "/a", None, &["file.rs".into()]).unwrap();
    }
    assert_eq!(q.state().waiting.len(), 5);
    assert_eq!(q.find_queued(|j| j.kind == Sync).unwrap().id, first);
    assert_ne!(q.find_waiting(|j| j.kind == Sync).unwrap().id, first);
}

#[test]
fn a_contended_catch_up_backs_off_without_blocking_ready_jobs() {
    let (_dir, clock, mut q) = open_queue("retry");
    let busy = WatchSyncError::LockUnavailable("busy".into());
    let mut id = q.enqueue(CatchUp, "/p", None, &[]).unwrap();
    for (attempt, delay) in [1, 2, 4, 8, 16, 30, 30].into_iter().enumerate() {
        let job = q.lease().unwrap();
        assert_eq!(job.id, id);
        assert_eq!(job.attempt, attempt as u32);
        id = q.fail(&id, &busy).unwrap().unwrap();
        let due = clock.now_ms() + delay * 1000;
        assert_eq!(q.ready_at(), Some(due));
        clock.set(due - 1);
        assert!(q.lease().is_none());
        let other = q.enqueue(ColdBuild, "/other", None, &[]).unwrap();
        assert_eq!(q.lease().unwrap().id, other);
        assert_eq!(q.fail(&other, &busy).unwrap(), None);
        clock.set(due);
    }
    assert_eq!(q.lease().unwrap().id, id);
    assert_eq!(q.fail(&id, &WatchSyncError::Failed("bad".into())).unwrap(), None);
    assert!(q.state().waiting.is_empty());
}

#[test]
fn reopening_reclaims_running_and_waiting_work_but_never_replays_done_rows() {
    let (dir, clock, mut q) = open_queue("reclaim");
    let done = q.enqueue(Sync, "/a", None, &[]).unwrap();
    q.lease().unwrap();
    q.complete(&done).unwrap();
    let source = dir.canonicalize().unwrap().to_str().unwrap().to_owned();
    let seed = q.enqueue_with_also_roots(Seed, "/b", Some("alt"), &[], &[source.clone()]).unwrap();
    q.lease().unwrap();
    let watch = q.enqueue(WatchSync, "/c", None, &["a.rs".to_owned()]).unwrap();
    assert_eq!(q.clean_up().unwrap(), 0);
    drop(q);
    let mut q = BuilderQueue::open(&dir, clock).unwrap();
    let job = q.lease().unwrap();
    assert_eq!(job.id, seed);
    assert_eq!(job.also_roots, [source]);
    assert_eq!(job.folder.as_deref(), Some("alt"));
    q.complete(&seed).unwrap();
    let job = q.lease().unwrap();
    assert_eq!(job.id, watch);
    assert_eq!(job.paths, ["a.rs"]);
    q.complete(&watch).unwrap();
    assert!(q.lease().is_none());
}

#[test]
fn closing_stops_intake_and_retries_but_preserves_waiting_work_for_the_next_owner() {
    let (dir, clock, mut q) = open_queue("close");
    assert!(matches!(BuilderQueue::open(&dir, clock.clone()), Err(BuilderQueueError::Busy { .. })));
    let id = q.enqueue(CatchUp, "/a", None, &[]).unwrap();
    q.lease().unwrap();
    let waiting = q.enqueue(Sync, "/b", None, &[]).unwrap();
    q.close();
    assert_eq!(q.enqueue(Sync, "/b", None, &[]), Err(BuilderQueueError::Stopping));
    assert_eq!(q.fail(&id, &WatchSyncError::LockUnavailable("busy".into())).unwrap(), None);
    assert!(q.ready_at().is_none() && q.lease().is_none());
    drop(q);
    let mut next = BuilderQueue::open(&dir, clock).unwrap();
    assert_eq!(next.lease().unwrap().id, waiting);
    assert!(next.state().waiting.is_empty());
}
