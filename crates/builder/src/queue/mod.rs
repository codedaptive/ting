//! The index builder's job queue (SPEC items 9 and 10), the fork's `JobQueue` (`src/extensions/host/builder/
//! queue.ts`) on a QueueKit file so its jobs outlive the builder process.
//!
//! `BuilderQueue` is the queue, one method per file; `JobKind`, `QueuedJob` and `QueueState` are what goes in and
//! comes out; `QueueClock` is the time it decides by. The rest are its private pieces: the order (`pick_next`),
//! coalescing (`coalesce_target`), the retry rule (`retry_after`), the Kit drain lease (`BuilderLease`), and the
//! QueueKit file underneath, with failed-commit reconnects (`BuilderQueue::kit_call`).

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
mod builder_queue_intake;
mod builder_queue_is_idle;
mod builder_queue_jobs_ahead;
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
mod connect_queue_file;
mod job_kind;
mod job_kind_is_cold;
mod job_kind_is_maintenance;
mod jobs_ahead;
mod kit_job;
mod maintenance_root;
mod new_job_id;
mod next_stamp;
mod open_kit;
mod pick_next;
mod queue_clock;
mod queue_state;
mod queued_job;
mod queued_job_from_kit;
mod retry_after;
mod system_clock;
pub use builder_lease_ttl::BUILDER_LEASE_TTL;
pub use builder_queue::BuilderQueue;
pub use builder_queue_error::BuilderQueueError;
pub use builder_queue_filename::BUILDER_QUEUE_FILENAME;
pub use job_kind::JobKind;
pub use maintenance_root::MAINTENANCE_ROOT;
pub use queue_clock::QueueClock;
pub use queue_state::QueueState;
pub use queued_job::QueuedJob;
pub use system_clock::SystemClock;
#[cfg(test)]
pub(crate) mod queue_test_support;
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
mod builder_queue_intake_tests;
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
