//! `wait_for_head`: the calling thread's wait for the next item `run_watched_pool` hands over.

use std::collections::BTreeMap;
use std::sync::{Arc, MutexGuard};
use std::thread::JoinHandle;
use std::time::Duration;

use crate::abandon_multiplier::ABANDON_MULTIPLIER;
use crate::lock_pool::lock_pool;
use crate::spawn_watched_worker::spawn_watched_worker;
use crate::wait_changed::wait_changed;
use crate::watched_pool::WatchedPool;
use crate::watched_state::WatchedState;
use crate::pool_events::PoolEvents;

/// Waits for head item `h`'s result and returns it; `None` when the pool stopped (a panic in an item) first.
/// While it waits, each result for a later item gives `events.arrived` once. Once a thread has taken `h`, its budget
/// is asked once (kept in `budgets`); with `Some(b)`, `h` still without a result at its start + `b` gives
/// `events.late` (the fork's `onTimeout`, `4fdda779`, `src/extraction/parse-pool.ts`:497-504), and at its start +
/// `ABANDON_MULTIPLIER` x `b` the thread is abandoned, one replacement thread is started (fork `spawnOne`,
/// parse-pool.ts:518; a refusal is no error) and `events.abandoned`'s value is returned (`onHardTimeout`,
/// :507-520). With `None` it waits silently. When no thread is left to take `h`, it runs `work(h)` itself.
pub(super) fn wait_for_head<T, W>(
    pool: &Arc<WatchedPool<T>>,
    work: &Arc<W>,
    handles: &mut Vec<(usize, JoinHandle<()>)>,
    events: &mut impl PoolEvents<T>,
    budgets: &mut BTreeMap<usize, Option<Duration>>,
    h: usize,
) -> Option<T>
where
    T: Send + 'static,
    W: Fn(usize) -> T + Send + Sync + 'static,
{
    let mut late = false;
    let mut s = lock_pool(pool);
    loop {
        s = report_arrivals(pool, s, events, h);
        if let Some(result) = s.ready.remove(&h) {
            return Some(result);
        }
        if s.stop {
            return None;
        }
        let Some((slot, start)) = running_head(&s, h) else {
            if s.slots.iter().any(|state| !state.abandoned) {
                s = wait_changed(pool, s, None);
                continue;
            }
            // No thread is left to take `h`: every item before it is handed over, so `h` is `next`.
            s.next = h + 1;
            drop(s);
            return Some(work(h));
        };
        let Some(budget) = budgets.get(&h).copied() else {
            drop(s);
            budgets.insert(h, events.budget(h));
            s = lock_pool(pool);
            continue;
        };
        match head_step(start, pool.clock.now(), budget, late) {
            HeadStep::Wait(left) => s = wait_changed(pool, s, left),
            HeadStep::Late(budget) => {
                late = true;
                drop(s);
                events.late(h, budget);
                s = lock_pool(pool);
            }
            HeadStep::Abandon(after) => {
                s.slots[slot].abandoned = true;
                drop(s);
                spawn_watched_worker(pool, work, handles);
                return Some(events.abandoned(h, after));
            }
        }
    }
}

/// What the calling thread does next about a head item that a thread is running.
enum HeadStep {
    /// Wait for a change, at most this long when `Some`.
    Wait(Option<Duration>),
    /// Report the item late; its budget.
    Late(Duration),
    /// Abandon the item; how long it ran (`ABANDON_MULTIPLIER` x its budget).
    Abandon(Duration),
}

/// The step at `now` for a head item taken at `start` with `budget`, both on the pool's clock, `late` once it was
/// reported late: with no budget, wait as long as it takes; before start + budget (start + `ABANDON_MULTIPLIER` x
/// budget once late), wait until then; at that time, report it late, then abandon it.
fn head_step(start: Duration, now: Duration, budget: Option<Duration>, late: bool) -> HeadStep {
    let Some(budget) = budget else {
        return HeadStep::Wait(None);
    };
    let after = budget * ABANDON_MULTIPLIER;
    let due = start + if late { after } else { budget };
    match due.checked_sub(now) {
        Some(left) if !left.is_zero() => HeadStep::Wait(Some(left)),
        _ if !late => HeadStep::Late(budget),
        _ => HeadStep::Abandon(after),
    }
}

/// Gives `events.arrived` for each result that came in for an item after `h` since the last look, with the lock
/// released, until none is left unreported, and returns the lock held with none left.
fn report_arrivals<'a, T>(
    pool: &'a WatchedPool<T>,
    mut s: MutexGuard<'a, WatchedState<T>>,
    events: &mut impl PoolEvents<T>,
    h: usize,
) -> MutexGuard<'a, WatchedState<T>> {
    loop {
        let arrivals: Vec<usize> = s.fresh.drain(..).filter(|&i| i > h).collect();
        if arrivals.is_empty() {
            return s;
        }
        drop(s);
        arrivals.into_iter().for_each(|i| events.arrived(i));
        s = lock_pool(pool);
    }
}

/// The slot running `h` and when it took it on the pool's clock, unless `h` is not taken yet.
fn running_head<T>(s: &WatchedState<T>, h: usize) -> Option<(usize, Duration)> {
    s.slots.iter().enumerate().find_map(|(slot, state)| match state.running {
        Some((i, start)) if i == h && !state.abandoned => Some((slot, start)),
        _ => None,
    })
}
