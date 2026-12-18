//! The WAL policy through PersistenceKit: the threshold from `CCTING_WAL_HEAL_MB`, the Kit's
//! WAL size, the background heal a writer open starts (the Kit's TRUNCATE checkpoint without VACUUM), and the
//! writer's fold through the Kit's bulk-write bracket.

pub(super) mod checkpoint_wal_only;
pub(super) mod fold_wal;
pub(super) mod heal_oversized_wal;
pub(super) mod kit_wal_bytes;
pub(super) mod maintenance_outcome;
pub(super) mod resolve_wal_heal_bytes;
pub(super) mod storage_wal_bytes;
pub(super) mod store_truncate_wal;
pub(super) mod truncate_outcome;
pub(super) mod truncate_wal;
pub(super) mod wal_heal_report;
pub(super) mod wal_heal_thread;
mod wal_heal_thread_drop;
mod wal_heal_thread_idle;
mod wal_heal_thread_join;
mod wal_heal_thread_start;
pub(super) mod wal_heal_threshold_bytes;
pub(super) mod wal_size_bytes;
pub use checkpoint_wal_only::checkpoint_wal_only;
pub use resolve_wal_heal_bytes::resolve_wal_heal_bytes;
pub use truncate_outcome::TruncateOutcome;
pub use wal_heal_threshold_bytes::WAL_HEAL_THRESHOLD_BYTES;
#[cfg(test)]
mod kit_wal_bytes_tests;
#[cfg(test)]
mod maintenance_outcome_tests;
#[cfg(test)]
mod resolve_wal_heal_bytes_tests;
#[cfg(test)]
mod truncate_outcome_tests;
#[cfg(test)]
mod wal_heal_report_tests;
#[cfg(test)]
mod wal_heal_thread_idle_tests;
#[cfg(test)]
mod wal_heal_thread_tests;
#[cfg(test)]
mod wal_heal_threshold_bytes_tests;
