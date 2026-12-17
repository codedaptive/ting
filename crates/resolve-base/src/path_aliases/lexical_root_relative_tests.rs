// codechi:test zut
use super::lexical_root_relative::lexical_root_relative;
use std::path::Path;

#[test]
fn zut_outside_target_is_relative_to_root() {
    assert_eq!(lexical_root_relative(Path::new("/a/b"), Path::new("/x/c.json")).as_deref(), Some("../../x/c.json"));
}

#[test]
fn zut_inside_target_is_relative_to_root() {
    assert_eq!(lexical_root_relative(Path::new("/a/b"), Path::new("/a/b/cfg/t.json")).as_deref(), Some("cfg/t.json"));
}

#[test]
fn zut_equal_paths_are_empty() {
    assert_eq!(lexical_root_relative(Path::new("/a/b"), Path::new("/a/b")).as_deref(), Some(""));
}

#[test]
fn zut_dot_dot_is_collapsed_lexically() {
    assert_eq!(lexical_root_relative(Path::new("/a/b"), Path::new("/a/b/../c.json")).as_deref(), Some("../c.json"));
}

#[test]
fn zut_filesystem_root_has_no_parent_components() {
    assert_eq!(lexical_root_relative(Path::new("/"), Path::new("/x.json")).as_deref(), Some("x.json"));
}

#[test]
fn zut_compares_whole_path_components() {
    assert_eq!(lexical_root_relative(Path::new("/a/b"), Path::new("/a/bc/x.json")).as_deref(), Some("../bc/x.json"));
}
