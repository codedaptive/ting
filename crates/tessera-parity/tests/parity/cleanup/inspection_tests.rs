//! `tool/fork.sh stop` when `ps` times out. Each `ps` child has a 2 s cap. A timed-out identity lookup is retried once,
//! fresh, within the shared 20 s stop budget. Failures during the first server or builder inspection signal neither
//! target; the adapter deletes no resources. A stand-in `ps` reserves each invocation before logging its hold or free mode.
//! Its bounded trace separates wrapper entry, a held lookup's Node entry and real ps span, or a free lookup's direct ps exec.
//! A panic captures it before sandbox removal. Tests use the trace and reservations as evidence rather than elapsed time.
use std::fs;
use std::os::unix::process::ExitStatusExt;
use std::path::Path;
use std::process::{Command, ExitStatus, Stdio};
use std::time::{Duration, Instant};

use crate::test_dir::TestDir;

use super::fork_stop_tests::{adapter, fork_setup, start, started};
use super::{
    guard_registry, guard_registry_ready, install_ps_shim, is_alive, ps_shim_running, read_shim_trace, run_sh, set_var,
    shim_reservations, spawn_detached, spawn_detached_reaped, trace_wrappers, wait_until, Reaper,
    ShimEvidence,
};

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

/// Answers a SIGWINCH with a voluntary `process.exit(0)`. It installs no SIGTERM handler, so SIGTERM keeps its
/// default action.
const EXIT_PRELOAD: &str = "process.on('SIGWINCH', () => process.exit(0));\n";

/// Starts `role` as the fake fork's `respond` stand-in, which has no SIGTERM handler, with the SIGWINCH exit preloaded
/// and its exit status reaped into the registry by its creation owner. Node flags before the CLI path leave the
/// adapter's identity proof unchanged.
fn start_recorded(root: &Path, fork: &Path, state: &Path, role: &str, env: &[(String, String)]) -> u32 {
    let preload = root.join("exit_preload.cjs");
    fs::write(&preload, EXIT_PRELOAD).unwrap();
    let require = format!("--require={}", preload.display());
    let bin = fork.join("dist/bin/codegraph.js").display().to_string();
    let state = state.display().to_string();
    spawn_detached_reaped(
        root,
        &["node", require.as_str(), bin.as_str(), "hold", role, state.as_str(), "respond"],
        env,
    )
}

/// The kernel exit status the creation owner's reaper recorded for `pid` under `root`, once it has exited.
fn reaped_status(root: &Path, pid: u32) -> Option<ExitStatus> {
    guard_registry()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .get(root)?
        .processes
        .iter()
        .find(|process| process.child.id() == pid)?
        .status
}

/// Proves from the kernel's exit status that nothing sent `role` a SIGTERM before this call. The stand-in has no
/// SIGTERM handler, so a SIGTERM sent earlier is already pending and its default action ends the process on its next
/// return to user mode, before any handler can run. Exit code 0 from the preloaded SIGWINCH handler is therefore only
/// possible if no SIGTERM was sent first. The probe goes out while the registry lock shows the stand-in unreaped, so
/// its PID cannot have been reused; a stand-in already reaped gets no probe and is judged on its recorded status.
fn assert_never_terminated(root: &Path, role: &str, pid: u32) {
    {
        let fixtures =
            guard_registry_ready(root).unwrap_or_else(|diagnostic| panic!("{diagnostic}"));
        let unreaped = fixtures.get(root).is_some_and(|fixture| {
            fixture
                .processes
                .iter()
                .any(|process| process.child.id() == pid && process.status.is_none())
        });
        if unreaped {
            Command::new("/bin/kill")
                .args(["-WINCH", &pid.to_string()])
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()
                .expect("kill runs");
        }
    }
    let end = Instant::now() + HANG_GUARD;
    let status = loop {
        if let Some(status) = reaped_status(root, pid) {
            break status;
        }
        assert!(
            Instant::now() < end,
            "the {role} stand-in (pid {pid}) recorded no exit status within the {HANG_GUARD:?} hang guard after the probe"
        );
        std::thread::sleep(Duration::from_millis(5));
    };
    assert_ne!(
        status.signal(),
        Some(libc::SIGTERM),
        "the stop sent SIGTERM to the unproven {role} (pid {pid}): it died of SIGTERM ({status:?})"
    );
    assert_eq!(
        status.code(),
        Some(0),
        "the {role} stand-in (pid {pid}) did not exit 0 on the probe: {status:?}"
    );
}

/// Whether the stop failed at the production ps cap: a 2000 ms ps child timed out on the retry, attempt 2 of 2, and
/// neither the 20 s budget (kind=deadline) nor an unclassified error (kind=generic) ended it.
fn failed_at_the_ps_cap(stderr: &str) -> bool {
    let capped = stderr.lines().any(|line| {
        line.strip_prefix("fork: stop unproven: ").is_some_and(|fields| {
            let fields: Vec<&str> = fields.split_whitespace().collect();
            ["kind=timeout", "cap_ms=2000", "attempt=2/2"]
                .iter()
                .all(|field| fields.contains(field))
        })
    });
    capped && !stderr.contains("kind=deadline") && !stderr.contains("kind=generic")
}

// slow: teardown may wait up to the 60 s fixture hang guard on a starved host.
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
        started(&state, "server") && started(&state, "builder"),
        "the fake fork did not start"
    );
    let shim_env = install_ps_shim(&root.path, "transient", &env);
    let stop = run_sh(&adapter(), &["fork", "stop"], &shim_env);
    assert!(
        wait_until(3, || !ps_shim_running(&root.path)),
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
    // A free real ps can exceed its 2 s cap on a starved host. Accept only a classified retry timeout;
    // The first server and builder inspections precede signals; the later final-builder inspection is also phase=initial.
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
    // Reservation precedes logging, so a killed first lookup can leave no wrapper trace line.
    assert!(
        shim_reservations(&root.path).starts_with(&[1, 2]),
        "the stop did not reserve the initial lookup and its retry; trace:\n{trace}"
    );
}

// slow: every lookup is held to the 2 s cap, so a stop that retries once spends two caps (about 4 s) before it fails.
// slow: teardown may wait up to the 60 s fixture hang guard on a starved host.
// slow: the stop itself is bounded only by the 60 s hang guard, since a starved host stretches its real time.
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
        started(&state, "server") && started(&state, "builder"),
        "the fake fork did not start"
    );
    let shim_env = install_ps_shim(&root.path, "persistent", &env);
    let stop = StalledStop::spawn(&adapter(), &["fork", "stop"], &shim_env).finish(HANG_GUARD);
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
        wait_until(3, || !ps_shim_running(&root.path)),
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
    assert_never_terminated(&root.path, "server", server);
    assert_never_terminated(&root.path, "builder", builder);
}

// slow: teardown may wait up to the 60 s fixture hang guard on a starved host.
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
    assert!(started(&state, "server"), "the fake server did not start");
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
        wait_until(3, || !ps_shim_running(&root.path)),
        "a held ps-shim Node process outlived the stop"
    );
}

/// Longer than the whole 20 s stop budget on its own, so only a stop that reads the injected test clock survives it.
const STALL: Duration = Duration::from_secs(21);

// slow: real ~21 s SIGSTOP stall, the point of the test.
// slow: teardown may wait up to the 60 s fixture hang guard on a starved host.
// The test clock excludes the stall from the 20 s budget, but each ps child keeps its real 2 s cap, so on a loaded
// host a real ps lookup can time out twice and the stop legitimately fails closed at that cap. That outcome is
// accepted only with nothing signalled; fork_stop_tests covers the successful stop strictly.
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
    let end = Instant::now() + Duration::from_secs(10);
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
