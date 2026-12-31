use std::path::Path;

use super::spawn_detached;

pub(super) fn start(
    root: &Path,
    fork: &Path,
    state: &Path,
    role: &str,
    mode: &str,
    env: &[(String, String)],
) -> u32 {
    let bin = fork.join("dist/bin/codegraph.js").display().to_string();
    let state = state.display().to_string();
    spawn_detached(
        root,
        &["node", bin.as_str(), "hold", role, state.as_str(), mode],
        env,
    )
}
