//! Judge a lock snapshot and classify removal races.

mod live_holder;
mod lock_repair;
mod removal_outcome;

pub use live_holder::live_holder;
pub use lock_repair::LockRepair;
pub use removal_outcome::removal_outcome;
