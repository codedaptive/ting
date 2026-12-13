//! A worker that cannot start, exits or fails a chunk must leave no caller waiting.

use resolve_chunk_queue::ToWorker;
use resolve_resolver_pool::{FromWorker, ResolverPool};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

#[test]
fn opening_failure_joins_every_worker_before_returning() {
    let ended = AtomicUsize::new(0);
    thread::scope(|scope| {
        let pool = ResolverPool::start_with(scope, 3, |worker, inbox, out| {
            if worker == 0 {
                out.send(FromWorker::OpenFailed { worker, reason: "missing index".into() }).unwrap();
            } else {
                out.send(FromWorker::Ready { worker }).unwrap();
                assert!(inbox.recv().is_err());
            }
            ended.fetch_add(1, Ordering::SeqCst);
        });
        assert!(pool.is_none());
        assert_eq!(ended.load(Ordering::SeqCst), 3);
    });
}

#[test]
fn a_failed_chunk_invalidates_both_outstanding_batches_and_stops_future_work() {
    thread::scope(|scope| {
        let pool = ResolverPool::start_with(scope, 2, |worker, inbox, out| {
            out.send(FromWorker::Ready { worker }).unwrap();
            while let Ok(ToWorker::Chunk { batch, index, .. }) = inbox.recv() {
                out.send(FromWorker::Failed { worker, batch, index, reason: "read failure".into() }).unwrap();
            }
        }).unwrap();
        let first = pool.begin_batch(vec![vec![]]).unwrap();
        let second = pool.begin_batch(vec![vec![]]).unwrap();
        let failure = pool.finish_batch(first, &mut |_| panic!("no work completed")).unwrap_err();
        assert!(failure.reason.contains("read failure"));
        assert!(pool.finish_batch(second, &mut |_| {}).is_err());
        assert!(pool.begin_batch(vec![vec![]]).is_err());
    });
}

#[test]
fn panicked_worker_fails_the_batch_and_drop_joins_the_survivor() {
    let joined = AtomicUsize::new(0);
    thread::scope(|scope| {
        let pool = ResolverPool::start_with(scope, 2, |worker, inbox, out| {
            out.send(FromWorker::Ready { worker }).unwrap();
            if inbox.recv().is_ok() {
                panic!("lost worker");
            }
            joined.fetch_add(1, Ordering::SeqCst);
        }).unwrap();
        let failure = pool.resolve_batch(vec![vec![]], &mut |_| {}).unwrap_err();
        assert!(failure.reason.contains("ended"));
        drop(pool);
        assert_eq!(joined.load(Ordering::SeqCst), 1);
    });
}
