//! `is_windows_drive_mount`: whether a path is a Windows drive as WSL mounts it (the fork's `isWindowsDriveMount`).

/// True for `/mnt/c`, `/mnt/D/project` and the like: `/mnt/`, one ASCII letter in either case, then the end or a
/// `/`. Backslashes count as `/`, as the fork normalizes them first. Only single-letter mounts match, so a Linux
/// mount such as `/mnt/wsl/...` does not.
pub(crate) fn is_windows_drive_mount(path: &str) -> bool {
    let normalized = path.replace('\\', "/");
    let Some(rest) = normalized.strip_prefix("/mnt/") else {
        return false;
    };
    let mut chars = rest.chars();
    let drive_letter = chars.next().is_some_and(|c| c.is_ascii_alphabetic());
    drive_letter && matches!(chars.next(), None | Some('/'))
}
