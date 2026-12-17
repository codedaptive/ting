// codechi:test zut
//! Platform-dependent string folding.

use super::fold_path_case::fold_path_case;

#[test]
fn folds_only_on_case_insensitive_platforms() {
    assert_eq!(
        fold_path_case("/Home/Ä/.SSH"),
        if cfg!(any(target_os = "macos", target_os = "windows")) {
            "/home/ä/.ssh"
        } else {
            "/Home/Ä/.SSH"
        }
    );
}
