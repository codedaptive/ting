//! `is_wsl_windows_drive`: whether a path is on a Windows drive as WSL sees it (the fork's `isWslWindowsDrive`).

use std::path::Path;

use super::detect_wsl::detect_wsl;
use super::is_windows_drive_mount::is_windows_drive_mount;

/// True when this process runs under WSL and `path`, made absolute against the working directory, is under
/// `/mnt/<drive>`. There Windows-native Ting can reach the same tree, and the two must not share one index
/// (issue #995). Always false off WSL, without touching the disk.
pub fn is_wsl_windows_drive(path: &Path) -> bool {
    if !detect_wsl() {
        return false;
    }
    let absolute = std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf());
    is_windows_drive_mount(&absolute.to_string_lossy())
}
