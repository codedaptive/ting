//! `is_test_only`: whether a module holds only test files.

use super::Module;
use tool_support::queries_shared::is_blast_test_path;

/// The fork's `isTestOnly` (blast.ts:585-587): true when the module has files and every one is a test file.
pub(crate) fn is_test_only(module: &Module) -> bool {
    !module.files.is_empty() && module.files.iter().all(|f| is_blast_test_path(f))
}
