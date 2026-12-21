//! Worktree seeding (the fork's `worktree-lifecycle/seed.ts`, its copy half): give a git worktree with no index a copy
//! of the index of its nearest indexed sibling worktree, to be caught up by the builder's catch-up sync.

mod clean_up_seed_files;
mod cleanup_plan;
mod clear_data_folder;
mod clone_or_copy;
mod discard_abandoned_index;
mod discard_index_files;
mod discard_replaced_index;
mod fenced_snapshot;
mod fill_staged_search_counts;
mod install_seed;
mod is_abandoned_index;
mod is_dead_staging;
mod is_finished_index;
mod is_unfinished_index;
mod nonce_hex;
mod own_file;
mod own_file_read;
mod own_lock_verdict;
mod random_bytes;
mod read_seed_nonce;
mod remove_dead_staging;
mod remove_staged;
mod restamp_seed_sidecar;
mod retry_lock;
mod seed_cleanup;
mod seed_error;
mod seed_error_display;
mod seed_error_from_io;
mod seed_error_from_store;
mod seed_files;
mod seed_from_sibling;
mod seed_method;
mod seed_nonce_key;
mod seed_result;
mod sibling_indexes;
mod side_file;
mod stamp_seed_nonce;
mod stage_search_sidecar;
mod staging_name;
mod staging_pid;
mod still_own;
mod take_root_lock;
mod take_writer_lock;
mod wal_verdict;
mod write_target_gitignore;
pub use cleanup_plan::cleanup_plan;
pub use discard_abandoned_index::discard_abandoned_index;
pub(crate) use discard_index_files::discard_index_files;
pub(crate) use discard_replaced_index::discard_replaced_index;
pub(crate) use write_target_gitignore::write_target_gitignore;
pub use is_abandoned_index::is_abandoned_index;
pub use is_dead_staging::is_dead_staging;
pub use is_finished_index::is_finished_index;
pub use is_unfinished_index::is_unfinished_index;
pub use nonce_hex::nonce_hex;
pub use own_file::OwnFile;
pub use read_seed_nonce::read_seed_nonce;
pub use retry_lock::retry_lock;
pub use seed_cleanup::SeedCleanup;
pub use seed_error::SeedError;
pub use seed_from_sibling::seed_from_sibling;
pub(crate) use seed_from_sibling::seed_until_cancelled;
pub use seed_method::SeedMethod;
pub use seed_nonce_key::SEED_NONCE_KEY;
pub use seed_result::SeedResult;
pub use sibling_indexes::sibling_indexes;
pub use stamp_seed_nonce::stamp_seed_nonce;
pub use staging_name::staging_name;
pub use staging_pid::staging_pid;
pub use still_own::still_own;
pub use wal_verdict::wal_verdict;

#[cfg(test)]
mod is_finished_index_tests;
#[cfg(test)]
mod staging_name_tests;
#[cfg(test)]
mod staging_pid_tests;
#[cfg(test)]
mod is_dead_staging_tests;
#[cfg(test)]
mod wal_verdict_tests;
#[cfg(test)]
mod still_own_tests;
#[cfg(test)]
mod cleanup_plan_tests;
#[cfg(test)]
mod nonce_hex_tests;
#[cfg(test)]
mod retry_lock_tests;
#[cfg(test)]
mod own_lock_verdict_tests;
#[cfg(test)]
mod side_file_tests;
#[cfg(test)]
mod seed_error_from_io_tests;
#[cfg(test)]
mod seed_error_from_store_tests;
#[cfg(test)]
mod seed_nonce_key_tests;
#[cfg(test)]
mod clean_up_seed_files_tests;
#[cfg(test)]
mod clone_or_copy_tests;
#[cfg(test)]
mod fenced_snapshot_tests;
#[cfg(test)]
mod install_seed_tests;
#[cfg(test)]
mod own_file_read_tests;
#[cfg(test)]
mod random_bytes_tests;
#[cfg(test)]
mod remove_dead_staging_tests;
#[cfg(test)]
mod remove_staged_tests;
#[cfg(test)]
mod restamp_seed_sidecar_tests;
#[cfg(test)]
mod seed_error_display_tests;
#[cfg(test)]
mod stamp_seed_nonce_tests;
#[cfg(test)]
mod take_writer_lock_tests;
#[cfg(test)]
mod write_target_gitignore_tests;
#[cfg(test)]
mod is_unfinished_index_tests;
#[cfg(test)]
mod is_abandoned_index_tests;
#[cfg(test)]
mod discard_abandoned_index_tests;
#[cfg(test)]
mod discard_index_files_tests;
#[cfg(test)]
mod discard_replaced_index_tests;
#[cfg(test)]
mod read_seed_nonce_tests;
#[cfg(test)]
mod stage_search_sidecar_tests;
#[cfg(test)]
pub(crate) mod live_holder;
