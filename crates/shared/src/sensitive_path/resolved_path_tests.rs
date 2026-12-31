// codechi:test zit
//! Resolution applies dot segments without following symlinks or requiring existence.

use std::path::Path;

use super::resolved_path::resolved_path;

// POSIX roots: on Windows `/etc` resolves onto the current drive (`C:\etc`).
#[cfg(unix)]
#[test]
fn absolute_paths_are_normalized_without_accessing_the_disk() {
    use std::path::PathBuf;
    assert_eq!(resolved_path(Path::new("/missing/../etc/./")), PathBuf::from("/etc"));
    assert_eq!(resolved_path(Path::new("/../../etc")), PathBuf::from("/etc"));
}

#[test]
fn relative_paths_use_the_process_working_directory() {
    assert_eq!(resolved_path(Path::new("")), std::env::current_dir().unwrap());
    assert_eq!(
        resolved_path(Path::new("missing/../project")),
        std::env::current_dir().unwrap().join("project")
    );
}
