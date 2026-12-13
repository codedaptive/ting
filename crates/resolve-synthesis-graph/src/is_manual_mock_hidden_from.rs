//! Manual-mock visibility (fork 4fdda779, name-matcher.ts:2255-2257).

use crate::is_manual_mock_path::is_manual_mock_path;
use ::shared_files::is_test_path;

/// A manual mock is hidden from references outside test code (4fdda779).
pub fn is_manual_mock_hidden_from(candidate_path: &str, from_path: &str) -> bool {
    is_manual_mock_path(candidate_path) && !is_test_path(from_path)
}
