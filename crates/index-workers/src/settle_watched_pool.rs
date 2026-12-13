//! `settle_watched_pool`: end `run_watched_pool`'s threads once the calling thread stops taking items.

use std::collections::BTreeMap;
use std::thread::JoinHandle;
use std::time::Duration;

use crate::abandon_multiplier::ABANDON_MULTIPLIER;
use crate::lock_pool::lock_pool;
use crate::wait_changed::wait_changed;
use crate::watched_pool::WatchedPool;
use crate::pool_events::PoolEvents;

/// Stops the pool (no thread takes another item; results not handed over are dropped), then waits for each item
/// still running only until its start + `ABANDON_MULTIPLIER` x its budget on the pool's clock (asked now through
/// `events.budget` when it was not asked yet; `None` waits as long as it takes). An item past that is left to its
/// thread, which is not joined; no `late` or `abandoned` is given for it. Every other thread is joined, and a panic
/// in one is raised again once all are joined.
pub(super) fn settle_watched_pool<T>(
    pool: &WatchedPool<T>,
    handles: Vec<(usize, JoinHandle<()>)>,
    events: &mut impl PoolEvents<T>,
    budgets: &mut BTreeMap<usize, Option<Duration>>,
) {
    let mut s = lock_pool(pool);
    s.stop = true;
    s.ready.clear();
    pool.room.notify_all();
    loop {
        let running: Vec<(usize, usize, Duration)> = s
            .slots
            .iter()
            .enumerate()
            .filter(|(_, state)| !state.abandoned)
            .filter_map(|(slot, state)| state.running.map(|(i, start)| (slot, i, start)))
            .collect();
        if let Some(&(_, i, _)) = running.iter().find(|(_, i, _)| !budgets.contains_key(i)) {
            drop(s);
            budgets.insert(i, events.budget(i));
            s = lock_pool(pool);
            continue;
        }
        let now = pool.clock.now();
        let mut waiting = false;
        let mut next_due: Option<Duration> = None;
        for (slot, i, start) in running {
            let Some(budget) = budgets[&i] else {
                waiting = true;
                continue;
            };
            let due = start + budget * ABANDON_MULTIPLIER;
            if due <= now {
                s.slots[slot].abandoned = true;
            } else {
                waiting = true;
                next_due = Some(next_due.map_or(due, |next| next.min(due)));
            }
        }
        if !waiting {
            break;
        }
        s = wait_changed(pool, s, next_due.map(|due| due - now));
    }
    let left: Vec<bool> = s.slots.iter().map(|state| state.abandoned).collect();
    drop(s);
    let panic = handles
        .into_iter()
        .filter(|(slot, _)| !left[*slot])
        .filter_map(|(_, handle)| handle.join().err())
        .fold(None, |first, payload| first.or(Some(payload)));
    if let Some(payload) = panic {
        std::panic::resume_unwind(payload);
    }
}
