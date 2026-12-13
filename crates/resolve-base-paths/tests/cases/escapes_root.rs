//! `escapes_root` tells a way out of the root from a folder named with two dots.

use resolve_base_paths::escapes_root;

#[test]
fn a_parent_component_and_a_dotted_folder_are_distinct() {
    assert!(escapes_root("..") && escapes_root("../a") && escapes_root("../../a"));
    assert!(!escapes_root("..generated/x") && !escapes_root("a/b") && !escapes_root(""));
}
