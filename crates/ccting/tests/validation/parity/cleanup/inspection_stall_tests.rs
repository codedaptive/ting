// codechi:test zit
use std::time::{Duration, Instant};

use super::super::test_dir::TestDir;

use super::adapter::adapter;
use super::assert_never_terminated::assert_never_terminated;
use super::failed_at_the_ps_cap::failed_at_the_ps_cap;
use super::fork_setup::fork_setup;
use super::inspection_hang_bounds::HANG_LAST_RESORT;
use super::inspection_started::inspection_started;
use super::snapshot_diag_stall::StalledStop;
use super::start_recorded::start_recorded;
use super::{install_ps_shim, is_alive, read_shim_trace, Reaper, ShimEvidence};

const STALL: Duration = Duration::from_secs(21);

#[test]
#[ignore = "validation: a real 21 s SIGSTOP stall against the stop's real 20 s budget, the point of the test"]
fn cleanup_inspection_stop_with_a_stall_tolerant_test_clock_survives_a_sigstop_longer_than_the_budget(
) {
    let root = TestDir::new("cleanup-inspection-stall-clock");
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
    let shim_env = install_ps_shim(&root.path, "free", &env);
    let clock = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/parity/cleanup/fixtures/stall_tolerant_clock.mjs")
        .display()
        .to_string();
    let mut stop = StalledStop::spawn(
        &adapter(),
        &["fork", "stop", "--test-clock", clock.as_str()],
        &shim_env,
    );
    let end = Instant::now() + HANG_LAST_RESORT;
    while !read_shim_trace(&root.path)
        .lines()
        .any(|line| line.starts_with("ps-start "))
    {
        assert!(
            Instant::now() < end,
            "the stop started no free ps lookup; trace:\n{}",
            read_shim_trace(&root.path)
        );
        std::thread::sleep(Duration::from_millis(2));
    }
    assert!(
        stop.stall(STALL),
        "the stop's Node process was not seen stopped, so the stall never happened"
    );
    let stop = stop.finish(HANG_LAST_RESORT);
    assert!(
        !stop.stderr.contains("kind=deadline"),
        "the {STALL:?} stall exhausted the stop budget on the real clock (--test-clock unused): {}",
        stop.stderr
    );
    if stop.code != 0 {
        assert!(
            failed_at_the_ps_cap(&stop.stderr),
            "the stop failed after a stall the test clock tolerates, and not at the 2000 ms ps cap: {}",
            stop.stderr
        );
        assert_never_terminated(&root.path, "server", server, HANG_LAST_RESORT);
        assert_never_terminated(&root.path, "builder", builder, HANG_LAST_RESORT);
        return;
    }
    assert!(
        !is_alive(server),
        "the run-owned server (pid {server}) still runs after the stalled stop"
    );
    assert!(
        !is_alive(builder),
        "the run-owned builder (pid {builder}) still runs after the stalled stop"
    );
}
