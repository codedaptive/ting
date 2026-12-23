// codechi:test zit
use super::queue_test_support::open_queue;
use super::{JobKind, Lane, Runner};

#[test]
fn requeue_keeps_the_job_its_runner_and_its_base_for_existing_waiters() {
    let (_dir, _clock, mut queue) = open_queue("requeue");
    let runner = Runner { repo: "/repo".into(), lane: Lane::Overlay, root: "/layer".into(), folder: None };
    for kind in [JobKind::CatchUp, JobKind::Sync, JobKind::WatchSync, JobKind::ColdBuild] {
        let id = queue.enqueue(kind, "/layer", None, &[]).unwrap();
        queue.record_runners(vec![(id.clone(), "/layer".into(), runner.clone(), Some("/base".into()))]);
        let leased = queue.lease_checked(&runner, &Default::default()).unwrap();
        queue.requeue(&id).unwrap();
        assert!(queue.state().running.is_empty(), "{kind:?}");
        assert_eq!((queue.runners.get(&id), queue.bases.get(&id).map(String::as_str)), (Some(&runner), Some("/base")), "{kind:?}");
        assert_eq!(queue.lease_checked(&runner, &Default::default()).unwrap(), leased, "{kind:?}");
        queue.complete(&id).unwrap();
    }
}
