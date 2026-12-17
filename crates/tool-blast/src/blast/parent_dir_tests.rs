// codechi:test zut
use super::parent_dir;
#[test]
fn parent_of_nested_directory_retains_trailing_slash() {
    assert_eq!(parent_dir("src/api/"), "src/");
}
#[test]
fn top_level_directory_has_no_parent() {
    assert_eq!(parent_dir("src/"), "");
}
