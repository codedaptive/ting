use std::path::Path;

use super::{detect_wsl, is_windows_drive_mount, watch_turned_off, WatchProbe};

pub fn watch_disabled_reason(project_root: &Path, probe: &WatchProbe) -> Option<String> {
    if watch_turned_off(probe) {
        return Some("CCTING_NO_WATCH=1 is set".to_string());
    }
    if probe.var("CCTING_FORCE_WATCH").as_deref() == Some("1") {
        return None;
    }
    if probe.is_wsl.unwrap_or_else(detect_wsl) && is_windows_drive_mount(project_root) {
        return Some(
            "project is on a WSL2 /mnt/ drive, where recursive fs.watch is too slow to be reliable".to_string(),
        );
    }
    None
}
