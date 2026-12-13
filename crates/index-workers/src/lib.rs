//! Run extraction in order with bounded concurrency and per-item budgets.

mod abandon_multiplier;
mod lock_pool;
mod pool_clock;
mod pool_events;
mod pool_slot;
mod pool_stack_bytes;
mod run_extraction_pool;
mod run_watched_pool;
mod settle_watched_pool;
mod spawn_watched_worker;
mod system_clock;
mod system_clock_pool_clock;
mod wait_changed;
mod wait_for_head;
mod watched_pool;
mod watched_state;

pub use pool_clock::PoolClock;
pub use pool_events::PoolEvents;
pub use run_extraction_pool::run_extraction_pool;
pub use run_watched_pool::run_watched_pool;
pub use system_clock::SystemClock;

#[cfg(feature = "test-support")]
mod virtual_clock;
#[cfg(feature = "test-support")]
pub use virtual_clock::VirtualClock;
