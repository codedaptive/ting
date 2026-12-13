//! `watch_disabled_reason`: whether the live watcher should not run for a project, and why.

use std::path::Path;

use super::{detect_wsl, is_windows_drive_mount, WatchProbe};

/// The fork's `watchDisabledReason`. First match wins:
/// 1. `CCTING_NO_WATCH=1`: off (the explicit opt-out always wins);
/// 2. `CCTING_FORCE_WATCH=1`: on, overriding the detection below;
/// 3. WSL with the project on a Windows drive (`/mnt/c/...`): off, since watching a tree there walks it across the
///    Windows boundary and stalls server start-up past client handshake timeouts.
///
/// `Some(reason)` (the fork's text) when watching is skipped, `None` when it runs.
pub fn watch_disabled_reason(project_root: &Path, probe: &WatchProbe) -> Option<String> {
    let var = |name: &str| match &probe.env {
        Some(env) => env.get(name).cloned(),
        None => std::env::var(name).ok(),
    };
    if var("CCTING_NO_WATCH").as_deref() == Some("1") {
        return Some("CCTING_NO_WATCH=1 is set".to_string());
    }
    if var("CCTING_FORCE_WATCH").as_deref() == Some("1") {
        return None;
    }
    let is_wsl = probe.is_wsl.unwrap_or_else(detect_wsl);
    if is_wsl && is_windows_drive_mount(project_root) {
        return Some(
            "project is on a WSL2 /mnt/ drive, where recursive fs.watch is too slow to be reliable".to_string(),
        );
    }
    None
}
