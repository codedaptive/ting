//! `is_windows_drive_mount`: a WSL mount of a Windows drive.

use std::path::Path;

/// The fork's `isWindowsDriveMount`: `/mnt/<letter>` or below it, such as `/mnt/c` or `/mnt/d/project`. Only
/// single-letter drive mounts match, so fast Linux mounts such as `/mnt/wsl/...` are not flagged.
pub fn is_windows_drive_mount(project_root: &Path) -> bool {
    let text = project_root.to_string_lossy().replace('\\', "/");
    let Some(rest) = text.strip_prefix("/mnt/") else {
        return false;
    };
    let mut chars = rest.chars();
    chars.next().is_some_and(|c| c.is_ascii_alphabetic()) && matches!(chars.next(), None | Some('/'))
}
