// codechi:test zut
use super::*;
#[test]
fn roots_are_lexically_resolved() {
    assert_eq!(explore_project_key("/a/../b/./"), explore_project_key("/b"));
    assert!(explore_project_key("").is_none());
    assert_eq!(
        explore_project_key("/Repo") == explore_project_key("/repo"),
        cfg!(any(target_os = "macos", target_os = "windows"))
    );
}
