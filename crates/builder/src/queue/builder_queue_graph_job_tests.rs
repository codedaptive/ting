// codechi:test zit
use super::queue_test_support::{graph_target, open_queue};
use super::JobKind;

#[test]
fn the_graph_job_of_a_key_is_the_waiting_or_running_one() {
    let (_dir, _clock, mut queue) = open_queue("graph-job");
    let main = graph_target("/w", "main", "c1", None);
    assert_eq!(queue.graph_job(&main.key()), None, "nothing queued");
    queue.enqueue(JobKind::Sync, "/w", None, &[]).unwrap();
    assert_eq!(queue.graph_job(&main.key()), None, "a sync of the folder is not a graph job");
    let id = queue.enqueue_graph(&main, false, "/w").unwrap();
    assert_eq!(queue.graph_job(&main.key()), Some(id.clone()), "waiting");
    assert_eq!(queue.graph_job(&graph_target("/w", "main", "c2", None).key()), None, "another key");
    let sync = queue.lease_next().unwrap();
    queue.complete(&sync.id).unwrap();
    assert_eq!(queue.lease_next().unwrap().id, id);
    assert_eq!(queue.graph_job(&main.key()), Some(id.clone()), "running");
    queue.complete(&id).unwrap();
    assert_eq!(queue.graph_job(&main.key()), None, "finished");
}
