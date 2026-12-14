//! The external SIGSTOP drive is the one real server and process-table scenario.
use std::time::{Duration, Instant};
use crate::test_dir::TestDir;
use super::fork_stop_tests::{adapter, fork_setup, started};
use super::{install_ps_shim, is_alive, read_shim_trace, Reaper, ShimEvidence};
#[path = "stall_support.rs"]
mod stall_support;
use stall_support::{start_recorded, assert_never_terminated, failed_at_the_ps_cap};

#[path = "snapshot_diag_stall.rs"]
mod snapshot_diag_stall;
#[path = "snapshot_diagnostics_tests.rs"]
pub(super) mod snapshot_diagnostics_tests;

use snapshot_diag_stall::StalledStop;
#[cfg(target_os = "macos")]
#[path = "snapshot_revalidation_tests.rs"]
pub(super) mod snapshot_revalidation_tests;

/// The fixture hang guard on a whole stop, not a production limit: host load stretches real elapsed time, while
/// the 2 s ps cap and 20 s budget are tested separately.
const HANG_GUARD: Duration = Duration::from_secs(60);
/// Longer than the whole 20 s stop budget on its own, so only a stop that reads the injected test clock survives it.
const STALL: Duration = Duration::from_secs(21);

// slow: real ~21 s SIGSTOP stall, the point of the test.
// slow: teardown may wait up to the 60 s fixture hang guard on a starved host.
// The test clock excludes the stall from the 20 s budget, but each ps child keeps its real 2 s cap, so on a loaded
// host a real ps lookup can time out twice and the stop legitimately fails closed at that cap. That outcome is
// accepted only with nothing signalled; table_tests covers the successful stop strictly.
harness_step!(cleanup_inspection_stop_with_a_stall_tolerant_test_clock_survives_a_sigstop_longer_than_the_budget,
    "validation: a real 21 s SIGSTOP stall against the stop's real 20 s budget, the point of the test");

fn drive_step() {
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
        started(&state, "server") && started(&state, "builder"),
        "the fake fork did not start"
    );
    // Any mode the wrapper does not name holds nothing: every lookup execs /bin/ps directly.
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
    let end = Instant::now() + HANG_GUARD;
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
    let stop = stop.finish(HANG_GUARD);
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
        assert_never_terminated(&root.path, "server", server);
        assert_never_terminated(&root.path, "builder", builder);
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
