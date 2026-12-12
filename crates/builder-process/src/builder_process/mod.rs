//! The index builder as a process (SPEC item 9; the fork's `builder/` `main.ts` and `client.ts`).
//!
//! `run_builder` runs a `BuilderService` on JSON lines over stdin and stdout, one builder per machine state folder,
//! until a pipe closes or a stop signal arrives; `BuilderProcessOptions` supplies the settings (`new` for defaults).
//! Private to it: the state folder's lock (`take_state_lock`, a `StateLock` on `builder.pid`), the service's start
//! past a dead builder's queue lease (`start_service`), the pipe's two ends (`read_lines`, `line_sender`) and the
//! events between them (`ProcessEvent`), the job log file (`job_log_file`) and the exit grace setting (`exit_grace`).
//!
//! `BuilderClient` is the server's side: it runs the builder as a child (`BuilderClientOptions`, its waits in
//! `BuilderClientTimings`), restarts it, and asks it again for what it held. It has the builder build a root's index
//! (`BuilderClient::init`, `BuilderClient::index`; `BuilderClient::init_in_with_progress` and
//! `BuilderClient::index_in_with_progress` also hand the caller the build's progress), delete it
//! (`BuilderClient::remove_index`) and sync a root with its whole result (`BuilderClient::sync_result`), each answered
//! when the builder is done. A reader asks it whether a layer root can answer (`BuilderClient::layer_ready`, a
//! `LayerReadiness`), which has the builder catch the layer up when it is not current, and has it catch a held root up
//! within a bound (`BuilderClient::catch_up_layer`). Every call that names a root has an `_in` form
//! (`BuilderClient::ensure_in`, `BuilderClient::sync_result_in` and the rest) that takes the index folder (SPEC rule
//! 39); the plain form is the `_in` form for the default folder, and the client keeps each root's holds per folder.
//! Private to it: the state behind one lock (`ClientShared`, `ClientState`, the `RunningBuilder` and each `BuildAsk`),
//! the child's start and reader thread (`spawn_builder`, `read_builder`, `supervise`), and the steps they share
//! (`client_rpc`, `client_rpc_with_progress`, `when_up`, `ensure_with`, `apply_message`, `record_outcome`,
//! `resend_asks`, `builder_exited`, `schedule_restart`, `client_key`).
//!
//! For tests (and, under the `test-support` feature, other crates' tests), `stand_in_builder` runs a `/bin/sh`
//! stand-in builder through a client.

mod apply_message;
mod build_ask;
mod builder_client;
mod builder_client_catch_up_layer;
mod builder_client_catch_up_layer_in;
mod builder_client_caught_up;
mod builder_client_caught_up_in;
mod builder_client_clean_up_queue;
mod builder_client_drop;
mod builder_client_ensure;
mod builder_client_ensure_in;
mod builder_client_ensure_open_in;
mod builder_client_layer_ready;
mod builder_client_layer_ready_in;
mod builder_client_freshness;
mod builder_client_freshness_in;
mod builder_client_index;
mod builder_client_index_in;
mod builder_client_index_in_with_progress;
mod builder_client_init;
mod builder_client_init_in;
mod builder_client_init_in_with_progress;
mod builder_client_options;
mod builder_client_options_new;
mod builder_client_pid;
mod builder_client_release;
mod builder_client_release_in;
mod builder_client_remove_index;
mod builder_client_remove_index_in;
mod builder_client_run_maintenance;
mod builder_client_seed_worktree_in;
mod builder_client_start;
mod builder_client_stop;
mod builder_client_register;
mod builder_client_register_in;
mod builder_client_sync_result;
mod builder_client_sync_result_in;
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
mod exit_grace;
mod hold_idle_timeout;
mod job_log_file;
mod layer_readiness;
mod install_stop_signals;
mod watch_stop_signal;
mod line_sender;
mod listen_for_stop;
mod process_event;
mod read_builder;
mod read_lines;
mod record_outcome;
mod resend_asks;
mod run_builder;
mod running_builder;
mod schedule_restart;
mod server_pid_value;
mod spawn_builder;
mod start_service;
mod start_until_stopped;
mod state_lock;
mod state_lock_drop;
mod supervise;
mod take_state_lock;
mod when_up;
pub use builder_client::BuilderClient;
pub use builder_client_options::BuilderClientOptions;
pub use builder_client_timings::BuilderClientTimings;
pub use builder_process_options::BuilderProcessOptions;
pub use layer_readiness::LayerReadiness;
pub use run_builder::run_builder;
#[cfg(any(test, feature = "test-support"))]
pub mod stand_in_builder;
#[cfg(test)]
mod builder_client_test_support;
#[cfg(test)]
mod apply_message_tests;
#[cfg(test)]
mod builder_client_catch_up_layer_in_tests;
#[cfg(test)]
mod builder_client_caught_up_tests;
#[cfg(test)]
mod builder_client_caught_up_in_tests;
#[cfg(test)]
mod builder_client_clean_up_queue_tests;
#[cfg(test)]
mod builder_client_drop_tests;
#[cfg(test)]
mod builder_client_ensure_tests;
#[cfg(test)]
mod builder_client_ensure_in_tests;
#[cfg(test)]
mod builder_client_ensure_open_in_tests;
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
mod builder_client_init_in_with_progress_tests;
#[cfg(test)]
mod builder_client_options_new_tests;
#[cfg(test)]
mod builder_client_pid_tests;
#[cfg(test)]
mod builder_client_release_tests;
#[cfg(test)]
mod builder_client_release_in_tests;
#[cfg(test)]
mod builder_client_remove_index_tests;
#[cfg(test)]
mod builder_client_remove_index_in_tests;
#[cfg(test)]
mod builder_client_run_maintenance_tests;
#[cfg(test)]
mod builder_client_seed_worktree_in_tests;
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
mod hold_idle_timeout_tests;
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
