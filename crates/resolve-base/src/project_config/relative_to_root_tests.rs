// codechi:test zut
//! `relative_to_root`: Node's `path.relative` from the project root (import-resolver.ts:1769-1772).

use std::path::Path;

use super::relative_to_root::relative_to_root;

fn rel(root: &str, dir: &str) -> String {
    relative_to_root(Path::new(root), Path::new(dir))
}

#[test]
fn a_directory_under_the_root_is_its_path_from_the_root() {
    assert_eq!(rel("/project", "/project/include/sub"), "include/sub");
}

#[test]
fn the_root_itself_is_empty() {
    assert_eq!(rel("/project", "/project"), "");
}

#[test]
fn a_directory_outside_climbs_with_dot_dot() {
    assert_eq!(rel("/project", "/usr/include"), "../usr/include");
    assert_eq!(rel("/a/project", "/a/other"), "../other");
}

#[test]
fn dot_and_dot_dot_segments_are_worked_out_first() {
    assert_eq!(rel("/project/./x/..", "/project/build/../inc/./a"), "inc/a");
}

#[test]
fn dot_dot_at_the_filesystem_root_stays_there() {
    assert_eq!(rel("/project", "/../../project/inc"), "inc");
}
