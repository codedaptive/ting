// codechi:test zit
use std::path::Path;

use super::sensitive_directory_refusal_with_home as refusal;

#[cfg(unix)]
#[test]
fn system_exact_paths_are_refused() {
    for path in ["/", "/etc", "/ETC"] {
        assert_eq!(refusal(Path::new(path), None), Some(format!("Refusing to operate on sensitive system directory: {path}")));
    }
}

#[cfg(target_os = "macos")]
#[test]
fn macos_system_real_path_is_refused() {
    assert_eq!(refusal(Path::new("/private/etc"), None), Some("Refusing to operate on sensitive system directory: /private/etc".into()));
}
