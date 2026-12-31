// codechi:test zut
use super::dir_label;
#[test]
fn file_directory_has_trailing_slash() {
    assert_eq!(dir_label("src/api/a.rs"), "src/api/");
}
#[test]
fn top_level_file_is_root() {
    assert_eq!(dir_label("main.rs"), "(root)");
}
