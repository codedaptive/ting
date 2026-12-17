use shared::test_support::TempDir;
use std::fs;

use graph_go::GoPackageReader;

fn temp_project(tag: &str) -> TempDir {
    let dir = TempDir::new(tag);
    fs::create_dir_all(dir.join("binding")).unwrap();
    fs::write(dir.join("context.go"), "// Package gin is the root.\npackage gin\n\ntype Context struct{}\n").unwrap();
    fs::write(dir.join("binding/binding.go"), "package binding\n").unwrap();
    fs::write(dir.join("notes.txt"), "no clause here\n").unwrap();
    dir
}

#[test]
fn reads_each_files_clause_and_declares_nothing_outside_the_root() {
    let dir = temp_project("read");
    let reader = GoPackageReader::new(&dir.path);
    assert_eq!(reader.package_of("context.go").as_deref(), Some("gin"));
    assert_eq!(reader.package_of("binding/binding.go").as_deref(), Some("binding"));
    assert_eq!(reader.package_of("notes.txt"), None);
    assert_eq!(reader.package_of("missing.go"), None);
    assert_eq!(reader.package_of("../context.go"), None);
    assert_eq!(reader.package_of("/etc/hosts"), None);
    // Cached: a changed file still reads as it did.
    fs::write(dir.join("context.go"), "package other\n").unwrap();
    assert_eq!(reader.package_of("context.go").as_deref(), Some("gin"));
}

#[cfg(unix)]
#[test]
fn a_symlink_out_of_the_root_declares_nothing() {
    let dir = temp_project("link");
    let outside = temp_project("outside");
    std::os::unix::fs::symlink(outside.join("context.go"), dir.join("escape.go")).unwrap();
    assert_eq!(GoPackageReader::new(&dir.path).package_of("escape.go"), None);
}

#[test]
fn bounded_header() {
    let dir = temp_project("limit");
    let reader = GoPackageReader::new(&dir.path);
    let path = dir.join("large.go");
    fs::write(&path, format!("{}package late\n", "\n".repeat(8192))).unwrap();
    assert_eq!(reader.package_of("large.go"), None);
    fs::write(&path, "package early\n").unwrap();
    assert_eq!(reader.package_of("large.go"), None);
    assert_eq!(GoPackageReader::new(&dir.path).package_of("large.go").as_deref(), Some("early"));
}
