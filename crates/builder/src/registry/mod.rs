//! The project registry (the fork's `worktree-lifecycle/project-registry.ts`): one record per registered root,
//! under `<state dir>/projects/`, so a later teardown can find it and reclaim only its index; a root registered over
//! a base also has a layer record under `<state dir>/project-layers/`.

mod copy_in_applies;
mod create_private_dir;
mod gone_teardown;
mod invalid_input;
mod is_stale_record_lock;
mod judge_root;
mod judged_worktree;
mod drop_marker;
mod layer_path;
mod layers_dir;
mod list_project_layers;
mod list_registered_projects;
mod merge_layer;
mod merge_record;
mod next_pause;
mod now_iso;
mod parse_record;
mod pin_project;
mod pinned_record;
mod project_flag_pinned;
mod project_flag_seeded;
mod project_kind;
mod project_kind_to_string;
mod project_kind_try_from;
mod project_layer;
mod project_layer_of;
mod record_lock_wait;
mod record_path;
mod record_settlement;
mod register_options;
mod register_over_deferred;
mod register_project;
mod register_project_over;
mod register_project_over_with;
mod register_project_with;
mod registered_project;
mod registered_project_of;
mod registry_dir;
mod removal_outcome;
mod remove_record_and_layer;
mod settle_outcome;
mod settle_project_if_unchanged;
mod store_layer;
mod sweep_report;
mod sweep_worktrees;
mod tear_down_gone_root;
mod tear_down_root;
mod teardown_verdict;
mod unpin_project;
mod unpinned_record;
mod unregister_project;
mod valid_records_by_root;
mod with_record_lock;
mod write_record;
pub use copy_in_applies::copy_in_applies;
pub use gone_teardown::GoneTeardown;
pub use is_stale_record_lock::is_stale_record_lock;
pub use judge_root::judge_root;
pub(crate) use create_private_dir::create_private_dir;
pub(crate) use drop_marker::drop_marker;
pub use layer_path::layer_path;
pub(crate) use layers_dir::layers_dir;
pub(crate) use list_project_layers::list_project_layers;
pub use list_registered_projects::list_registered_projects;
pub use merge_record::merge_record;
pub use next_pause::next_pause;
pub use parse_record::parse_record;
pub use pin_project::pin_project;
pub use project_flag_pinned::PROJECT_FLAG_PINNED;
pub use project_flag_seeded::PROJECT_FLAG_SEEDED;
pub use project_kind::ProjectKind;
pub use project_layer::ProjectLayer;
pub use project_layer_of::project_layer_of;
pub use record_path::record_path;
pub use record_settlement::RecordSettlement;
pub use register_options::RegisterOptions;
pub use register_over_deferred::register_over_deferred;
pub use register_project::register_project;
pub use register_project_over::register_project_over;
pub(crate) use register_project_over_with::register_project_over_with;
pub(crate) use register_project_with::register_project_with;
pub use registered_project::RegisteredProject;
pub use registered_project_of::registered_project_of;
pub use registry_dir::registry_dir;
pub use settle_outcome::SettleOutcome;
pub use settle_project_if_unchanged::settle_project_if_unchanged;
pub use sweep_report::SweepReport;
pub use sweep_worktrees::sweep_worktrees;
pub use tear_down_gone_root::tear_down_gone_root;
pub use tear_down_root::tear_down_root;
pub use teardown_verdict::TeardownVerdict;
pub use unpin_project::unpin_project;
pub use unregister_project::unregister_project;
pub use with_record_lock::with_record_lock;
#[cfg(test)]
mod create_private_dir_tests;
#[cfg(test)]
mod invalid_input_tests;
#[cfg(test)]
mod is_stale_record_lock_tests;
#[cfg(test)]
mod drop_marker_tests;
#[cfg(test)]
mod layer_path_tests;
#[cfg(test)]
mod layers_dir_tests;
#[cfg(test)]
mod list_registered_projects_tests;
#[cfg(test)]
mod merge_layer_tests;
#[cfg(test)]
mod merge_record_tests;
#[cfg(test)]
mod next_pause_tests;
#[cfg(test)]
mod now_iso_tests;
#[cfg(test)]
mod parse_record_tests;
#[cfg(test)]
mod pin_project_tests;
#[cfg(test)]
mod pinned_record_tests;
#[cfg(test)]
mod project_flag_pinned_tests;
#[cfg(test)]
mod project_flag_seeded_tests;
#[cfg(test)]
mod project_kind_to_string_tests;
#[cfg(test)]
mod project_kind_try_from_tests;
#[cfg(test)]
mod project_layer_tests;
#[cfg(test)]
mod record_lock_wait_tests;
#[cfg(test)]
mod record_path_tests;
#[cfg(test)]
mod register_options_tests;
#[cfg(test)]
mod register_project_with_tests;
#[cfg(test)]
mod registered_project_of_tests;
#[cfg(test)]
mod registered_project_tests;
#[cfg(test)]
mod registry_dir_tests;
#[cfg(test)]
mod removal_outcome_tests;
#[cfg(test)]
mod root_string;
#[cfg(test)]
mod settle_project_if_unchanged_tests;
#[cfg(test)]
mod unpin_project_tests;
#[cfg(test)]
mod unpinned_record_tests;
#[cfg(test)]
mod unregister_project_tests;
#[cfg(test)]
mod valid_records_by_root_tests;
#[cfg(test)]
mod with_record_lock_tests;
#[cfg(test)]
mod write_hand_record;
#[cfg(test)]
mod write_record_tests;
