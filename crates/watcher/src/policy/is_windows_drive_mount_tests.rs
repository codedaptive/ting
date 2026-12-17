// codechi:test zut
use std::path::Path;

use super::is_windows_drive_mount;

#[test]
fn single_letter_drive_mounts_only() {
    for p in ["/mnt/c", "/mnt/c/", "/mnt/d/project", "/mnt/Z/x"] {
        assert!(is_windows_drive_mount(Path::new(p)), "{p}");
    }
    for p in ["/mnt/wsl/x", "/mnt", "/mnt/", "/home/u/mnt/c", "/mnt/cd/x", "/mnt/1"] {
        assert!(!is_windows_drive_mount(Path::new(p)), "{p}");
    }
}
