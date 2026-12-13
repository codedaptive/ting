use watcher_policy::detect_wsl;

#[test]
fn wsl_detection_is_cached_and_linux_only() {
    let detected = detect_wsl();
    if !cfg!(target_os = "linux") {
        assert!(!detected);
    } else if std::env::var_os("WSL_DISTRO_NAME").is_some() || std::env::var_os("WSL_INTEROP").is_some() {
        assert!(detected);
    } else {
        let kernel = std::fs::read_to_string("/proc/version").unwrap_or_default().to_lowercase();
        assert_eq!(detected, kernel.contains("microsoft") || kernel.contains("wsl"));
    }
    assert_eq!(detect_wsl(), detected);
}
