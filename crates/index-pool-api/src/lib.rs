//! `PoolEvents`: what `run_watched_pool` tells its caller, and asks it, on the calling thread.

use std::time::Duration;

/// The calling thread's side of `run_watched_pool`, after the fork's parse pool (`4fdda779`,
/// `src/extraction/parse-pool.ts`): a budget per item from the moment a thread takes it (`dispatch`, :470-487),
/// a late mark at the budget (`onTimeout`, :497-504), and abandonment at `ABANDON_MULTIPLIER` times it
/// (`onHardTimeout`, :507-520). Every method runs on the thread that called the pool.
pub trait PoolEvents<T> {
    /// Item `i`'s budget, asked once: the first time the pool waits on `i` as the head item after a pool thread
    /// took it, or at the pool's end for an item still running. `None`: no budget, wait as long as it takes.
    fn budget(&mut self, i: usize) -> Option<Duration>;
    /// A result for item `i` reached the pool while it waits on an earlier item. Once per item; the head item's
    /// own result never gives one.
    fn arrived(&mut self, i: usize);
    /// The head item `i` passed `budget` with no result. At most once per item.
    fn late(&mut self, i: usize, budget: Duration);
    /// The head item `i` had no result for `ABANDON_MULTIPLIER` times its budget (`after` is that product, the
    /// fork's `totalMs`): the value handed to `take` for `i` in its place.
    fn abandoned(&mut self, i: usize, after: Duration) -> T;
    /// The sink, called in item order; `false` stops the pool.
    fn take(&mut self, i: usize, result: T) -> bool;
}

/// Shared checks for pool event sinks.
#[cfg(feature = "contracts")]
pub mod contracts;
