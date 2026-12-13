//! Index builder services, worktree management and the durable job queue.

pub use builder_folder::{folder_key, read_writer_lock_in};
pub use builder_queue as queue;
pub use queue::*;

pub mod builder {
    pub use builder_holds::{format_job_line, BuilderServiceOptions, BuilderTimings, HousekeepingHook, JobEvent};
    pub use builder_layers::*;
    pub use builder_protocol::*;
    pub use builder_service::*;
}
pub use builder::*;

pub mod registry {
    pub use builder_registry::{
        copy_in_applies, is_stale_record_lock, judge_root, layer_path, list_registered_projects, merge_record,
        next_pause, parse_record, pin_project, project_layer_of, record_path, register_project, register_project_over,
        registered_project_of, registry_dir, settle_project_if_unchanged, sweep_worktrees, tear_down_root,
        unpin_project, unregister_project, with_record_lock, ProjectKind, ProjectLayer, RecordSettlement,
        RegisterOptions, RegisteredProject, SettleOutcome, SweepReport, TeardownVerdict, PROJECT_FLAG_PINNED,
        PROJECT_FLAG_SEEDED,
    };
}

pub mod seed {
    pub use builder_seed::{
        cleanup_plan, discard_abandoned_index, is_abandoned_index, is_dead_staging, is_seed_source,
        is_unfinished_index, nonce_hex, read_seed_nonce, retry_lock, seed_from_sibling, sibling_indexes, staging_name,
        staging_pid, stamp_seed_nonce, still_own, wal_verdict, OwnFile, SeedCleanup, SeedError, SeedMethod, SeedResult,
        SEED_NONCE_KEY,
    };
}
