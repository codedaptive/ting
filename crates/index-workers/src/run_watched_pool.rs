//! `run_watched_pool`: run work items on a bounded pool of detached threads, hand the results over in item order,
//! and stop waiting for an item that runs past its budget.

use std::collections::BTreeMap;
use std::sync::{Arc, Condvar, Mutex};

use crate::lock_pool::lock_pool;
use crate::settle_watched_pool::settle_watched_pool;
use crate::spawn_watched_worker::spawn_watched_worker;
use crate::wait_for_head::wait_for_head;
use crate::watched_pool::WatchedPool;
use crate::watched_state::WatchedState;
use crate::pool_clock::PoolClock;
use crate::pool_events::PoolEvents;

/// Runs `work(i)` for every `i` in `0..count` on `threads` detached threads (at least one), and hands each result to
/// `events.take(i, result)` on the calling thread in order of `i`. As `run_extraction_pool`: a thread takes item `i`
/// only while `i < handed over + window` (`window` at least one); `take` returning `false` stops the pool; a panic in
/// `work` stops it and is raised again; when the OS refuses a thread the pool runs on those started, and on the
/// calling thread alone when none is left. Returns how many items `take` took.
///
/// The calling thread waits on one head item at a time (`wait_for_head`): a result for a later item gives
/// `events.arrived`, and an item with a budget (from when a thread took it, as the fork's clock starts at
/// `dispatch`, `4fdda779`, `src/extraction/parse-pool.ts`:470-487) is reported late at its budget and abandoned at
/// `ABANDON_MULTIPLIER` budgets, `events.abandoned` giving the value taken in its place. A thread cannot be killed:
/// the abandoned thread finishes its item on its own, its result is dropped, it ends, and one replacement thread
/// keeps the pool's size (fork `onHardTimeout`, parse-pool.ts:507-520). At the end the calling thread waits for an
/// item still running only until its abandonment time (`settle_watched_pool`), so it never waits on an abandoned
/// thread. Items run on the calling thread get no budget, arrival or late report. Every start and budget is measured
/// on `clock`, and every wait bounded by a budget is offered to it first (`wait_changed`): `SystemClock` waits for
/// real, a test's virtual clock jumps to the time instead.
pub fn run_watched_pool<T, W>(
    count: usize,
    threads: usize,
    window: usize,
    work: Arc<W>,
    clock: Arc<dyn PoolClock>,
    events: &mut impl PoolEvents<T>,
) -> usize
where
    T: Send + 'static,
    W: Fn(usize) -> T + Send + Sync + 'static,
{
    let pool = Arc::new(WatchedPool {
        state: Mutex::new(WatchedState {
            next: 0,
            delivered: 0,
            stop: false,
            ready: BTreeMap::new(),
            fresh: Vec::new(),
            slots: Vec::new(),
        }),
        room: Condvar::new(),
        changed: Condvar::new(),
        count,
        window: window.max(1),
        clock,
    });
    let mut handles = Vec::new();
    for _ in 0..threads.max(1).min(count.max(1)) {
        if !spawn_watched_worker(&pool, &work, &mut handles) {
            break;
        }
    }
    let mut budgets = BTreeMap::new();
    let mut taken = 0;
    while taken < count {
        let Some(result) = wait_for_head(&pool, &work, &mut handles, events, &mut budgets, taken) else {
            break;
        };
        lock_pool(&pool).delivered = taken + 1;
        pool.room.notify_all();
        taken += 1;
        if !events.take(taken - 1, result) {
            break;
        }
    }
    settle_watched_pool(&pool, handles, events, &mut budgets);
    taken
}
