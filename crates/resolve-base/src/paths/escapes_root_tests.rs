// codechi:test zut
//! `escapes_root` tells a way out of the root from a folder named with two dots.

use super::escapes_root::escapes_root;

#[test]
fn a_parent_path_escapes() {
    assert!(escapes_root("..") && escapes_root("../a") && escapes_root("../../a"));
}

#[test]
fn a_dotted_folder_name_does_not() {
    assert!(!escapes_root("..generated/x") && !escapes_root("a/b") && !escapes_root(""));
}
