// codechi:test zit
use crate::test_dir::TestDir;

use super::adapter::adapter;
use super::assert_never_terminated::assert_never_terminated;
use super::failed_at_the_ps_cap::failed_at_the_ps_cap;
use super::fork_setup::fork_setup;
use super::inspection_hang_bounds::HANG_LAST_RESORT;
use super::inspection_started::inspection_started;
use super::snapshot_diag_stall::StalledStop;
use super::start::start;
use super::start_recorded::start_recorded;
use super::{
    install_ps_shim, is_alive, ps_shim_running, read_shim_trace, run_sh, set_var, shim_reservations,
    spawn_detached, trace_wrappers, wait_until, Reaper, ShimEvidence,
};

#[test]
fn cleanup_inspection_fails_and_signals_nothing_when_ps_keeps_timing_out() {
    let root = TestDir::new("cleanup-inspection-persistent");
    let _evidence = ShimEvidence {
        root: root.path.clone(),
    };
    let (fork, state, env) = fork_setup(&root.path);
    let server = start_recorded(&root.path, &fork, &state, "server", &env);
    let builder = start_recorded(&root.path, &fork, &state, "builder", &env);
    let _reaped = Reaper {
        root: root.path.clone(),
    };
    assert!(
        inspection_started(&state, "server") && inspection_started(&state, "builder"),
        "the fake fork did not start"
    );
    let shim_env = install_ps_shim(&root.path, "persistent", &env);
    let stop =
        StalledStop::spawn(&adapter(), &["fork", "stop"], &shim_env).finish(HANG_LAST_RESORT);
    assert_ne!(
        stop.code, 0,
        "a stop that never proved the server or builder identity reported success"
    );
    assert!(
        failed_at_the_ps_cap(&stop.stderr),
        "the stop did not fail at the 2000 ms ps cap on attempt 2/2: {}",
        stop.stderr
    );
    assert!(
        is_alive(server),
        "the unproven server (pid {server}) was signalled"
    );
    assert!(
        is_alive(builder),
        "the unproven builder (pid {builder}) was signalled"
    );
    assert!(
        wait_until(HANG_LAST_RESORT.as_secs(), || !ps_shim_running(&root.path)),
        "a held ps-shim Node process outlived the stop"
    );
    let trace = read_shim_trace(&root.path);
    assert!(
        trace.lines().any(|line| line == "wrapper 1 hold")
            && trace.lines().any(|line| line == "wrapper 2 hold"),
        "the timed-out lookups were not both held; trace:\n{trace}"
    );
    assert_eq!(
        trace_wrappers(&trace),
        vec![1, 2],
        "the stop's lookups were not exactly the initial lookup and one retry; trace:\n{trace}"
    );
    assert_eq!(
        shim_reservations(&root.path),
        vec![1, 2],
        "the stop reserved other than exactly two lookup folders; trace:\n{trace}"
    );
    assert_never_terminated(&root.path, "server", server, HANG_LAST_RESORT);
    assert_never_terminated(&root.path, "builder", builder, HANG_LAST_RESORT);
}

#[test]
fn cleanup_inspection_signals_nothing_when_the_identity_changes_between_attempts() {
    let root = TestDir::new("cleanup-inspection-swap");
    let _evidence = ShimEvidence {
        root: root.path.clone(),
    };
    let (fork, state, env) = fork_setup(&root.path);
    let server = start(&root.path, &fork, &state, "server", "respond", &env);
    let unrelated = spawn_detached(&root.path, &["sleep", "300"], &env);
    let _reaped = Reaper {
        root: root.path.clone(),
    };
    assert!(inspection_started(&state, "server"), "the fake server did not start");
    let mut shim_env = install_ps_shim(&root.path, "swap", &env);
    set_var(&mut shim_env, "PS_SHIM_SWAP_FROM", &server.to_string());
    set_var(&mut shim_env, "PS_SHIM_SWAP_TO", &unrelated.to_string());
    let stop = run_sh(&adapter(), &["fork", "stop"], &shim_env);
    assert_ne!(
        stop.code, 0,
        "a server whose identity changed between attempts was reported stopped"
    );
    assert!(
        is_alive(server),
        "the stale identity proof signalled the owned server (pid {server})"
    );
    assert!(
        is_alive(unrelated),
        "the process now at the changed identity (pid {unrelated}) was signalled"
    );
    assert!(
        wait_until(HANG_LAST_RESORT.as_secs(), || !ps_shim_running(&root.path)),
        "a held ps-shim Node process outlived the stop"
    );
}
