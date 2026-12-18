// codechi:test zit
//! Real-home project validation without relying on home contents.

use super::validate_project_path;

// fork security.test.ts:422-425. A POSIX root: on Windows `/etc` resolves onto the current
// drive's root (`C:\etc` on C:).
#[cfg(unix)]
#[test]
fn system_directory_is_refused() {
    assert_eq!(validate_project_path(std::path::Path::new("/etc")), Some("Refusing to operate on sensitive system directory: /etc".into()));
}
