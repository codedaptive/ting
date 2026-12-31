// codechi:test rit
//! Tests of `is_absent`: real files, folders and links in a temp folder.

use std::fs;

use repo_state::git::temp_dir;

use super::is_absent::is_absent;

#[test]
fn is_absent_is_true_only_where_lstat_finds_nothing() {
    let dir = temp_dir("is-absent");
    fs::write(dir.join("file"), "x").unwrap();
    let rows = [
        ("a missing path", "missing", true),
        ("a path through a file", "file/below", true),
        ("an existing file", "file", false),
    ];
    for (name, rel, want) in rows {
        assert_eq!(is_absent(&dir.join(rel)), want, "{name}");
    }
}

#[cfg(unix)]
#[test]
fn a_dangling_symlink_is_not_absent() {
    let dir = temp_dir("is-absent-dangling");
    std::os::unix::fs::symlink(dir.join("missing-target"), dir.join("dangling")).unwrap();
    assert!(!is_absent(&dir.join("dangling")));
}
