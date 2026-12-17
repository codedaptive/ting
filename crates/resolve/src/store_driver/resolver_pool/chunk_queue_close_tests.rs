// codechi:test zit
use super::chunk_queue::ChunkQueue;
use super::pool_test_support::{chunks, inbox, received};
use std::sync::Arc;

#[test]
fn zut_close_drops_what_waits_and_ends_every_workers_recv() {
    let queue = Arc::new(ChunkQueue::new(2));
    queue.push(0, chunks(&["a"]));
    queue.forget(&["x".into()]);
    queue.close();
    for worker in 0..2 {
        assert_eq!(
            received(&inbox(&queue, worker)),
            "closed",
            "worker {worker}"
        );
    }
    let state = queue.state.lock().unwrap();
    assert!(state.chunks.is_empty());
    assert!(state.forgets.iter().all(|pending| pending.is_empty()));
}
