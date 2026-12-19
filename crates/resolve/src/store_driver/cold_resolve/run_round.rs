use super::{ChunkOut, ColdPool, RoundWork};
use crate::store_driver::parallel_chunks::{merge_chunks, plan_chunks};
use ::shared::UnresolvedReference;
use std::{
    sync::{atomic::Ordering, Arc, PoisonError},
    time::Duration,
};
const CHUNK_SIZE: usize = 500;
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
    state.remaining = ranges.len();
    state.results = Vec::with_capacity(ranges.len());
    state.work = Some(Arc::new(RoundWork {
        refs,
        ranges,
        next: Default::default(),
    }));
    state.round += 1;
    pool.work.notify_all();
    while state.remaining > 0 && !state.failed {
        let (guard, _) = pool
            .complete
            .wait_timeout(state, Duration::from_millis(50))
            .unwrap_or_else(PoisonError::into_inner);
        drop(guard);
        progress(pool.processed.load(Ordering::Relaxed));
        state = pool.lock();
    }
    if state.failed {
        return None;
    }
    state.work = None;
    let chunks = std::mem::take(&mut state.results);
    drop(state);
    Some(merge_chunks(chunks))
}
