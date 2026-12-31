//! `spawn_watched_worker`: start one `run_watched_pool` thread.

use std::sync::{Arc, PoisonError};
use std::thread::JoinHandle;

use super::lock_pool::lock_pool;
use super::pool_slot::PoolSlot;
use super::super::pool_stack_bytes::POOL_STACK_BYTES;
use super::watched_pool::WatchedPool;

/// Starts a detached thread that takes items in order and runs `work` on them, with a new slot, and adds its handle
/// to `handles` with the slot's index. `false`: the OS refused the thread, and no slot was added.
pub(super) fn spawn_watched_worker<T, W>(
    pool: &Arc<WatchedPool<T>>,
    work: &Arc<W>,
    handles: &mut Vec<(usize, JoinHandle<()>)>,
) -> bool
where
    T: Send + 'static,
    W: Fn(usize) -> T + Send + Sync + 'static,
{
    let slot = {
        let mut s = lock_pool(pool);
        s.slots.push(PoolSlot::default());
        s.slots.len() - 1
    };
    let (thread_pool, thread_work) = (Arc::clone(pool), Arc::clone(work));
    let spawned = std::thread::Builder::new()
        .name(format!("ting-extract-{slot}"))
        .stack_size(POOL_STACK_BYTES)
        .spawn(move || work_items(&thread_pool, &*thread_work, slot));
    match spawned {
        Ok(handle) => {
            handles.push((slot, handle));
            true
        }
        // Only the calling thread adds slots, so the one just added is still the last.
        Err(_) => {
            lock_pool(pool).slots.pop();
            false
        }
    }
}

/// Takes the next item while it is inside the window, runs it, and leaves its result for the calling thread, until
/// the pool stops, the items run out, or the item it ran was abandoned.
fn work_items<T, W: Fn(usize) -> T>(pool: &WatchedPool<T>, work: &W, slot: usize) {
    let _end = EndItemOnPanic { pool, slot };
    loop {
        let mut s = lock_pool(pool);
        while !s.stop && s.next < pool.count && s.next >= s.delivered + pool.window {
            s = pool.room.wait(s).unwrap_or_else(PoisonError::into_inner);
        }
        if s.stop || s.next >= pool.count {
            return;
        }
        let i = s.next;
        s.next += 1;
        s.slots[slot].running = Some((i, pool.clock.now()));
        pool.changed.notify_all();
        drop(s);
        let result = work(i);
        let mut s = lock_pool(pool);
        if s.slots[slot].abandoned {
            return;
        }
        s.slots[slot].running = None;
        if !s.stop {
            s.ready.insert(i, result);
            s.fresh.push(i);
        }
        pool.changed.notify_all();
    }
}

/// When an item panics: the slot runs nothing any more and, unless its item was abandoned, the pool stops, so the
/// calling thread neither waits for a result that will not come nor takes another.
struct EndItemOnPanic<'a, T> {
    pool: &'a WatchedPool<T>,
    slot: usize,
}

impl<T> Drop for EndItemOnPanic<'_, T> {
    fn drop(&mut self) {
        if !std::thread::panicking() {
            return;
        }
        let mut s = lock_pool(self.pool);
        s.slots[self.slot].running = None;
        if !s.slots[self.slot].abandoned {
            s.stop = true;
        }
        self.pool.room.notify_all();
        self.pool.changed.notify_all();
    }
}
