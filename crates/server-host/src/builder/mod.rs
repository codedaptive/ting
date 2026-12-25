//! The server's use of the index builder (docs/SPEC-ting-server.md item 9): `ProjectBuilder`,
//! what an engine asks of it (ensure when an index needs holding, seeding or rebuilding; release when its
//! open-project table lets a root go; sync a root when a tool asks; seed a worktree when a CLI asks; stop at shutdown), `BuilderOnDemand`: sync's
//! `BuilderClient`, started by the first call that needs it, and `BuilderFreshSync`: a builder lent to a tool as
//! its `FreshSync` handle, in one index folder. Private: where it stands (`BuilderSlot`).

mod builder_fresh_sync;
mod builder_fresh_sync_fresh_sync;
mod builder_fresh_sync_new;
mod builder_fresh_sync_new_in;
mod builder_on_demand;
mod builder_on_demand_new;
mod builder_on_demand_project_builder;
mod builder_slot;
mod builder_stopping;
pub use builder_stopping::BUILDER_STOPPING;
mod project_builder;
mod project_ensure_outcome;
mod project_ensure_outcome_default;
mod project_ensure_outcome_from_sync;
mod ask_for_queued_job;
mod queued_place_of;
mod sync_files_changed;
mod unbuilt_directory;
mod watched_pending_files;
mod watched_with_nothing_pending;
pub use builder_fresh_sync::BuilderFreshSync;
pub use builder_on_demand::BuilderOnDemand;
pub use project_builder::ProjectBuilder;
pub use ::watch_sync::WatchSyncError;
pub use project_ensure_outcome::ProjectEnsureOutcome;
pub(crate) use ask_for_queued_job::ask_for_queued_job;
pub(crate) use queued_place_of::queued_place_of;
pub(crate) use sync_files_changed::sync_files_changed;
pub use unbuilt_directory::UnbuiltDirectory;
#[cfg(any(test, feature = "test-support"))]
pub mod test_builder;
#[cfg(any(test, feature = "test-support"))]
mod recording_builder_asked;
#[cfg(any(test, feature = "test-support"))]
mod recording_builder_project_builder;
#[cfg(test)]
mod builder_fresh_sync_fresh_sync_tests;
#[cfg(test)]
mod builder_fresh_sync_new_in_tests;
#[cfg(test)]
mod builder_fresh_sync_new_tests;
#[cfg(test)]
mod builder_fresh_sync_tests;
#[cfg(test)]
mod builder_on_demand_new_tests;
#[cfg(test)]
mod builder_on_demand_project_builder_tests;
#[cfg(test)]
mod builder_on_demand_tests;
#[cfg(test)]
mod builder_slot_tests;
#[cfg(test)]
mod project_builder_tests;
#[cfg(test)]
mod project_ensure_outcome_default_tests;
#[cfg(test)]
mod project_ensure_outcome_from_sync_tests;
#[cfg(test)]
mod recording_builder_asked_tests;
#[cfg(test)]
mod recording_builder_project_builder_tests;
#[cfg(test)]
mod ask_for_queued_job_tests;
#[cfg(test)]
mod queued_place_of_tests;
#[cfg(test)]
mod sync_files_changed_tests;
#[cfg(test)]
mod synced;
#[cfg(test)]
pub(crate) use synced::synced;
#[cfg(test)]
mod watched_pending_files_tests;
#[cfg(test)]
mod watched_with_nothing_pending_tests;
