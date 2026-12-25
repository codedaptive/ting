// codechi:test zit
use queuekit::QueueBackend;

use super::queue_test_support::{graph_target, open_queue};
use super::{BuilderQueueError, JobKind, QueuedJob};

#[test]
fn a_graph_is_queued_once_by_its_key_and_another_branch_joins_it() {
    for (root_from_nothing, kind) in [(false, JobKind::PrepareGraph), (true, JobKind::BuildRootGraph)] {
        let (_dir, _clock, mut queue) = open_queue(&format!("enqueue-graph-{root_from_nothing}"));
        let main = graph_target("/w", "main", "c1", Some("p"));
        let id = queue.enqueue_graph(&main, root_from_nothing).unwrap();
        let expected = QueuedJob {
            id: id.clone(),
            kind,
            root: "/w".into(),
            folder: None,
            paths: vec![],
            also_roots: vec![],
            attempt: 0,
            not_before_ms: 0,
            graph: Some(main.clone()),
        };
        assert_eq!(queue.state().waiting, [expected], "{kind:?}");
        let rows = |queue: &super::BuilderQueue| queue.kit.backend().in_flight().unwrap().len();
        for (label, target, rows_after) in [
            ("same branch again", main.clone(), 1),
            ("another branch joins", graph_target("/w", "topic", "c1", Some("p")), 2),
            ("the joined branch again", graph_target("/other", "topic", "c1", Some("p")), 2),
        ] {
            assert_eq!(queue.enqueue_graph(&target, root_from_nothing).unwrap(), id, "{kind:?}: {label}");
            assert_eq!(rows(&queue), rows_after, "{kind:?}: {label}");
            assert_eq!(queue.state().waiting.len(), 1, "{kind:?}: {label}");
        }
        assert_ne!(queue.enqueue_graph(&graph_target("/w", "main", "c2", Some("p")), root_from_nothing).unwrap(), id);
        assert_eq!(queue.state().waiting.len(), 2, "{kind:?}: another commit is another job");
    }
}

#[test]
fn a_running_graph_job_is_the_same_job_and_retires_its_joined_branches() {
    let (_dir, _clock, mut queue) = open_queue("enqueue-graph-running");
    let main = graph_target("/w", "main", "c1", None);
    let id = queue.enqueue_graph(&main, true).unwrap();
    assert_eq!(queue.lease_next().unwrap().id, id);
    assert_eq!(queue.enqueue_graph(&graph_target("/w", "topic", "c1", None), true).unwrap(), id);
    assert!(queue.state().waiting.is_empty(), "nothing queued beside the running job");
    assert_eq!(queue.graph_branches(&id), ["main", "topic"]);
    queue.complete(&id).unwrap();
    assert!(queue.kit.backend().in_flight().unwrap().is_empty());
    assert_eq!(queue.kit.backend().completed(None).unwrap().len(), 2);
    assert_ne!(queue.enqueue_graph(&main, true).unwrap(), id, "a finished graph job is not joined");
}

#[test]
fn a_closed_queue_refuses_a_graph_job() {
    let (_dir, _clock, mut queue) = open_queue("enqueue-graph-closed");
    queue.close();
    assert_eq!(queue.enqueue_graph(&graph_target("/w", "main", "c1", None), false), Err(BuilderQueueError::Stopping));
    assert!(queue.state().waiting.is_empty());
}
