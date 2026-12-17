// codechi:test zit
use super::chunk_queue::ChunkQueue;
use super::pool_test_support::{chunks, inbox, received};
use super::{PoolFailed, ResolverPool};
use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::sync::{mpsc, Arc};

#[test]
fn zut_fail_gives_the_reason_marks_the_pool_failed_and_closes_its_queue() {
    let pool = ResolverPool {
        queue: Arc::new(ChunkQueue::new(1)),
        outbox: mpsc::channel().1,
        handles: Vec::new(),
        failed: Cell::new(false),
        next_batch: Cell::new(0),
        open: RefCell::new(VecDeque::new()),
    };
    pool.queue.push(0, chunks(&["a"]));
    assert_eq!(pool.fail("x".into()), PoolFailed { reason: "x".into() });
    assert!(pool.failed.get());
    assert_eq!(received(&inbox(&pool.queue, 0)), "closed");
}
