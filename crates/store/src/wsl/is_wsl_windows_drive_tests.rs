// codechi:test zut
//! `is_wsl_windows_drive`: real detection (the fork's "never fires off Linux" cases).

use std::path::Path;

use super::is_wsl_windows_drive::is_wsl_windows_drive;

#[test]
fn never_fires_off_linux() {
    if !cfg!(target_os = "linux") {
        assert!(!is_wsl_windows_drive(Path::new("/mnt/c/src/app")));
    }
}

#[test]
fn a_native_path_is_never_a_windows_drive() {
    assert!(!is_wsl_windows_drive(Path::new("/home/me/app")));
}
