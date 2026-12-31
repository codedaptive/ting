// codechi:test zut
//! The system set retains the fork's exact spellings.

use super::sensitive_paths::SENSITIVE_PATHS;

#[test]
fn contains_exact_posix_and_windows_roots() {
    assert_eq!(SENSITIVE_PATHS, &[
        "/", "/etc", "/usr", "/bin", "/sbin", "/var", "/tmp", "/dev", "/proc", "/sys",
        "/root", "/boot", "/lib", "/lib64", "/opt", "c:\\", "c:\\windows", "c:\\windows\\system32",
    ]);
}
