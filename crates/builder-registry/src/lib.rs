//! Record registered projects and their layers, keep pins and reclaim vanished worktrees.

mod base;
mod judge;
mod layers;
mod lock;
mod merge;
mod paths;
mod pins;
mod records;
mod register;
mod settle;
mod sweep;
pub use base::{copy_in_applies, register_project_over, register_project_over_with};
pub use judge::{judge_root, TeardownVerdict};
pub use layers::{project_layer_of, ProjectKind, ProjectLayer};
pub use lock::{is_stale_record_lock, next_pause, with_record_lock};
pub use merge::{merge_record, RegisterOptions, PROJECT_FLAG_PINNED, PROJECT_FLAG_SEEDED};
pub use paths::{layer_path, record_path, registry_dir};
pub use pins::{pin_project, unpin_project};
pub use records::{list_registered_projects, parse_record, registered_project_of, RegisteredProject};
pub use register::{register_project, register_project_with};
pub use settle::{settle_project_if_unchanged, unregister_project, RecordSettlement, SettleOutcome};
pub use sweep::{sweep_worktrees, tear_down_root, SweepReport};
