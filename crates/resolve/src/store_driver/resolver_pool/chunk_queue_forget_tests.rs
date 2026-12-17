// codechi:test zit
use super::chunk_queue::ChunkQueue;
use super::pool_test_support::{inbox, received};
use std::sync::Arc;

#[test]
fn zut_forget_reaches_every_worker_once() {
    let queue = Arc::new(ChunkQueue::new(3));
    queue.forget(&["x".into(), "y".into()]);
    for worker in 0..3 {
        assert_eq!(
            received(&inbox(&queue, worker)),
            "forget x,y",
            "worker {worker}"
        );
        assert!(
            queue.state.lock().unwrap().forgets[worker].is_empty(),
            "worker {worker} has nothing more"
        );
    }
}

#[test]
fn zut_forget_queues_nothing_once_closed() {
    let queue = ChunkQueue::new(2);
    queue.close();
    queue.forget(&["x".into()]);
    assert!(queue
        .state
        .lock()
        .unwrap()
        .forgets
        .iter()
        .all(|pending| pending.is_empty()));
}
