use super::{ChunkOut, ColdPool, RoundWork};
use crate::store_driver::parallel_chunks::{merge_chunks, plan_chunks};
use ::shared::UnresolvedReference;
use std::sync::{Arc, PoisonError};

const CHUNK_SIZE: usize = 100;

pub(super) fn run_round<'a>(
    pool: &ColdPool<'a>,
    refs: &'a [UnresolvedReference],
    progress: &mut dyn FnMut(usize),
) -> Option<ChunkOut> {
    let ranges = plan_chunks(refs, CHUNK_SIZE);
    let mut state = pool.lock();
    if state.failed {
        return None;
    }
    let count = ranges.len();
    let mut chunks = Vec::with_capacity(count);
    state.work = Some(Arc::new(RoundWork {
        refs,
        ranges,
        next: Default::default(),
    }));
    state.round += 1;
    pool.work.notify_all();
    for _ in 0..count {
        state = pool
            .complete
            .wait_while(state, |s| s.completed.is_empty() && !s.failed)
            .unwrap_or_else(PoisonError::into_inner);
        if state.failed {
            return None;
        }
        let (index, size, chunk) = state.completed.pop_front()?;
        state.finished += size;
        let finished = state.finished;
        drop(state);
        chunks.push((index, chunk));
        progress(finished);
        state = pool.lock();
    }
    state.work = None;
    drop(state);
    Some(merge_chunks(chunks))
}
