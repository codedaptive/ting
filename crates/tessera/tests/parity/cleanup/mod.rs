//! The cleanup regression for the parity harness. The harness's shell scripts run from a copied sandbox against a fake
//! tool adapter and tiny local repos; real local processes stand in for the fork's server and builder. Each test
//! proves one part of the cleanup contract: a run removes its repos, indexes, state and homes only after proven stop
//! and log archival (success, failure or a signal); an unproved stop or failed archive retains resources and fails the run.
//! The parent reports a child's failure without sweeping that child's resources; pre-existing paths, caches and linked
//! targets are preserved. Support modules are small helpers; tests live in `*_tests.rs` and `guard_regressions.rs`.
mod base_env;
mod build_corpus;
mod build_sandbox;
mod clean_command;
mod commit_tree;
mod copy_dir;
mod copy_harness;
mod copy_lineage;
mod fake_log;
mod fork_commit;
mod git;
mod guard_audit;
mod guard_env;
mod guard_event;
mod guard_evidence_pid;
mod guard_fixture;
mod guard_force_stop;
mod guard_hang_guard_set;
mod guard_observation_clock;
mod guard_observation_clock_at;
mod guard_observation_controller;
mod guard_observation_expired;
mod guard_observation_kernel_pending;
mod guard_observation_probe;
mod guard_observation_round;
mod guard_observation_script;
mod guard_observation_step;
mod guard_observe;
mod guard_output;
mod guard_probe_capture;
mod guard_probe_classify;
mod guard_probe_fact;
mod guard_probe_group_absent;
mod guard_probe_proof;
mod guard_probe_restore;
mod guard_process;
mod guard_reap_commands;
mod guard_reap_inspections;
mod guard_reaper;
mod guard_registry;
mod guard_registry_ready;
mod guard_replay;
mod guard_report;
mod guard_signal;
mod guard_spawn;
mod guard_spawn_reaped;
mod guard_spawn_registered;
mod guard_stop;
mod guard_teardown;
mod guard_teardown_with;
mod install_fake_fork;
mod install_fake_tool;
mod install_node_proxy;
mod install_ps_shim;
mod install_rejecting_node;
mod is_alive;
mod pid_absent;
mod ps_shim_running;
mod read_shim_trace;
mod reaper;
mod reaper_drop;
mod run_sh;
mod run_sh_in;
mod set_var;
mod sh_run;
mod shim_evidence;
mod shim_evidence_drop;
mod shim_reservations;
mod short_root;
mod short_root_drop;
mod short_root_new;
mod spawn_detached;
mod spawn_detached_reaped;
mod term_group;
mod trace_wrappers;
mod wait_until;

pub use base_env::base_env;
pub use build_sandbox::build_sandbox;
pub use clean_command::clean_command;
pub use commit_tree::commit_tree;
pub use copy_dir::copy_dir;
pub use copy_lineage::copy_lineage;
pub use fake_log::fake_log;
pub use fork_commit::FORK_COMMIT;
pub use guard_audit::guard_audit;
pub use guard_env::guard_env;
pub use guard_event::GuardEvent;
pub use guard_evidence_pid::guard_evidence_pid;
pub use guard_fixture::GuardFixture;
pub use guard_force_stop::guard_force_stop;
pub use guard_hang_guard_set::guard_hang_guard_set;
pub use guard_observation_clock::GuardObservationClock;
pub use guard_observation_controller::GuardObservationController;
pub use guard_observation_expired::guard_observation_expired;
pub use guard_observation_kernel_pending::guard_observation_kernel_pending;
pub use guard_observation_probe::GuardObservationProbe;
pub use guard_observation_round::guard_observation_round;
pub use guard_observation_script::guard_observation_script;
pub use guard_observation_step::GuardObservationStep;
pub use guard_observe::guard_observe;
pub use guard_output::guard_output;
pub use guard_probe_capture::guard_probe_capture;
pub use guard_probe_classify::guard_probe_classify;
pub use guard_probe_fact::GuardProbeFact;
pub use guard_probe_group_absent::guard_probe_group_absent;
pub use guard_probe_proof::GuardProbeProof;
pub use guard_probe_restore::guard_probe_restore;
pub use guard_process::GuardProcess;
pub use guard_reap_commands::guard_reap_commands;
pub use guard_reap_inspections::guard_reap_inspections;
pub use guard_registry::guard_registry;
pub use guard_registry_ready::guard_registry_ready;
pub use guard_replay::guard_replay;
pub use guard_report::GuardReport;
pub use guard_signal::GuardSignal;
pub use guard_spawn::guard_spawn;
pub use guard_spawn_reaped::guard_spawn_reaped;
pub use guard_stop::guard_stop;
pub use guard_teardown::guard_teardown;
pub use guard_teardown_with::guard_teardown_with;
pub use install_fake_fork::install_fake_fork;
pub use install_node_proxy::install_node_proxy;
pub use install_ps_shim::install_ps_shim;
pub use install_rejecting_node::install_rejecting_node;
pub use is_alive::is_alive;
pub use pid_absent::pid_absent;
pub use ps_shim_running::ps_shim_running;
pub use read_shim_trace::read_shim_trace;
pub use reaper::Reaper;
pub use run_sh::run_sh;
pub use run_sh_in::run_sh_in;
pub use set_var::set_var;
pub use sh_run::ShRun;
pub use shim_evidence::ShimEvidence;
pub use shim_reservations::shim_reservations;
pub use short_root::ShortRoot;
pub use spawn_detached::spawn_detached;
pub use spawn_detached_reaped::spawn_detached_reaped;
pub use term_group::term_group;
pub use trace_wrappers::trace_wrappers;
pub use wait_until::wait_until;

#[cfg(test)]
mod adapter;
#[cfg(test)]
mod assert_never_terminated;
#[cfg(test)]
mod clock;
#[cfg(test)]
mod copy_dir_tests;
#[cfg(test)]
mod copy_harness_tests;
#[cfg(test)]
mod dir_drop_tests;
#[cfg(test)]
mod failed_at_the_ps_cap;
#[cfg(test)]
mod fork_open_dbs_tests;
#[cfg(test)]
mod fork_setup;
#[cfg(test)]
mod fork_stop_tests;
#[cfg(test)]
mod git_tests;
#[cfg(test)]
mod guard_observation_kernel_pending_tests;
#[cfg(test)]
mod guard_reaper_tests;
#[cfg(test)]
mod guard_output_tests;
#[cfg(test)]
mod guard_registry_ready_tests;
#[cfg(test)]
mod guard_regressions;
#[cfg(test)]
mod guard_teardown_lock_tests;
#[cfg(test)]
mod idle_close_tests;
#[cfg(test)]
mod inspection_hang_bounds;
#[cfg(test)]
mod inspection_persistent_tests;
#[cfg(test)]
mod inspection_started;
#[cfg(test)]
mod inspection_transient_tests;
#[cfg(test)]
mod lang_harness_tests;
#[cfg(test)]
mod ownership_tests;
#[cfg(test)]
mod run_harness_tests;
#[cfg(test)]
mod scenario_tests;
#[cfg(test)]
mod shim_evidence_tests;
#[cfg(test)]
mod signal_tests;
#[cfg(test)]
mod skipped_tests;
#[cfg(test)]
mod snapshot_diag_stall;
#[cfg(test)]
mod snapshot_diagnostics_tests;
#[cfg(all(test, target_os = "macos"))]
mod snapshot_revalidation_tests;
#[cfg(test)]
mod start;
#[cfg(test)]
mod start_recorded;
#[cfg(all(test, target_os = "macos"))]
mod stop_poll_tests;
#[cfg(test)]
mod test_clock_stop_args;
