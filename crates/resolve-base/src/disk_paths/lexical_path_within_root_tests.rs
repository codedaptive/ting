// codechi:test zut
use std::path::{Path, PathBuf};

use super::lexical_path_within_root::lexical_path_within_root;

#[test]
fn zut_lexical_root_accepts_relative_child() {
    assert_eq!(lexical_path_within_root(Path::new("/r"), "src/a.ts"), Some(PathBuf::from("/r/src/a.ts")));
}

#[test]
fn zut_lexical_root_collapses_parent_segments() {
    assert_eq!(lexical_path_within_root(Path::new("/r"), "a/../b.ts"), Some(PathBuf::from("/r/b.ts")));
}

#[test]
fn zut_lexical_root_collapses_dot_and_empty_segments() {
    assert_eq!(lexical_path_within_root(Path::new("/r"), "./a//x"), Some(PathBuf::from("/r/a/x")));
}

#[test]
fn zut_lexical_root_rejects_nested_escape() {
    assert_eq!(lexical_path_within_root(Path::new("/r"), "a/../../x"), None);
}

#[test]
fn zut_lexical_root_rejects_parent_escape() {
    assert_eq!(lexical_path_within_root(Path::new("/r"), "../x"), None);
}

#[test]
fn zut_lexical_root_accepts_escape_that_reenters() {
    assert_eq!(lexical_path_within_root(Path::new("/r"), "../r/x"), Some(PathBuf::from("/r/x")));
}

#[test]
fn zut_lexical_root_accepts_absolute_child() {
    assert_eq!(lexical_path_within_root(Path::new("/r"), "/r/x"), Some(PathBuf::from("/r/x")));
}

#[test]
fn zut_lexical_root_rejects_absolute_sibling_prefix() {
    assert_eq!(lexical_path_within_root(Path::new("/r"), "/r2/x"), None);
}

#[test]
fn zut_lexical_root_rejects_absolute_outside() {
    assert_eq!(lexical_path_within_root(Path::new("/r"), "/etc/passwd"), None);
}

#[test]
fn zut_lexical_root_accepts_empty_path() {
    assert_eq!(lexical_path_within_root(Path::new("/r"), ""), Some(PathBuf::from("/r")));
}

#[test]
fn zut_lexical_root_rejects_parent_of_root() {
    assert_eq!(lexical_path_within_root(Path::new("/r"), ".."), None);
}
