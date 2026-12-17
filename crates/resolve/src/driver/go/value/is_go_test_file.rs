//! `is_go_test_file`: whether a path is a Go test file.

/// Whether `file` is a Go test file, `…_test.go` (fork `/_test\.go$/`,
/// `src/resolution/name-matcher.ts:27245, 27471`).
pub(crate) fn is_go_test_file(file: &str) -> bool {
    ::shared::is_declared_test(file) || file.ends_with("_test.go")
}
