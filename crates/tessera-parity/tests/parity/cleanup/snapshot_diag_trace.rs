//! Opt-in tracing for the adapter, not the fixture's server or builder: their environment is part of the
//! identity proof, and on Darwin `ps -E` includes it in the observed process row.
use crate::cleanup::set_var;

use super::snapshot_diag_fixture::SnapshotDiag;

/// Copy the fixture environment and add the adapter-only preload and trace path.
pub(super) fn traced(diag: &SnapshotDiag) -> Vec<(String, String)> {
    let preload = diag.folder.join("ps_trace.cjs");
    std::fs::write(&preload, include_str!("fixtures/snapshot_diag_ps_trace.cjs")).unwrap();
    let mut env = diag.env.clone();
    set_var(&mut env, "NODE_OPTIONS", &format!("--require={}", preload.display()));
    set_var(&mut env, "SNAP_DIAG_TRACE", &diag.folder.join("trace").display().to_string());
    env
}
