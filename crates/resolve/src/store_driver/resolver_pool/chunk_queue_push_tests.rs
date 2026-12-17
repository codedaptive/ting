// codechi:test zit
use super::chunk_queue::ChunkQueue;
use super::pool_test_support::{chunks, inbox, received};
use std::sync::Arc;

#[test]
fn zut_push_queues_each_chunk_with_its_batch_and_index_in_push_order() {
    let queue = Arc::new(ChunkQueue::new(2));
    queue.push(3, chunks(&["a", "b"]));
    queue.push(4, vec![]);
    queue.push(5, chunks(&["c"]));
    for (worker, expected) in [(0, "chunk 3/0 a"), (1, "chunk 3/1 b"), (1, "chunk 5/0 c")] {
        assert_eq!(received(&inbox(&queue, worker)), expected);
    }
    assert!(queue.state.lock().unwrap().chunks.is_empty());
}

#[test]
fn zut_push_queues_nothing_once_closed() {
    let queue = ChunkQueue::new(1);
    queue.close();
    queue.push(0, chunks(&["a"]));
    assert!(queue.state.lock().unwrap().chunks.is_empty());
}
