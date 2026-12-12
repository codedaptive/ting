// codechi:test zit
use queuekit::QueueBackend;

use super::queue_test_support::open_queue;
use super::{BuilderQueueError, JobKind};

#[test]
fn finishes_the_running_job_and_frees_the_queue() {
    let (_dir, _clock, mut queue) = open_queue("complete");
    let a = queue.enqueue(JobKind::Sync, "/a", None, &[]).unwrap();
    let b = queue.enqueue(JobKind::Sync, "/b", None, &[]).unwrap();
    queue.lease(crate::Runner::Second).unwrap();
    queue.complete(&a).unwrap();
    let done: Vec<String> = queue.kit.backend().completed(None).unwrap().into_iter().map(|j| j.id.0).collect();
    assert_eq!(done, [a.clone()]);
    assert!(queue.state().running.is_empty());
    assert_eq!(queue.lease(crate::Runner::Second).unwrap().id, b);
    assert_eq!(queue.complete(&a), Err(BuilderQueueError::NotRunning { id: a }));
}
