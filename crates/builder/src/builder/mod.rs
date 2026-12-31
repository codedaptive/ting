mod admit_cold_build;
#[cfg(test)]
mod cold_reservation_book_fit_tests;
#[cfg(test)]
mod cold_reservation_book_release_tests;
mod asked_key;
#[cfg(test)]
mod asked_key_tests;
mod await_init_under_way;
mod await_registered_job;
mod await_job;
mod await_job_until;
mod await_explicit_build;
mod await_layer_open;
mod await_sync_work;
mod await_work_under_way;
mod catch_job_panic;
mod panic_message;
mod queued_job;
mod under_way_end;
mod builder_freshness;
mod watch_kind;
mod builder_push;
mod builder_reply;
mod builder_request;
mod builder_request_from_line;
mod builder_request_id;
mod builder_service;
mod builder_service_cold_reserved_bytes;
mod builder_service_drop;
mod builder_service_freshness;
mod builder_service_freshness_in;
mod builder_service_watch_kind_in;
mod builder_service_handle;
mod builder_service_options;
mod builder_service_queue_state;
mod builder_service_serve;
mod builder_service_start;
mod builder_service_stop;
mod builder_timings;
mod builder_timings_default;
mod builder_to_server;
mod builder_to_server_to_line;
mod build_answer;
mod build_finished;
#[cfg(test)]
mod build_finished_tests;
mod build_answer_from;
mod build_progress;
mod build_progress_from;
mod build_outcome;
mod catch_up_layer;
mod catch_up_outcome;
mod catch_up_owed_after;
mod catch_up_start;
mod caught_up;
mod ceiling_reply;
mod clean_up_queue;
mod check_freshness_of;
mod claim_init_root;
mod close_held_root;
mod close_released_store;
mod cold_init;
mod cold_reservation_book;
mod cold_reservation_book_fit;
mod cold_reservation_book_release;
mod cold_reservation_book_total;
mod cold_start;
mod decide_cold_start;
mod explicit_build;
mod cold_build_delay;
mod cold_build_delay_wait;
mod cold_build_job;
mod finish_build;
mod start_without_build;
mod cold_build_refusal;
mod detach_progress_request;
mod cold_build_root;
mod queue_cold_build;
mod cold_build_knob_delay;
mod cold_build_knob_wait;
mod discard_abandoned_root;
mod ensure_outcome;
mod ensure_root;
mod finish_job;
mod format_job_line;
mod freshness_of;
mod freshness_check;
mod admit_paths;
mod guard_paths;
mod path_admission;
mod handle_request;
mod hold;
mod hold_indexed;
mod hold_key;
mod hold_watch_kind;
mod hold_key_of;
mod hold_phase;
mod hold_result;
mod hold_search;
mod hold_root;
mod housekeeping_hook;
mod index_root;
mod init_answer;
mod init_claim;
mod init_root;
mod check_deadlines;
mod cut_short_faults;
mod deadline_action;
mod builder_service_deadline_exit;
mod deadline_tick;
#[cfg(test)]
mod deadline_tick_tests;
mod deadline_verdict;
mod job_clock;
mod job_deadline;
mod job_deadline_at;
mod job_time_left;
mod job_deadline_limit;
mod stop_message;
mod job_event;
mod job_outcome;
mod join_runners;
mod job_cold_reservation;
mod job_start;
mod kind_name;
mod layer_finished;
#[cfg(test)]
mod layer_finished_tests;
mod layer_state;
mod layer_state_of;
#[cfg(test)]
mod layer_state_of_tests;
#[cfg(test)]
mod layer_state_tests;
mod lineage_refusal;
mod lock_unavailable;
mod maintenance;
mod nearest_root;
#[cfg(test)]
mod nearest_root_tests;
mod open_index_writer;
mod begin_open;
mod install;
mod prior_build;
mod open_job;
mod open_catch_up_owed;
mod early_watch;
mod pre_install_buffer;
mod pre_install_replay;
mod buffered_answer;
mod fail_open;
mod fail_if_gone;
mod open_layer_base;
mod layer_open_mode;
mod open_own_layer;
mod open_status_own_layer;
mod open_status_own_layer_with;
#[cfg(test)]
mod open_status_own_layer_with_tests;
mod open_own_layer_with;
mod open_own_view;
mod open_own_view_pinned;
mod open_as_recorded;
mod open_over;
mod open_own_view_with_root_graph;
#[cfg(test)]
mod open_own_view_with_root_graph_tests;
mod own_view_with_root_graph;
mod open_pinned_chain;
mod chain_branches;
mod current_generation;
mod recorded_required_chain;
mod recorded_lineage_folders;
#[cfg(test)]
mod recorded_lineage_folders_tests;
mod own_layer_fresh;
mod paths_to_reconcile;
#[cfg(test)]
mod paths_to_reconcile_tests;
mod own_layer_key;
#[cfg(test)]
mod own_layer_key_tests;
mod own_generation_job;
mod own_generation_opened;
mod own_generation_progress;
mod build_own_generation;
mod generation_continues;
mod prepare_own_generation;
#[cfg(test)]
mod chain_of_steps;
mod same_shape;
#[cfg(test)]
mod same_shape_tests;
mod same_steps;
#[cfg(test)]
mod same_steps_tests;
mod stopped_open_message;
mod sync_own_edits;
mod own_generation_failure;
mod own_generation_inputs;
#[cfg(test)]
mod own_generation_inputs_tests;
mod held_generation_identity;
mod pinned_graphs;
#[cfg(test)]
mod pinned_graphs_tests;
mod own_generation_target;
mod publish_own_generation;
mod sync_own_generation;
mod own_generation_record;
#[cfg(test)]
mod own_generation_record_tests;
mod over_ceiling;
mod over_ceiling_message;
mod paths_sync;
mod poll_deadlines;
#[cfg(test)]
mod poll_deadlines_tests;
mod poll_holds;
mod poll_tick;
mod progress_thinning;
mod progress_thinning_keep;
mod push_build_progress;
mod push_queue_places;
mod queue_place;
mod queue_at_session_start;
#[cfg(test)]
mod queue_at_session_start_tests;
mod queue_catch_up;
mod queue_empty;
mod queue_place_of;
mod queue_places_due;
mod send_queue_places;
mod send_places_after_unlock;
mod queue_open;
mod queue_layer_build;
#[cfg(test)]
mod queue_layer_build_tests;
mod queue_owed_catch_up;
mod queue_watch_sync;
mod read_layer_currency_in;
mod rearm_watch;
mod rebuild_beside;
#[cfg(test)]
mod rebuild_beside_tests;
mod rebuild_in_progress_message;
mod rebuild_own_layer;
mod retry_failed_graph;
mod discard_older_index;
mod hold_index_file;
mod own_layer_built;
mod uninit_stopping_message;
mod refusal_reason;
mod refused_discard_outcome;
mod refused_path;
mod refresh_registry_watches;
mod registry_watch_set;
mod register_root;
#[cfg(test)]
mod register_root_tests;
mod request_layer_build;
mod record_deadline_failure;
#[cfg(test)]
mod record_deadline_failure_tests;
mod settle_owed;
#[cfg(test)]
mod settle_owed_tests;
mod clear_layer_failure;
#[cfg(test)]
mod clear_layer_failure_tests;
mod end_job_clock;
#[cfg(test)]
mod end_job_clock_tests;
mod take_open_writer;
#[cfg(test)]
mod take_open_writer_tests;
mod wait_for_bases;
#[cfg(test)]
mod wait_for_bases_tests;
mod base_wait;
mod wait_on_graph;
mod graph_need;
mod needed_graph;
#[cfg(test)]
mod needed_graph_tests;
mod layer_graph_need;
#[cfg(test)]
mod layer_graph_need_tests;
mod layer_graph_wait;
mod root_from_nothing;
mod branch_move_targets;
#[cfg(test)]
mod branch_move_targets_tests;
mod pinned_branch_moves;
#[cfg(test)]
mod pinned_branch_moves_tests;
mod queue_branch_moves;
mod moved_branch_parent;
#[cfg(test)]
mod moved_branch_parent_tests;
mod run_graph_job;
#[cfg(any(test, feature = "test-support"))]
mod builder_service_on_graph_before_publish;
#[cfg(any(test, feature = "test-support"))]
mod builder_service_on_graph_before_seal;
#[cfg(any(test, feature = "test-support"))]
mod builder_service_on_graph_search_fill;
#[cfg(any(test, feature = "test-support"))]
mod builder_service_on_own_generation_build;
#[cfg(any(test, feature = "test-support"))]
mod builder_service_prepare_own_generation_beside_held;
#[cfg(any(test, feature = "test-support"))]
mod graph_before_seal_hook;
#[cfg(any(test, feature = "test-support"))]
mod graph_search_fill_hook;
#[cfg(any(test, feature = "test-support"))]
mod own_generation_build_hook;
mod branch_tips_now;
#[cfg(test)]
mod branch_tips_now_tests;
mod build_graph_file;
mod discard_graph;
mod end_registry_job;
mod end_stale_registry_jobs;
mod fill_graph_search;
mod finish_graph_file;
mod graph_prepared;
mod graph_preparing_tree;
#[cfg(test)]
mod graph_preparing_tree_tests;
mod newest_graph_source;
#[cfg(test)]
mod newest_graph_source_tests;
mod open_graph_chain;
mod open_preparing_graph;
mod prepare_graph_job;
mod publish_graph_file;
mod snapshot_graph_source;
mod bring_root_to_commit;
mod copy_graph_over_moved_parent;
mod copy_graph_to_commit;
mod graph_chain;
#[cfg(test)]
mod graph_chain_tests;
mod graph_from_nothing;
mod parent_graph_commit;
mod paths_to_bring;
#[cfg(test)]
mod paths_to_bring_tests;
mod sync_tree_paths;
mod bring_layer_paths;
mod bring_layer_over_parent;
mod parent_graph;
mod parent_place;
mod scope_file_changed;
#[cfg(test)]
mod scope_file_changed_tests;
mod graph_rule_files;
mod graph_scope_paths;
mod retire;
#[cfg(test)]
mod request_layer_build_tests;
mod rehold_root;
mod release_every_hold;
mod release_end;
mod release_hold;
mod release_root;
mod remove_entries_and_record;
mod remove_index_entries;
mod remove_index_root;
mod remove_linked_index;
mod remove_missing_index;
mod removal_refusal;
mod remove_under_locks;
mod index_removal;
mod kept_index_entry;
mod kept_index_reason;
mod kept_index_reason_from;
mod ready_root;
mod root_initialized;
mod root_key;
mod run_cold_build;
#[cfg(test)]
mod run_cold_build_tests;
mod service_state_take_build;
#[cfg(test)]
mod service_state_take_build_tests;
mod run_job;
mod run_jobs;
mod builder_service_runners;
mod dispatch_runners;
mod job_gate_wait;
mod wait_for_jobs;
#[cfg(test)]
mod job_gate_wait_tests;
#[cfg(test)]
mod builder_service_runners_tests;
#[cfg(test)]
mod dispatch_runners_tests;
mod service_shared;
mod session_start_queued;
#[cfg(test)]
mod session_start_queued_tests;
mod service_state;
mod state_guard;
mod service_shared_new;
mod service_shared_lock;
mod service_shared_wait;
mod service_shared_notify;
mod service_shared_log;
mod service_shared_job_line;
mod service_shared_publish_status;
mod service_shared_status_view;
mod service_shared_try_lock_state;
mod service_shared_wait_for_change;
mod service_shared_registry;
mod service_shared_reopen_registry;
mod service_shared_read_registry;
mod state_guard_deref;
mod state_guard_deref_mut;
mod state_guard_new;
mod state_guard_publish;
mod state_guard_with_unlocked;
mod state_guard_drop;
mod status_view;
mod status_view_layer_state;
mod status_view_new;
mod status_view_queue_place;
#[cfg(test)]
mod status_view_tests;
mod start_hold_watch;
mod start_lineage_watch;
mod current_watch_paths;
#[cfg(test)]
mod current_watch_paths_tests;
mod note_lineage_event;
#[cfg(test)]
mod note_lineage_event_tests;
mod lineage_event;
mod arm_lineage_watch;
mod rearm_lineage_watch;
mod stop_watch;
mod store_close;
mod store_use;
mod store_use_deref;
mod use_record;
mod use_record_drop;
mod sync_hold;
mod sync_hold_of;
mod sync_job;
mod sync_current_generation;
mod sync_paths_root;
mod sync_reply;
mod sync_root;
mod sync_work_queued;
mod wait_for_opening;
mod opens_hold;
#[cfg(test)]
mod opens_hold_tests;
mod sync_answer;
mod sync_answer_from;
mod take_writer_in;
mod admit_without_key_restore;
mod ting_store_absent;
mod unbuilt_directory;
mod index_result_from;
#[cfg(test)]
mod index_result_from_tests;
mod unbounded_reservations;
#[cfg(test)]
mod unbounded_reservations_tests;
mod worker_built;
#[cfg(test)]
mod worker_built_tests;
mod worker_built_from;
#[cfg(test)]
mod worker_built_from_tests;
mod build_failure;
mod build_failure_from;
mod build_failure_of;
#[cfg(test)]
mod build_failure_of_tests;
mod cold_build_options;
#[cfg(test)]
mod cold_build_options_tests;
pub use build_failure::BuildFailure;
pub use build_failure_of::build_failure_of;
pub use cold_build_options::cold_build_options;
pub use end_stale_registry_jobs::end_stale_registry_jobs;
pub use panic_message::panic_message;
mod reservation;
mod reservation_drop;
mod drive_worker;
#[cfg(test)]
mod drive_worker_tests;
mod worker;
mod worker_drop;
mod run_in_worker;
mod spawn_worker;
mod worker_command;
mod worker_job;
#[cfg(test)]
mod worker_job_tests;
mod worker_message;
#[cfg(test)]
mod worker_message_tests;
mod worker_outcome;
#[cfg(test)]
mod worker_outcome_tests;
mod worker_request;
#[cfg(test)]
mod worker_request_tests;
mod worker_reservations;
#[cfg(any(test, feature = "test-support"))]
mod worker_reservations_contract;
#[cfg(any(test, feature = "test-support"))]
pub use worker_reservations_contract::check_reservations_contract;
#[cfg(test)]
mod worker_reservations_tests;

pub use unbounded_reservations::UnboundedReservations;
pub use worker_built::WorkerBuilt;
pub use worker_command::WorkerCommand;
pub use worker_job::WorkerJob;
pub use worker_message::WorkerMessage;
pub use worker_outcome::WorkerOutcome;
pub use worker_request::WorkerRequest;
pub use worker_reservations::WorkerReservations;

pub use builder_freshness::BuilderFreshness;
pub use freshness_check::FreshnessCheck;
pub use watch_kind::WatchKind;
pub use build_answer::BuildAnswer;
pub use build_progress::BuildProgress;
pub use builder_push::BuilderPush;
pub use over_ceiling::OverCeiling;
pub use queue_place::QueuePlace;
pub use builder_reply::BuilderReply;
pub use builder_request::BuilderRequest;
pub use builder_service::BuilderService;
pub use builder_service_options::BuilderServiceOptions;
pub use builder_timings::BuilderTimings;
pub use builder_to_server::BuilderToServer;
pub use catch_up_outcome::CatchUpOutcome;
pub use ensure_outcome::EnsureOutcome;
pub use layer_state::LayerState;
pub use index_removal::IndexRemoval;
pub use init_answer::InitAnswer;
pub use kept_index_entry::KeptIndexEntry;
pub use kept_index_reason::KeptIndexReason;
pub use format_job_line::format_job_line;
pub use build_finished::build_finished;
pub use layer_finished::layer_finished;
pub use open_layer_base::open_layer_base;
pub use open_own_layer::open_own_layer;
pub use open_status_own_layer::open_status_own_layer;
pub use open_status_own_layer_with::open_status_own_layer_with;
pub use open_own_view_with_root_graph::open_own_view_with_root_graph;
pub use own_view_with_root_graph::OwnViewWithRootGraph;
pub use read_layer_currency_in::read_layer_currency_in;
pub use rebuild_in_progress_message::REBUILD_IN_PROGRESS_MESSAGE;
pub use uninit_stopping_message::UNINIT_STOPPING_MESSAGE;
pub use housekeeping_hook::HousekeepingHook;
pub use job_event::JobEvent;
pub use maintenance::MaintenanceReport;
pub use maintenance::MaintenanceStep;
pub use maintenance::StepOutcome;
pub use admit_paths::admit_paths;
pub use path_admission::PathAdmission;
pub use paths_sync::PathsSync;
pub use refusal_reason::RefusalReason;
pub use refused_path::RefusedPath;
pub use session_start_queued::SessionStartQueued;
pub use sync_answer::SyncAnswer;
pub use unbuilt_directory::UnbuiltDirectory;
#[cfg(any(test, feature = "test-support"))]
pub(crate) use self::stop_grace::StopGrace;
#[cfg(any(test, feature = "test-support"))]
pub use self::stop_grace_record::take_stop_graces;
#[cfg(any(test, feature = "test-support"))]
mod builder_service_await_teardown;
#[cfg(any(test, feature = "test-support"))]
mod stop_grace;
#[cfg(any(test, feature = "test-support"))]
mod stop_grace_record;
#[cfg(test)]
mod builder_test_support;
#[cfg(test)]
mod test_service;
#[cfg(test)]
mod builder_test_support_tests;
#[cfg(test)]
mod await_job_tests;
#[cfg(test)]
mod admit_cold_build_tests;
#[cfg(test)]
mod await_job_until_tests;
#[cfg(test)]
mod await_registered_job_tests;
#[cfg(test)]
mod await_work_under_way_tests;
#[cfg(test)]
mod catch_job_panic_tests;
#[cfg(test)]
mod panic_message_tests;
#[cfg(test)]
mod queued_job_tests;
#[cfg(test)]
mod builder_request_from_line_tests;
#[cfg(test)]
mod builder_request_id_tests;
#[cfg(test)]
mod check_freshness_of_tests;
#[cfg(test)]
mod freshness_check_tests;
#[cfg(test)]
mod hold_watch_kind_tests;
#[cfg(test)]
mod builder_service_await_teardown_tests;
#[cfg(test)]
mod builder_service_freshness_in_tests;
#[cfg(test)]
mod builder_service_freshness_tests;
#[cfg(test)]
mod builder_service_handle_tests;
#[cfg(test)]
mod builder_service_queue_state_tests;
#[cfg(test)]
mod builder_service_serve_tests;
#[cfg(test)]
mod builder_service_stop_tests;
#[cfg(test)]
mod builder_timings_default_tests;
#[cfg(test)]
mod builder_to_server_to_line_tests;
#[cfg(test)]
mod catch_up_layer_tests;
#[cfg(test)]
mod catch_up_outcome_tests;
#[cfg(test)]
mod catch_up_owed_after_tests;
#[cfg(test)]
mod catch_up_start_tests;
#[cfg(test)]
mod caught_up_tests;
#[cfg(test)]
mod ceiling_reply_tests;
#[cfg(test)]
mod clean_up_queue_tests;
#[cfg(test)]
mod claim_init_root_tests;
#[cfg(test)]
mod close_held_root_tests;
#[cfg(test)]
mod close_released_store_tests;
#[cfg(test)]
mod build_outcome_tests;
#[cfg(test)]
mod build_answer_from_tests;
#[cfg(test)]
mod build_progress_tests;
#[cfg(test)]
mod build_progress_from_tests;
#[cfg(test)]
mod cold_build_delay_tests;
#[cfg(test)]
mod cold_build_delay_wait_tests;
#[cfg(test)]
mod cold_build_job_tests;
#[cfg(test)]
mod cold_build_root_tests;
#[cfg(test)]
mod cold_build_knob_delay_tests;
#[cfg(test)]
mod cold_build_knob_wait_tests;
#[cfg(test)]
mod detach_progress_request_tests;
#[cfg(test)]
mod discard_abandoned_root_tests;
#[cfg(test)]
mod ensure_outcome_tests;
#[cfg(test)]
mod ensure_root_tests;
#[cfg(test)]
mod finish_job_tests;
#[cfg(test)]
mod check_deadlines_tests;
#[cfg(test)]
mod cut_short_faults_tests;
#[cfg(test)]
mod deadline_verdict_tests;
#[cfg(test)]
mod job_deadline_tests;
#[cfg(test)]
mod job_deadline_at_tests;
#[cfg(test)]
mod job_time_left_tests;
#[cfg(test)]
mod stop_message_tests;
#[cfg(test)]
mod format_job_line_tests;
#[cfg(test)]
mod freshness_of_tests;
#[cfg(test)]
mod guard_paths_tests;
#[cfg(test)]
mod handle_request_tests;
#[cfg(test)]
mod hold_indexed_tests;
#[cfg(test)]
mod hold_key_of_tests;
#[cfg(test)]
mod hold_root_tests;
#[cfg(test)]
mod integration;
#[cfg(test)]
mod join_runners_tests;
#[cfg(test)]
mod kind_name_tests;
#[cfg(test)]
mod lock_unavailable_tests;
#[cfg(test)]
mod open_index_writer_tests;
#[cfg(test)]
mod install_tests;
#[cfg(test)]
mod open_job_tests;
#[cfg(test)]
mod open_catch_up_owed_tests;
#[cfg(test)]
mod pre_install_buffer_tests;
#[cfg(test)]
mod buffered_answer_tests;
#[cfg(test)]
mod paths_sync_tests;
#[cfg(test)]
mod pending_push_tests;
#[cfg(test)]
mod poll_holds_tests;
#[cfg(test)]
mod poll_tick_tests;
#[cfg(test)]
mod progress_thinning_keep_tests;
#[cfg(test)]
mod push_build_progress_tests;
#[cfg(test)]
mod push_queue_places_tests;
#[cfg(test)]
mod queue_places_due_tests;
#[cfg(test)]
mod send_queue_places_tests;
#[cfg(test)]
mod send_places_after_unlock_tests;
#[cfg(test)]
mod queue_catch_up_tests;
#[cfg(test)]
mod queue_empty_tests;
#[cfg(test)]
mod queue_place_of_tests;
#[cfg(test)]
mod queue_place_tests;
#[cfg(test)]
mod queue_open_tests;
#[cfg(test)]
mod queue_owed_catch_up_tests;
#[cfg(test)]
mod queue_watch_sync_tests;
#[cfg(test)]
mod queue_branch_moves_tests;
#[cfg(test)]
mod rearm_lineage_watch_tests;
#[cfg(test)]
mod run_graph_job_tests;
#[cfg(test)]
mod rearm_watch_tests;
#[cfg(test)]
mod rebuild_in_progress_message_tests;
#[cfg(test)]
mod refused_discard_outcome_tests;
#[cfg(test)]
mod rehold_root_tests;
#[cfg(test)]
mod release_every_hold_tests;
#[cfg(test)]
mod release_hold_tests;
#[cfg(test)]
mod kept_index_reason_from_tests;
#[cfg(test)]
mod removal_refusal_tests;
#[cfg(test)]
mod remove_index_root_tests;
#[cfg(test)]
mod store_use_tests;
#[cfg(test)]
mod release_root_tests;
#[cfg(test)]
mod root_key_tests;
#[cfg(test)]
mod run_job_tests;
#[cfg(test)]
mod run_jobs_tests;
#[cfg(test)]
mod decide_cold_start_tests;
#[cfg(test)]
mod service_shared_tests;
#[cfg(test)]
mod service_state_tests;
#[cfg(test)]
mod start_hold_watch_tests;
#[cfg(test)]
mod stop_grace_tests;
#[cfg(test)]
mod stop_grace_record_tests;
#[cfg(test)]
mod stop_watch_tests;
#[cfg(test)]
mod sync_job_tests;
#[cfg(test)]
mod sync_hold_of_tests;
#[cfg(test)]
mod sync_reply_tests;
#[cfg(test)]
mod sync_root_tests;
#[cfg(test)]
mod sync_answer_from_tests;
#[cfg(test)]
mod unbuilt_directory_tests;
mod builder_service_is_idle;
#[cfg(test)]
mod builder_service_is_idle_tests;
