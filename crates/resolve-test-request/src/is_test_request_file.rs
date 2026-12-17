//! `is_test_request_file`: a Java, Kotlin or PHP test file (fork 4fdda779, tier-synthesizer.ts:920, 943, 1187).

use ::shared_files::is_test_path;

/// Whether `file_path` ends `.java`, `.kt`, `.kts` or `.php` (case-sensitive) and names a test suite: the files the
/// test request pass reads (4fdda779 :920, :943, :1187).
pub(crate) fn is_test_request_file(file_path: &str) -> bool {
    [".java", ".kt", ".kts", ".php"]
        .iter()
        .any(|suffix| file_path.ends_with(suffix))
        && is_test_path(file_path)
}
