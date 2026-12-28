use std::fs;
use std::path::Path;

use super::spawn_detached_reaped;

const EXIT_PRELOAD: &str = "process.on('SIGWINCH', () => process.exit(0));\n";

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
