// codechi:test zit
use super::cold_context_tests::file;
use super::ColdContext;
use crate::context::ResolutionContext;
use std::path::Path;

#[test]
fn file_exists_is_true_for_indexed_files_and_false_for_missing_folders() {
    let ctx = ColdContext::new(Path::new("root"), &[], &[file("src/a.rs", None)], &[], &[]);
    for (path, expected) in [
        ("src/a.rs", true),
        (r"src\a.rs", true),
        ("src", false),
        ("missing\0", false),
    ] {
        assert_eq!(ctx.file_exists(path), expected, "{path}");
    }
}
#[test]
fn indexed_files_do_not_make_missing_directories_exist() {
    let ctx = ColdContext::new(
        Path::new("no-such-root"),
        &[],
        &[file("src/deep/a.rs", None)],
        &[],
        &[],
    );
    let mut failures = Vec::new();
    for (path, expected) in [
        ("src/deep/a.rs", true),
        ("src", false),
        ("src/deep", false),
    ] {
        let actual = ctx.file_exists(path);
        if actual != expected {
            failures.push(format!("file_exists({path:?}): expected {expected}, got {actual}"));
        }
    }
    for (path, expected) in [("src", false), ("src/deep", false), ("", false)] {
        let actual = ctx.is_directory(path);
        if actual != expected {
            failures.push(format!("is_directory({path:?}): expected {expected}, got {actual}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
