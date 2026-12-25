mod builder_queue_repo_of;
mod ask_first;
#[cfg(test)]
mod ask_first_tests;
mod builder_queue_ask;
mod builder_queue_order_asked;
mod builder_queue_stop_asking;
mod builder_queue_on_overlay;
mod builder_queue_start_seed;
#[cfg(test)]
mod builder_queue_start_seed_tests;
mod builder_queue_pending_runners;
mod builder_queue_has_runner;
mod base_need;
mod base_unfinished;
#[cfg(test)]
mod base_unfinished_tests;
mod slot_build;
mod runner;
mod builder_lease;
mod builder_lease_drop;
mod builder_lease_take;
mod builder_lease_ttl;
mod builder_queue;
mod builder_queue_clean_up;
mod builder_queue_close;
mod builder_queue_complete;
mod builder_queue_enqueue;
mod builder_queue_enqueue_with_also_roots;
mod builder_queue_error;
mod builder_queue_error_display;
mod builder_queue_fail;
mod builder_queue_find_queued;
mod builder_queue_find_waiting;
mod builder_queue_filename;
mod builder_queue_hold_also_root;
mod builder_queue_has_unclaimed;
mod builder_queue_intake;
mod builder_queue_is_idle;
mod builder_queue_jobs_ahead;
mod builder_queue_cold_builds_ahead;
mod builder_queue_kit_call;
mod builder_queue_lease;
mod builder_queue_open;
mod builder_queue_ready_at;
mod builder_queue_retire;
mod builder_queue_state;
mod builder_queue_submit;
mod builder_queue_take_running;
mod builder_queue_write;
mod builder_stream;
mod coalesce_target;
mod builder_queue_set_layer_jobs;
mod merged_paths;
mod layer_jobs_from_env;
pub(crate) use layer_jobs_from_env::layer_jobs_from_env;
#[cfg(test)]
mod layer_jobs_from_env_tests;
#[cfg(test)]
mod merged_paths_tests;
mod connect_queue_file;
mod job_kind;
mod job_kind_is_cold;
mod job_kind_is_maintenance;
mod jobs_ahead;
mod cold_builds_ahead;
mod kit_job;
mod maintenance_blocked;
#[cfg(test)]
mod maintenance_blocked_tests;
mod maintenance_root;
mod new_job_id;
mod next_stamp;
mod open_kit;
const JOB_STARTS: &str = "builder_job_starts";
mod orphan_faults;
#[cfg(test)]
mod orphan_faults_tests;
mod builder_queue_take_orphans;
mod pick_next;
mod queue_clock;
mod queue_state;
mod queued_job;
mod queued_job_from_kit;
mod retry_after;
mod system_clock;
mod cold_build_slots;
mod lane;
mod lane_of;
mod runner_for;
pub use lane::Lane;
mod builder_queue_unclassified;
mod builder_queue_pending_classification;
mod builder_queue_status;
mod queue_status;
mod queue_status_classified;
pub(crate) use queue_status::QueueStatus;
pub(crate) use jobs_ahead::jobs_ahead;
pub(crate) use cold_builds_ahead::cold_builds_ahead;
mod builder_queue_record_runners;
mod builder_queue_bases_to_check;
mod builder_queue_waiting_layers;
#[cfg(test)]
mod builder_queue_waiting_layers_tests;
mod builder_queue_lease_checked;
mod classify_jobs;
pub(crate) use classify_jobs::classify_jobs;
pub(crate) use base_need::BaseNeed;
pub(crate) use base_unfinished::base_unfinished;
#[cfg(test)]
mod runner_for_tests;
#[cfg(test)]
mod queued_job_tests;
pub use runner::Runner;
pub use builder_lease_ttl::BUILDER_LEASE_TTL;
pub use builder_queue::BuilderQueue;
pub use builder_queue_error::BuilderQueueError;
pub use builder_queue_filename::BUILDER_QUEUE_FILENAME;
pub use job_kind::JobKind;
mod graph_target;
mod graph_target_key;
mod graph_key;
mod graph_key_of_record;
mod graph_key_layer;
mod graph_runner;
mod builder_queue_enqueue_graph;
mod builder_queue_graph_branches;
mod builder_queue_graph_job;
mod builder_queue_need_graph;
pub use graph_key::GraphKey;
pub use graph_target::GraphTarget;
#[cfg(test)]
mod graph_target_key_tests;
#[cfg(test)]
mod graph_key_of_record_tests;
#[cfg(test)]
mod graph_key_layer_tests;
#[cfg(test)]
mod graph_runner_tests;
#[cfg(test)]
mod builder_queue_enqueue_graph_tests;
#[cfg(test)]
mod builder_queue_graph_branches_tests;
#[cfg(test)]
mod builder_queue_graph_job_tests;
#[cfg(test)]
mod builder_queue_need_graph_tests;
pub use maintenance_root::MAINTENANCE_ROOT;
pub use queue_clock::QueueClock;
pub use queue_state::QueueState;
pub use queued_job::QueuedJob;
pub use system_clock::SystemClock;
#[cfg(test)]
mod queue_test_support;
#[cfg(test)]
mod builder_lease_tests;
#[cfg(test)]
mod builder_lease_drop_tests;
#[cfg(test)]
mod builder_lease_take_tests;
#[cfg(test)]
mod builder_lease_ttl_tests;
#[cfg(test)]
mod builder_queue_clean_up_tests;
#[cfg(test)]
mod builder_queue_close_tests;
#[cfg(test)]
mod builder_queue_complete_tests;
#[cfg(test)]
mod builder_queue_enqueue_tests;
#[cfg(test)]
mod builder_queue_enqueue_with_also_roots_tests;
#[cfg(test)]
mod builder_queue_error_display_tests;
#[cfg(test)]
mod builder_queue_fail_tests;
#[cfg(test)]
mod builder_queue_find_queued_tests;
#[cfg(test)]
mod builder_queue_find_waiting_tests;
#[cfg(test)]
mod builder_queue_hold_also_root_tests;
#[cfg(test)]
mod builder_queue_intake_tests;
#[cfg(test)]
mod builder_queue_has_unclaimed_tests;
#[cfg(test)]
mod builder_queue_is_idle_tests;
#[cfg(test)]
mod builder_queue_jobs_ahead_tests;
#[cfg(test)]
mod builder_queue_kit_call_tests;
#[cfg(test)]
mod builder_queue_lease_tests;
#[cfg(test)]
mod builder_queue_open_tests;
#[cfg(test)]
mod builder_queue_ready_at_tests;
#[cfg(test)]
mod builder_queue_retire_tests;
#[cfg(test)]
mod builder_queue_state_tests;
#[cfg(test)]
mod builder_queue_submit_tests;
#[cfg(test)]
mod builder_queue_take_running_tests;
#[cfg(test)]
mod builder_queue_write_tests;
#[cfg(test)]
mod coalesce_target_tests;
#[cfg(test)]
mod connect_queue_file_tests;
#[cfg(test)]
mod job_kind_is_cold_tests;
#[cfg(test)]
mod job_kind_is_maintenance_tests;
#[cfg(test)]
mod jobs_ahead_tests;
#[cfg(test)]
mod cold_builds_ahead_tests;
#[cfg(test)]
mod job_kind_tests;
#[cfg(test)]
mod kit_job_tests;
#[cfg(test)]
mod maintenance_root_tests;
#[cfg(test)]
mod new_job_id_tests;
#[cfg(test)]
mod next_stamp_tests;
#[cfg(test)]
mod open_kit_tests;
#[cfg(test)]
mod pick_next_tests;
#[cfg(test)]
mod queued_job_also_roots_tests;
#[cfg(test)]
mod queued_job_folder_tests;
#[cfg(test)]
mod queued_job_from_kit_tests;
#[cfg(test)]
mod retry_after_tests;
#[cfg(test)]
mod system_clock_tests;
