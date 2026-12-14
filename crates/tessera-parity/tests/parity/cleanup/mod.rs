//! The cleanup regression for the parity harness. The harness's shell scripts run from a copied sandbox against a fake
//! tool adapter and tiny local repos. A process table models the fork server and builder. Each test
//! proves one part of the cleanup contract: a run removes its repos, indexes, state and homes only after proven stop
//! and log archival (success, failure or a signal); an unproved stop or failed archive retains resources and fails the run.
//! The parent reports a child's failure without sweeping that child's resources; pre-existing paths, caches and linked
//! targets are preserved. Support modules are small helpers; tests live in `*_tests.rs` and `guard_regressions.rs`.
mod build_corpus;
mod copy_harness;
mod git;
mod guard_observation_clock_at;
mod guard_reaper;
mod guard_spawn_registered;
mod install_fake_tool;
mod stop_model;
mod table_tests;
mod reaper_drop;
mod shim_evidence_drop;
mod short_root_drop;
mod short_root_new;
mod base_env;
mod build_sandbox;
mod clean_command;
mod commit_tree;
mod fake_log;
mod fork_commit;
mod guard_audit;
mod guard_env;
mod guard_event;
mod guard_evidence_pid;
mod guard_fixture;
mod guard_force_stop;
mod guard_hang_guard_set;
mod guard_observation_clock;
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
mod guard_registry;
mod guard_registry_ready;
mod guard_replay;
mod guard_report;
mod guard_signal;
mod guard_spawn;
mod guard_spawn_reaped;
mod guard_stop;
mod guard_teardown;
mod guard_teardown_with;
mod install_fake_fork;
mod install_stop;
mod install_node_proxy;
mod install_ps_shim;
mod install_rejecting_node;
mod is_alive;
mod read_shim_trace;
mod reaper;
mod run_sh;
mod run_sh_in;
mod set_var;
mod sh_run;
mod shim_evidence;
mod shim_reservations;
mod short_root;
mod spawn_detached;
mod spawn_detached_reaped;
mod term_group;
mod trace_wrappers;
mod wait_until;

pub use {
    base_env::base_env, build_sandbox::build_sandbox,
    clean_command::clean_command, commit_tree::commit_tree,
    fake_log::fake_log, fork_commit::FORK_COMMIT,
    guard_audit::guard_audit, guard_env::guard_env,
    guard_event::GuardEvent, guard_evidence_pid::guard_evidence_pid,
    guard_fixture::GuardFixture, guard_force_stop::guard_force_stop,
    guard_hang_guard_set::guard_hang_guard_set, guard_observation_clock::GuardObservationClock,
    guard_observation_controller::GuardObservationController, guard_observation_expired::guard_observation_expired,
    guard_observation_kernel_pending::guard_observation_kernel_pending, guard_observation_probe::GuardObservationProbe,
    guard_observation_round::guard_observation_round, guard_observation_script::guard_observation_script,
    guard_observation_step::GuardObservationStep, guard_observe::guard_observe,
    guard_output::guard_output, guard_probe_capture::guard_probe_capture,
    guard_probe_classify::guard_probe_classify, guard_probe_fact::GuardProbeFact,
    guard_probe_group_absent::guard_probe_group_absent, guard_probe_proof::GuardProbeProof,
    guard_probe_restore::guard_probe_restore, guard_process::GuardProcess,
    guard_reap_commands::guard_reap_commands, guard_reap_inspections::guard_reap_inspections,
    guard_registry::guard_registry, guard_registry_ready::guard_registry_ready,
    guard_replay::guard_replay, guard_report::GuardReport,
    guard_signal::GuardSignal, guard_spawn::guard_spawn,
    guard_spawn_reaped::guard_spawn_reaped, guard_stop::guard_stop,
    guard_teardown::guard_teardown, guard_teardown_with::guard_teardown_with,
    install_fake_fork::install_fake_fork, install_node_proxy::install_node_proxy,
    install_ps_shim::install_ps_shim, install_rejecting_node::install_rejecting_node,
    is_alive::is_alive, read_shim_trace::read_shim_trace,
    reaper::Reaper, run_sh::run_sh,
    run_sh_in::run_sh_in, set_var::set_var,
    sh_run::ShRun, shim_evidence::ShimEvidence,
    shim_reservations::shim_reservations, short_root::ShortRoot,
    spawn_detached::spawn_detached, spawn_detached_reaped::spawn_detached_reaped,
    term_group::term_group, trace_wrappers::trace_wrappers,
    wait_until::wait_until,
};

mod dir_drop_tests;
mod fork_open_dbs_tests;
mod fork_stop_tests;
mod git_tests;
mod guard_reaper_tests;
mod guard_registry_ready_tests;
mod guard_regressions;
mod guard_teardown_lock_tests;
mod idle_close_tests;
pub(crate) mod inspection_tests;
mod lang_harness_tests;
mod ownership_tests;
mod clone_tests;
mod pid_tests;
mod run_harness_tests;
mod scenario_tests;
mod shim_evidence_tests;
mod signal_tests;
mod skipped_tests;
#[cfg(target_os = "macos")]
mod stop_poll_tests;
mod features;
