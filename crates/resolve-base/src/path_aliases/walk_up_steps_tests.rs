// codechi:test zut
use super::walk_up_steps::walk_up_steps;
use std::path::Path;

#[test]
fn zut_project_root_depth() {
    assert_eq!(walk_up_steps(Path::new("/a/b"), ""), Some(2));
}

#[test]
fn zut_nested_directory_depth() {
    assert_eq!(walk_up_steps(Path::new("/a/b"), "apps/web"), Some(4));
}

#[test]
fn zut_parent_components_are_collapsed() {
    assert_eq!(walk_up_steps(Path::new("/a/b"), "../x"), Some(2));
}

#[test]
fn zut_filesystem_root_depth_is_zero() {
    assert_eq!(walk_up_steps(Path::new("/"), ""), Some(0));
}
