mod apply_message;
mod build_ask;
mod build_event;
mod builder_client;
mod builder_client_catch_up_layer;
mod builder_client_catch_up_layer_in;
mod builder_client_catch_up_start_in;
mod builder_client_caught_up;
mod builder_client_caught_up_in;
mod builder_client_check_freshness_asked;
mod builder_client_check_freshness_checked_in;
#[cfg(test)]
mod builder_client_check_freshness_checked_in_tests;
mod builder_client_check_freshness_in;
mod builder_client_clean_up_queue;
mod builder_client_drop;
mod builder_client_ensure;
mod builder_client_ensure_checked_in;
#[cfg(test)]
mod builder_client_ensure_checked_in_tests;
mod builder_client_ensure_in;
mod builder_client_layer_state_asked;
mod builder_client_layer_state_by;
#[cfg(test)]
mod builder_client_layer_state_by_tests;
mod builder_client_layer_state_in;
#[cfg(test)]
mod builder_client_layer_state_in_tests;
mod builder_client_freshness;
mod builder_client_freshness_in;
mod builder_client_index;
mod builder_client_index_in;
mod builder_client_index_in_with_progress;
mod builder_client_init;
mod builder_client_init_in;
mod builder_client_init_in_with_events;
mod builder_client_init_in_with_progress;
mod builder_client_options;
mod builder_client_options_new;
mod builder_client_pid;
mod builder_client_queue_empty;
mod builder_client_queue_place_asked;
mod builder_client_queue_place_by;
#[cfg(test)]
mod builder_client_queue_place_by_tests;
mod builder_client_queue_place_in;
mod builder_client_release;
mod builder_client_release_in;
mod builder_client_remove_index;
mod builder_client_remove_index_entries_in;
mod builder_client_remove_index_in;
mod builder_client_run_maintenance;
mod builder_client_session_start_in;
#[cfg(test)]
mod builder_client_session_start_in_tests;
mod builder_client_start;
mod builder_client_stop;
mod builder_client_register;
mod builder_client_register_in;
mod builder_client_sync_result;
mod builder_client_sync_result_in;
mod sync_answer_of;
mod builder_client_sync_paths;
mod builder_client_sync_paths_in;
mod builder_client_timings;
mod builder_client_timings_default;
mod builder_exited;
mod builder_process_options;
mod builder_process_options_new;
mod client_key;
mod client_rpc;
mod client_rpc_with_progress;
mod client_shared;
mod client_state;
mod ensure_with;
mod deadline_setting;
#[cfg(test)]
mod deadline_setting_tests;
mod exit_grace;
mod exit_idle;
mod exit_job_deadline;
mod freshness_error;
mod idle_exit;
#[cfg(test)]
mod idle_exit_tests;
mod idle_remaining;
#[cfg(test)]
mod idle_remaining_tests;
mod job_log_file;
mod install_stop_signals;
mod watch_stop_signal;
mod line_sender;
mod listen_for_stop;
mod ordinary_exit;
#[cfg(test)]
mod ordinary_exit_tests;
mod process_event;
mod read_builder;
mod read_lines;
mod record_outcome;
mod resend_asks;
mod build;
mod cold_build;
mod pipe_reservations;
mod pipe_reservations_worker_reservations;
#[cfg(test)]
mod pipe_reservations_tests;
mod run_builder;
mod run_worker;
#[cfg(test)]
mod run_worker_tests;
mod run_worker_with;
mod serve;
mod worker_hooks;
mod running_builder;
mod schedule_restart;
#[cfg(unix)]
mod server_gone;
#[cfg(all(test, unix))]
mod server_gone_tests;
mod server_pid_value;
mod spawn_builder;
mod start_service;
mod start_until_stopped;
mod state_lock;
mod state_lock_drop;
mod stop_stale_builder;
#[cfg(test)]
mod stop_stale_builder_tests;
mod supervise;
mod take_state_lock;
mod when_up;
pub use ::builder::OverCeiling;
pub use build_event::BuildEvent;
pub use builder_client::BuilderClient;
pub use builder_client_options::BuilderClientOptions;
pub use builder_client_timings::BuilderClientTimings;
pub use builder_process_options::BuilderProcessOptions;
pub use freshness_error::FreshnessError;
pub use run_builder::run_builder;
pub use run_worker::run_worker;
pub use run_worker_with::run_worker_with;
pub use worker_hooks::WorkerHooks;
pub use stop_stale_builder::stop_stale_builder;
#[cfg(any(test, feature = "test-support"))]
pub mod stand_in_builder;
#[cfg(test)]
mod builder_client_test_support;
#[cfg(test)]
mod apply_message_tests;
#[cfg(test)]
mod builder_client_catch_up_layer_in_tests;
#[cfg(test)]
mod builder_client_catch_up_start_in_tests;
#[cfg(test)]
mod builder_client_caught_up_tests;
#[cfg(test)]
mod builder_client_caught_up_in_tests;
#[cfg(test)]
mod builder_client_clean_up_queue_tests;
#[cfg(test)]
mod builder_client_check_freshness_in_tests;
#[cfg(test)]
mod builder_client_drop_tests;
#[cfg(test)]
mod builder_client_ensure_tests;
#[cfg(test)]
mod builder_client_ensure_in_tests;
#[cfg(test)]
mod builder_client_freshness_tests;
#[cfg(test)]
mod builder_client_freshness_in_tests;
#[cfg(test)]
mod builder_client_index_tests;
#[cfg(test)]
mod builder_client_index_in_with_progress_tests;
#[cfg(test)]
mod builder_client_init_tests;
#[cfg(test)]
mod builder_client_init_in_tests;
#[cfg(test)]
mod builder_client_init_in_with_events_tests;
#[cfg(test)]
mod builder_client_init_in_with_progress_tests;
#[cfg(test)]
mod builder_client_options_new_tests;
#[cfg(test)]
mod builder_client_pid_tests;
#[cfg(test)]
mod builder_client_queue_empty_tests;
#[cfg(test)]
mod builder_client_queue_place_in_tests;
#[cfg(test)]
mod builder_client_release_tests;
#[cfg(test)]
mod builder_client_release_in_tests;
#[cfg(test)]
mod builder_client_remove_index_tests;
#[cfg(test)]
mod builder_client_remove_index_in_tests;
#[cfg(test)]
mod builder_client_remove_index_entries_in_tests;
#[cfg(test)]
mod builder_client_run_maintenance_tests;
#[cfg(test)]
mod builder_client_start_tests;
#[cfg(test)]
mod builder_client_stop_tests;
#[cfg(test)]
mod builder_client_register_tests;
#[cfg(test)]
mod builder_client_register_in_tests;
#[cfg(test)]
mod builder_client_sync_result_tests;
#[cfg(test)]
mod builder_client_sync_result_in_tests;
#[cfg(test)]
mod sync_answer_of_tests;
#[cfg(test)]
mod builder_client_sync_paths_tests;
#[cfg(test)]
mod builder_client_sync_paths_in_tests;
#[cfg(test)]
mod builder_client_timings_default_tests;
#[cfg(test)]
mod builder_exited_tests;
#[cfg(test)]
mod client_key_tests;
#[cfg(test)]
mod client_rpc_tests;
#[cfg(test)]
mod client_rpc_with_progress_tests;
#[cfg(test)]
mod ensure_with_tests;
#[cfg(test)]
mod read_builder_tests;
#[cfg(test)]
mod record_outcome_tests;
#[cfg(test)]
mod resend_asks_tests;
#[cfg(test)]
mod schedule_restart_tests;
#[cfg(test)]
mod server_pid_value_tests;
#[cfg(test)]
mod spawn_builder_tests;
#[cfg(test)]
mod supervise_tests;
#[cfg(test)]
mod when_up_tests;
#[cfg(test)]
mod builder_process_options_new_tests;
#[cfg(test)]
mod exit_grace_tests;
#[cfg(test)]
mod job_log_file_tests;
#[cfg(test)]
mod line_sender_tests;
#[cfg(test)]
mod read_lines_tests;
#[cfg(test)]
mod run_builder_tests;
#[cfg(test)]
mod start_service_tests;
#[cfg(test)]
mod take_state_lock_tests;
#[cfg(test)]
mod install_stop_signals_tests;
#[cfg(test)]
mod watch_stop_signal_tests;
#[cfg(test)]
mod listen_for_stop_tests;
#[cfg(test)]
mod start_until_stopped_tests;
