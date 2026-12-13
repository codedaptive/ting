//! Keep builder jobs on disk, coalesce syncs and lease ready work in priority order.

mod error;
mod finish;
mod identity;
mod job;
mod lease;
mod queue;
mod rows;
mod schedule;
mod state;
mod storage;
mod submission;
pub use error::BuilderQueueError;
pub use identity::{QueueClock, SystemClock};
pub use job::{JobKind, QueuedJob, MAINTENANCE_ROOT};
pub use lease::BUILDER_LEASE_TTL;
pub use queue::{BuilderQueue, BUILDER_QUEUE_FILENAME};
pub use state::QueueState;

#[cfg(feature = "test-support")]
pub mod test_support;
