//! `is_go_test_file`: whether a path is a Go test file.

/// Whether `file` is a Go test file, `…_test.go` (fork `/_test\.go$/`,
/// `src/resolution/name-matcher.ts:27245, 27471`).
pub fn is_go_test_file(file: &str) -> bool {
    file.ends_with("_test.go")
}
