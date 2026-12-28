// codechi:test zit
use crate::test_dir::TestDir;

use super::adapter::adapter;
use super::failed_at_the_ps_cap::failed_at_the_ps_cap;
use super::fork_setup::fork_setup;
use super::inspection_hang_bounds::HANG_LAST_RESORT;
use super::inspection_started::inspection_started;
use super::start::start;
use super::{
    install_ps_shim, is_alive, ps_shim_running, read_shim_trace, run_sh, shim_reservations,
    wait_until, Reaper, ShimEvidence,
};

#[test]
fn cleanup_inspection_retries_a_transient_ps_timeout_and_stops_the_owned_server_and_builder() {
    let root = TestDir::new("cleanup-inspection-transient");
    let _evidence = ShimEvidence {
        root: root.path.clone(),
    };
    let (fork, state, env) = fork_setup(&root.path);
    let server = start(&root.path, &fork, &state, "server", "respond", &env);
    let builder = start(&root.path, &fork, &state, "builder", "respond", &env);
    let _reaped = Reaper {
        root: root.path.clone(),
    };
    assert!(
        inspection_started(&state, "server") && inspection_started(&state, "builder"),
        "the fake fork did not start"
    );
    let shim_env = install_ps_shim(&root.path, "transient", &env);
    let stop = run_sh(&adapter(), &["fork", "stop"], &shim_env);
    assert!(
        wait_until(HANG_LAST_RESORT.as_secs(), || !ps_shim_running(&root.path)),
        "a held ps-shim Node process outlived the stop"
    );
    let trace = read_shim_trace(&root.path);
    assert!(
        trace
            .lines()
            .filter(|line| line.starts_with("wrapper ") && line.ends_with(" hold"))
            .all(|line| line == "wrapper 1 hold"),
        "a lookup after the first reservation was held; trace:\n{trace}"
    );
    if stop.code != 0 {
        assert!(
            failed_at_the_ps_cap(&stop.stderr),
            "the stop did not fail at the 2000 ms ps cap on attempt 2/2: {}",
            stop.stderr
        );
        if stop.stderr.lines().any(|line| {
            line.strip_prefix("fork: stop unproven: ").is_some_and(|fields| {
                let mut fields = fields.split_whitespace();
                matches!(
                    (fields.next(), fields.next()),
                    (Some("role=server" | "role=builder"), Some("phase=initial"))
                )
            })
        }) {
            assert!(
                is_alive(server),
                "the unproven server (pid {server}) was signalled"
            );
            assert!(
                is_alive(builder),
                "the unproven builder (pid {builder}) was signalled"
            );
        }
        return;
    }
    assert!(
        !is_alive(server),
        "the run-owned server (pid {server}) still runs after a retried stop"
    );
    assert!(
        !is_alive(builder),
        "the run-owned builder (pid {builder}) still runs after a retried stop"
    );
    assert!(
        trace.lines().any(|line| line == "wrapper 2 free"),
        "the retry was not a free lookup; trace:\n{trace}"
    );
    assert!(
        shim_reservations(&root.path).starts_with(&[1, 2]),
        "the stop did not reserve the initial lookup and its retry; trace:\n{trace}"
    );
}
