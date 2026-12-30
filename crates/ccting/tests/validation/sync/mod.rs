//! The sync lane's validation tests: its measurements of cold builds, syncs and watch-driven syncs, ignored and run
//! by hand, and tests too large for the sync integration target. `watch_sync_support` serves the watch-sync
//! measurement; `copy_crate_sources` serves the three measurements.

mod catch_up_move_measurement;
pub(crate) mod copy_crate_sources;
mod index_measurement;
mod index_parallel_p3_progress;
mod sync_measurement;
mod watch_sync_measurement;
mod watch_sync_support;
