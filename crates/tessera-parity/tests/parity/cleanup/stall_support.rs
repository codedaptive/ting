//! Exit evidence for the external SIGSTOP drive.
use std::fs;
use std::os::unix::process::ExitStatusExt;
use std::path::Path;
use std::process::{Command, ExitStatus, Stdio};
use std::time::{Duration, Instant};
use super::super::{guard_registry, guard_registry_ready, spawn_detached_reaped};
use super::HANG_GUARD;

/// Answers a SIGWINCH with a voluntary `process.exit(0)`. It installs no SIGTERM handler, so SIGTERM keeps its
/// default action.
const EXIT_PRELOAD: &str = "process.on('SIGWINCH', () => process.exit(0));\n";

/// Starts `role` as the fake fork's `respond` stand-in, which has no SIGTERM handler, with the SIGWINCH exit preloaded
/// and its exit status reaped into the registry by its creation owner. Node flags before the CLI path leave the
/// adapter's identity proof unchanged.
pub(super) fn start_recorded(root: &Path, fork: &Path, state: &Path, role: &str, env: &[(String, String)]) -> u32 {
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
pub(super) fn assert_never_terminated(root: &Path, role: &str, pid: u32) {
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
pub(super) fn failed_at_the_ps_cap(stderr: &str) -> bool {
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
