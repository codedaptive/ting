// codechi:test zut
use super::is_same_or_below;
use std::path::Path;

#[test]
fn the_same_directory_and_a_descendant_are_inside() {
    assert!(is_same_or_below(Path::new("/x/ws"), Path::new("/x/ws")));
    assert!(is_same_or_below(Path::new("/x/ws"), Path::new("/x/ws/a/b")));
}

#[test]
fn a_parent_a_sibling_and_a_name_prefix_are_outside() {
    assert!(!is_same_or_below(Path::new("/x/ws"), Path::new("/x")));
    assert!(!is_same_or_below(Path::new("/x/ws"), Path::new("/x/other")));
    assert!(!is_same_or_below(
        Path::new("/x/workspace"),
        Path::new("/x/workspace-sibling")
    ));
}
