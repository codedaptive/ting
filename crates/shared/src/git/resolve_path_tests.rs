// codechi:test zut
use super::resolve_path;
use std::path::{Path, PathBuf};

#[test]
fn a_relative_path_joins_the_base() {
    assert_eq!(
        resolve_path(Path::new("/a/b"), Path::new("c/d")),
        PathBuf::from("/a/b/c/d")
    );
}

#[test]
fn an_absolute_path_ignores_the_base() {
    assert_eq!(
        resolve_path(Path::new("/a/b"), Path::new("/x/y")),
        PathBuf::from("/x/y")
    );
}

#[test]
fn dot_and_dot_dot_are_resolved_lexically() {
    assert_eq!(
        resolve_path(Path::new("/a/b"), Path::new("../wt")),
        PathBuf::from("/a/wt")
    );
    assert_eq!(
        resolve_path(Path::new("/a/b"), Path::new("./c/./d/..")),
        PathBuf::from("/a/b/c")
    );
    assert_eq!(
        resolve_path(Path::new("/a/b/"), Path::new("")),
        PathBuf::from("/a/b")
    );
}

#[test]
fn dot_dot_never_climbs_above_the_root() {
    assert_eq!(
        resolve_path(Path::new("/a"), Path::new("../../../x")),
        PathBuf::from("/x")
    );
    assert_eq!(
        resolve_path(Path::new("/"), Path::new("..")),
        PathBuf::from("/")
    );
}
