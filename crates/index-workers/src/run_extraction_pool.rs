//! `run_extraction_pool`: run work items on a bounded pool of threads and hand the results over in item order.

use std::collections::BTreeMap;
use std::sync::{Condvar, Mutex};

use crate::pool_stack_bytes::POOL_STACK_BYTES;

struct Shared<T> {
    next: usize,
    delivered: usize,
    stop: bool,
    ready: BTreeMap<usize, T>,
}

/// Runs `work(i)` for every `i` in `0..count` on `threads` scoped threads (at least one), and calls `sink(i, result)`
/// on the calling thread in order of `i`, one item at a time. A thread takes item `i` only while
/// `i < delivered + window` (`window` at least one), so at most `window` results wait for the sink at once, however
/// slow one item is: memory stays bounded and the sink's order does not depend on scheduling. `sink` returning
/// `false` stops the pool: no new item is started, items running finish and are dropped. Returns how many items the
/// sink took. A panic in `work` stops the pool and is raised again once every thread has ended. When the OS refuses
/// a thread, the pool runs on those already started, or on the calling thread alone when it refuses the first.
pub fn run_extraction_pool<T, W, S>(count: usize, threads: usize, window: usize, work: W, mut sink: S) -> usize
where
    T: Send,
    W: Fn(usize) -> T + Sync,
    S: FnMut(usize, T) -> bool,
{
    let window = window.max(1);
    let state = Mutex::new(Shared {
        next: 0,
        delivered: 0,
        stop: false,
        ready: BTreeMap::new(),
    });
    let (room, arrived) = (Condvar::new(), Condvar::new());
    let lock = || state.lock().unwrap_or_else(|e| e.into_inner());
    std::thread::scope(|scope| {
        let mut started = 0;
        for n in 0..threads.max(1).min(count.max(1)) {
            let (state, room, arrived, work) = (&state, &room, &arrived, &work);
            let spawned = std::thread::Builder::new()
                .name(format!("tessera-extract-{n}"))
                .stack_size(POOL_STACK_BYTES)
                .spawn_scoped(scope, move || {
                    let _wake = StopOnPanic { state, room, arrived };
                    loop {
                        let mut s = state.lock().unwrap_or_else(|e| e.into_inner());
                        while !s.stop && s.next < count && s.next >= s.delivered + window {
                            s = room.wait(s).unwrap_or_else(|e| e.into_inner());
                        }
                        if s.stop || s.next >= count {
                            return;
                        }
                        let i = s.next;
                        s.next += 1;
                        drop(s);
                        let result = work(i);
                        let mut s = state.lock().unwrap_or_else(|e| e.into_inner());
                        s.ready.insert(i, result);
                        arrived.notify_all();
                    }
                });
            // The OS refused a thread: the ones already started take every item.
            if spawned.is_err() {
                break;
            }
            started += 1;
        }
        if started == 0 {
            return run_inline(count, &work, &mut sink);
        }
        let mut taken = 0;
        while taken < count {
            let mut s = lock();
            while !s.stop && !s.ready.contains_key(&taken) {
                s = arrived.wait(s).unwrap_or_else(|e| e.into_inner());
            }
            let Some(result) = s.ready.remove(&taken) else {
                break;
            };
            s.delivered = taken + 1;
            room.notify_all();
            drop(s);
            taken += 1;
            if !sink(taken - 1, result) {
                break;
            }
        }
        let mut s = lock();
        s.stop = true;
        s.ready.clear();
        room.notify_all();
        drop(s);
        taken
    })
}

/// The pool's work on the calling thread alone, for when no pool thread could be started: same order, same stop.
fn run_inline<T>(count: usize, work: &impl Fn(usize) -> T, sink: &mut impl FnMut(usize, T) -> bool) -> usize {
    for i in 0..count {
        if !sink(i, work(i)) {
            return i + 1;
        }
    }
    count
}

/// Wakes everyone and stops the pool when a pool thread unwinds, so the sink never waits for a result that will not
/// come.
struct StopOnPanic<'a, T> {
    state: &'a Mutex<Shared<T>>,
    room: &'a Condvar,
    arrived: &'a Condvar,
}

impl<T> Drop for StopOnPanic<'_, T> {
    fn drop(&mut self) {
        if std::thread::panicking() {
            self.state.lock().unwrap_or_else(|e| e.into_inner()).stop = true;
            self.room.notify_all();
            self.arrived.notify_all();
        }
    }
}
