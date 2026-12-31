// codechi:test zut
//! `detect_wsl`: the Linux decision, and the real answer on this host.

use super::detect_wsl::{detect_wsl, wsl_from};

#[test]
fn a_wsl_variable_decides_without_proc_version() {
    assert!(wsl_from(true, None));
}

#[test]
fn proc_version_naming_microsoft_or_wsl_is_wsl() {
    assert!(wsl_from(
        false,
        Some("Linux version 5.15.153.1-microsoft-standard-WSL2")
    ));
    assert!(wsl_from(false, Some("Linux version 6.6 (WSL build)")));
    assert!(!wsl_from(false, Some("Linux version 6.8.0-45-generic")));
    assert!(!wsl_from(false, None));
}

#[test]
fn only_a_linux_kernel_can_be_wsl() {
    if !cfg!(target_os = "linux") {
        assert!(!detect_wsl());
    }
}
