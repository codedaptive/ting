// codechi:test zut
//! `is_windows_drive_mount`: single-letter drive mounts only.

use super::is_windows_drive_mount::is_windows_drive_mount;

#[test]
fn a_drive_letter_under_mnt_is_a_windows_drive() {
    assert!(is_windows_drive_mount("/mnt/c"));
    assert!(is_windows_drive_mount("/mnt/c/"));
    assert!(is_windows_drive_mount("/mnt/D/project"));
    assert!(is_windows_drive_mount("\\mnt\\c\\src"));
}

#[test]
fn other_mounts_are_not() {
    assert!(!is_windows_drive_mount("/mnt/wsl/app"));
    assert!(!is_windows_drive_mount("/mnt/cd"));
    assert!(!is_windows_drive_mount("/mnt/"));
    assert!(!is_windows_drive_mount("/home/me/mnt/c"));
    assert!(!is_windows_drive_mount("/mnt/1/x"));
}
