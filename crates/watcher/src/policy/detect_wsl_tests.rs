// codechi:test zut
use super::detect_wsl;
use super::detect_wsl::wsl_from;

#[test]
fn a_wsl_variable_or_a_microsoft_kernel() {
    assert!(wsl_from(true, None));
    assert!(wsl_from(false, Some("Linux version 5.15.90.1-microsoft-standard-WSL2")));
    assert!(wsl_from(false, Some("Linux version 4.4.0-19041-Microsoft")));
    assert!(!wsl_from(false, Some("Linux version 6.1.0-18-amd64 (debian-kernel@lists.debian.org)")));
    assert!(!wsl_from(false, None));
}

#[test]
fn never_off_linux_and_stable_across_calls() {
    if !cfg!(target_os = "linux") {
        assert!(!detect_wsl());
    }
    assert_eq!(detect_wsl(), detect_wsl());
}
