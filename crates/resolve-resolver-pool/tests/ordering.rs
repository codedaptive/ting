//! Force later work to finish first without relying on the scheduler.

use resolve_chunk_queue::ToWorker;
use resolve_resolver_pool::{FromWorker, ResolverPool};
use resolve_store_results::ChunkOut;
use shared_model::{Edge, EdgeKind};
use std::sync::{mpsc, Mutex};
use std::time::Duration;

fn answer(batch: u64, index: usize) -> FromWorker {
    let edge = Edge {
        source: batch.to_string(), target: index.to_string(), kind: EdgeKind::Calls,
        metadata: None, line: None, column: None, provenance: None,
    };
    let out = ChunkOut { edges: vec![edge], ..Default::default() };
    FromWorker::Done { batch, index, out }
}

#[test]
fn overlapping_batches_keep_ticks_separate_and_merge_by_chunk_index() {
    let (release, wait) = mpsc::channel();
    let wait = Mutex::new(wait);
    std::thread::scope(|scope| {
        let pool = ResolverPool::start_with(scope, 2, |worker, inbox, out| {
            out.send(FromWorker::Ready { worker }).unwrap();
            while let Ok(ToWorker::Chunk { batch, index, .. }) = inbox.recv() {
                if (batch, index) == (0, 0) {
                    wait.lock().unwrap().recv_timeout(Duration::from_secs(30)).unwrap();
                }
                out.send(FromWorker::Tick { worker, batch, resolved: 1 }).unwrap();
                out.send(answer(batch, index)).unwrap();
                if batch == 1 {
                    release.send(()).unwrap();
                }
            }
        }).unwrap();
        let a = pool.begin_batch(vec![vec![], vec![]]).unwrap();
        let b = pool.begin_batch(vec![vec![]]).unwrap();
        let mut ticks = vec![];
        let first = pool.finish_batch(a, &mut |n| ticks.push(n)).unwrap();
        assert_eq!(ticks, [1, 2]);
        assert_eq!(first.edges.iter().map(|e| &*e.target).collect::<Vec<_>>(), ["0", "1"]);
        ticks.clear();
        let next = pool.finish_batch(b, &mut |n| ticks.push(n)).unwrap();
        assert_eq!(ticks, [1]);
        assert_eq!(next.edges.len(), 1);
        assert_eq!(next.edges[0].source, "1");
    });
}

#[test]
fn every_worker_forgets_after_earlier_chunks_and_before_later_ones() {
    let (sent, seen) = mpsc::channel();
    std::thread::scope(|scope| {
        let pool = ResolverPool::start_with(scope, 2, |worker, inbox, out| {
            out.send(FromWorker::Ready { worker }).unwrap();
            let mut forgotten = false;
            while let Ok(message) = inbox.recv() {
                match message {
                    ToWorker::ForgetSupertypes(ids) => {
                        assert_eq!(ids, ["base"]);
                        assert!(!forgotten);
                        forgotten = true;
                        sent.send(worker).unwrap();
                    }
                    ToWorker::Chunk { batch, index, .. } => {
                        assert_eq!(forgotten, batch == 1);
                        out.send(answer(batch, index)).unwrap();
                    }
                }
            }
        }).unwrap();
        let a = pool.begin_batch(vec![vec![], vec![]]).unwrap();
        pool.forget_supertypes(&["base".into()]);
        let b = pool.begin_batch(vec![vec![]]).unwrap();
        pool.finish_batch(a, &mut |_| {}).unwrap();
        pool.finish_batch(b, &mut |_| {}).unwrap();
        let mut workers: Vec<_> = (0..2).map(|_| seen.recv_timeout(Duration::from_secs(30)).unwrap()).collect();
        workers.sort();
        assert_eq!(workers, [0, 1]);
    });
}
