//! The stop-diagnostics fixture: a fake fork checkout whose server and builder are real local processes that record a
//! SIGTERM, and a scripted `ps` stand-in first on the PATH. Tests configure canned output and status from files,
//! a timeout mode, a per-invocation hold or a delay before each answer, and inspect call logs and completed trace records.
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use crate::cleanup::fork_stop_tests::started;
use crate::cleanup::{set_var, spawn_detached_reaped};

use super::snapshot_diag_fields::{SECRET_ENV, SECRET_HEADER, SECRET_STDERR, SECRET_TAIL};

/// The fixture's folders and the environment every stop in it runs under.
pub(super) struct SnapshotDiag {
    pub(super) fork: PathBuf,
    pub(super) state: PathBuf,
    pub(super) folder: PathBuf,
    pub(super) env: Vec<(String, String)>,
}

impl SnapshotDiag {
    /// The stand-in's canned answer: stdout, stderr and exit status.
    pub(super) fn script(&self, stdout: &str, stderr: &str, status: i32) {
        fs::write(self.folder.join("stdout"), stdout).unwrap();
        fs::write(self.folder.join("stderr"), stderr).unwrap();
        fs::write(self.folder.join("status"), status.to_string()).unwrap();
    }

    /// Delay each stand-in call before its hold or answer.
    pub(super) fn delay(&self, seconds: u64) {
        fs::write(self.folder.join("delay"), seconds.to_string()).unwrap();
    }

    /// Number of stand-in calls logged, including holds; a child killed before logging is absent.
    pub(super) fn calls(&self) -> usize {
        self.lookups().lines().count()
    }

    /// Each ps lookup's arguments, one per line: a pid and ps flags, never a secret.
    pub(super) fn lookups(&self) -> String {
        fs::read_to_string(self.folder.join("calls")).unwrap_or_default()
    }

    /// Hold one traced ps invocation beyond its cap.
    pub(super) fn hold(&self, invocation: usize) {
        fs::write(self.folder.join(format!("hold.{invocation}")), "").unwrap();
    }

    /// The preload's completed invocation records.
    pub(super) fn ps_trace(&self) -> String {
        fs::read_to_string(self.folder.join("trace")).unwrap_or_default()
    }

    /// Starts one fake fork process under `role` in `mode` (`respond` or `ignore`) and returns its pid.
    pub(super) fn start(&self, root: &Path, role: &str, mode: &str) -> u32 {
        let bin = self
            .fork
            .join("dist/bin/codegraph.js")
            .display()
            .to_string();
        let state = self.state.display().to_string();
        spawn_detached_reaped(
            root,
            &["node", bin.as_str(), "hold", role, state.as_str(), mode],
            &self.env,
        )
    }
}

/// A fork checkout, state and home under `root`, with the stand-in's folder first on the PATH.
pub(super) fn setup(root: &Path) -> SnapshotDiag {
    let fork = root.join("fork");
    let state = root.join("state");
    let folder = root.join("snapdiag");
    let home = root.join("home");
    for dir in [
        fork.join("dist/bin"),
        state.clone(),
        folder.clone(),
        home.clone(),
    ] {
        fs::create_dir_all(dir).unwrap();
    }
    fs::write(
        fork.join("dist/bin/codegraph.js"),
        include_str!("fixtures/snapshot_diag_codegraph.js"),
    )
    .unwrap();
    let ps = folder.join("ps");
    fs::write(&ps, include_str!("fixtures/snapshot_diag_ps.sh")).unwrap();
    fs::set_permissions(&ps, fs::Permissions::from_mode(0o755)).unwrap();
    let path = std::env::var("PATH").unwrap_or_default();
    let env = vec![
        ("PATH".to_string(), format!("{}:{path}", folder.display())),
        (
            "TMPDIR".to_string(),
            std::env::temp_dir().display().to_string(),
        ),
        ("PARITY_FORK".to_string(), fork.display().to_string()),
        ("PARITY_STATE".to_string(), state.display().to_string()),
        ("PARITY_HOME".to_string(), home.display().to_string()),
        ("SNAP_DIAG_DIR".to_string(), folder.display().to_string()),
        ("SNAP_DIAG_MODE".to_string(), "canned".to_string()),
        ("SNAP_DIAG_ENV_SECRET".to_string(), SECRET_ENV.to_string()),
    ];
    SnapshotDiag {
        fork,
        state,
        folder,
        env,
    }
}

/// Starts the fake server and builder and waits until both have written their pid files.
pub(super) fn start_pair(
    root: &Path,
    diag: &SnapshotDiag,
    server_mode: &str,
    builder_mode: &str,
) -> (u32, u32) {
    let server = diag.start(root, "server", server_mode);
    let builder = diag.start(root, "builder", builder_mode);
    assert!(
        started(&diag.state, "server") && started(&diag.state, "builder"),
        "the fake fork did not start"
    );
    (server, builder)
}

/// Makes the stand-in answer `fail_pid`'s lookups with its canned failure once `mark` exists; other lookups are real.
pub(super) fn target_stage(env: &mut Vec<(String, String)>, fail_pid: u32, mark: &Path) {
    set_var(env, "SNAP_DIAG_MODE", "target");
    set_var(env, "SNAP_DIAG_FAIL_PID", &fail_pid.to_string());
    set_var(env, "SNAP_DIAG_MARK", &mark.display().to_string());
}

/// Child stderr with a synthetic secret at both ends of 4 KiB of filler, so an unbounded copy cannot pass.
pub(super) fn stderr_with_secrets() -> String {
    format!("{SECRET_STDERR}\n{}\n{SECRET_STDERR}\n", "y".repeat(4096))
}

/// One stdout line that no row pattern matches, with synthetic secrets in its head and its tail.
pub(super) fn malformed_row() -> String {
    format!("{SECRET_HEADER}{}{SECRET_TAIL}\n", "x".repeat(16384))
}
