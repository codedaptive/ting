//! Coalesces source events and classifies paths when a burst is emitted.

mod change_set;
mod debounce_delay;
mod pending_set;
mod pending_set_record;
mod pending_set_take;

pub use change_set::ChangeSet;
pub use debounce_delay::debounce_delay;
pub use pending_set::PendingSet;
