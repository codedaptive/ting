use super::cold_context_tests::file;
use super::ColdContext;
use crate::context::ResolutionContext;
use std::path::Path;
use std::sync::Arc;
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
#[test]
fn lines_share_small_text_only() {
    let ctx = ColdContext::new(Path::new("."), &[], &[], &[], &[]);
    for (len, shared) in [(262144, true), (262145, false)] {
        let path = len.to_string();
        ctx.file_text.insert(
            &path,
            Some(Arc::from(format!("one\r\n{}", "x".repeat(len - 5)))),
        );
        let lines = ctx.read_lines(&path).unwrap();
        assert_eq!(lines[0], "one");
        assert_eq!(
            Arc::ptr_eq(&lines, &ctx.read_lines(&path).unwrap()),
            shared,
            "{len}"
        );
    }
}
