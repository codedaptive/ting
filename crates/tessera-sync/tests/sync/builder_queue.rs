//! The builder queue on a real queue file in a temp state dir: the SYNC class before cold builds, coalesced syncs,
//! a leased job recovered by the next builder, and waiting jobs kept across a restart.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

use ::builder_queue::BuilderQueue;
use ::builder_queue::BuilderQueueError;
use ::builder_queue::JobKind;
use ::builder_queue::QueueClock;
use ::builder_queue::BUILDER_QUEUE_FILENAME;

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
fn a_leased_job_is_recovered_by_the_next_queue_after_the_first_is_dropped() {
    let state = temp_tree("queue-recover");
    let mut first = BuilderQueue::open(&state.root, clock()).unwrap();
    let cold = first.enqueue(JobKind::ColdBuild, "/repo", None, &[]).unwrap();
    assert_eq!(first.lease().unwrap().id, cold);
    let refused = BuilderQueue::open(&state.root, clock()).err();
    assert!(matches!(refused, Some(BuilderQueueError::Busy { .. })), "one builder at a time");
    drop(first);

    let mut second = BuilderQueue::open(&state.root, clock()).unwrap();
    let recovered = second.lease().unwrap();
    assert_eq!((recovered.id.as_str(), recovered.kind, recovered.root.as_str()), (cold.as_str(), JobKind::ColdBuild, "/repo"));
    second.complete(&cold).unwrap();
    drop(second);
    let mut third = BuilderQueue::open(&state.root, clock()).unwrap();
    assert!(third.lease().is_none(), "a completed job is not run again");
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    cases.check("a_small_sync_enqueued_after_a_cold_build_comes_out_first", move || {
        let state = temp_tree("queue-order");
        let mut queue = BuilderQueue::open(&state.root, clock()).unwrap();
        let cold = queue.enqueue(JobKind::ColdBuild, "/repo-a", None, &[]).unwrap();
        let sync = queue.enqueue(JobKind::WatchSync, "/repo-b", None, &["src/lib.rs".to_string()]).unwrap();
        let first = queue.lease().unwrap();
        assert_eq!((first.id.as_str(), first.kind), (sync.as_str(), JobKind::WatchSync));
        assert_eq!(first.paths, ["src/lib.rs"]);
        queue.complete(&sync).unwrap();
        assert_eq!(queue.lease().unwrap().id, cold);
        assert!(state.root.join(BUILDER_QUEUE_FILENAME).is_file());
    });

    cases.check("two_syncs_of_one_project_coalesce", move || {
        let state = temp_tree("queue-coalesce");
        let mut queue = BuilderQueue::open(&state.root, clock()).unwrap();
        let first = queue.enqueue(JobKind::Sync, "/repo", None, &[]).unwrap();
        let second = queue.enqueue(JobKind::Sync, "/repo", None, &[]).unwrap();
        assert_eq!(first, second);
        assert_eq!(queue.state().waiting.len(), 1);
        assert_eq!(queue.lease().unwrap().id, first);
        queue.complete(&first).unwrap();
        assert!(queue.lease().is_none(), "the shared job ran once");
    });

    cases.check("a_restart_keeps_the_waiting_jobs_in_their_order", move || {
        let state = temp_tree("queue-restart");
        let mut first = BuilderQueue::open(&state.root, clock()).unwrap();
        let cold = first.enqueue(JobKind::ColdBuild, "/a", None, &[]).unwrap();
        let open = first.enqueue(JobKind::Open, "/b", None, &[]).unwrap();
        let watch = first.enqueue(JobKind::WatchSync, "/b", None, &["x.rs".to_string(), "y.rs".to_string()]).unwrap();
        let before = first.state();
        drop(first);

        let mut second = BuilderQueue::open(&state.root, clock()).unwrap();
        assert_eq!(second.state(), before);
        let order: Vec<String> = std::iter::from_fn(|| {
            let job = second.lease()?;
            second.complete(&job.id).unwrap();
            Some(job.id)
        })
        .collect();
        assert_eq!(order, [open, watch, cold]);
    });
}
