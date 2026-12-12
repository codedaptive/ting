// codechi:test zit
use super::queue_test_support::open_queue;
use super::{BuilderQueueError, JobKind};

#[test]
fn takes_only_the_running_job() {
    let (_dir, _clock, mut queue) = open_queue("take-running");
    let not_running = |id: &str| Err(BuilderQueueError::NotRunning { id: id.to_string() });
    assert_eq!(queue.take_running("nope"), not_running("nope"));
    let id = queue.enqueue(JobKind::Open, "/r", None, &[]).unwrap();
    queue.lease(crate::Runner::Second).unwrap();
    let cold = queue.enqueue(JobKind::ColdBuild, "/other", None, &[]).unwrap();
    queue.lease(crate::Runner::Main).unwrap();
    assert_eq!(queue.take_running("other"), not_running("other"));
    assert_eq!(queue.running.len(), 2);
    assert_eq!(queue.take_running(&cold).unwrap().id, cold);
    assert_eq!(queue.take_running(&id).unwrap().id, id);
    assert!(queue.running.is_empty());
}
