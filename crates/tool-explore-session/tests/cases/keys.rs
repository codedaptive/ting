use tool_explore_session::*;
#[test]
fn roots_are_lexically_resolved() {
    assert_eq!(explore_project_key("/a/../b/./"), explore_project_key("/b"));
    assert!(explore_project_key("").is_none());
    assert_eq!(
        explore_project_key("/Repo") == explore_project_key("/repo"),
        cfg!(any(target_os = "macos", target_os = "windows"))
    );
}

#[test]
fn membership_is_inclusive() {
    let r = [ExploreLineRange { start: 10, end: 20 }];
    assert!(ranges_cover(&r, 10));
    assert!(ranges_cover(&r, 20));
    assert!(!ranges_cover(&r, 21));
}
