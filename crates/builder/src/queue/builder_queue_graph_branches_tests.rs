// codechi:test zit
use super::queue_test_support::{graph_target, open_queue};
use super::JobKind;

#[test]
fn a_graph_jobs_branches_are_its_own_and_its_joined_ones_sorted_once_each() {
    let (_dir, _clock, mut queue) = open_queue("graph-branches");
    let id = queue.enqueue_graph(&graph_target("/w", "topic", "c1", None), false, "/w").unwrap();
    assert_eq!(queue.graph_branches(&id), ["topic"]);
    for branch in ["main", "topic", "alpha", "main"] {
        queue.enqueue_graph(&graph_target("/w", branch, "c1", None), false, "/w").unwrap();
    }
    assert_eq!(queue.graph_branches(&id), ["alpha", "main", "topic"]);
    let sync = queue.enqueue(JobKind::Sync, "/w", None, &[]).unwrap();
    assert!(queue.graph_branches(&sync).is_empty(), "not a graph job");
    assert!(queue.graph_branches("unknown").is_empty(), "no such job");
}
