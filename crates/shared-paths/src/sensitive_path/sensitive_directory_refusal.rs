//! Sensitive-directory refusal using the process user's home.

use std::path::Path;

use super::real_home::real_home;
use super::sensitive_directory_refusal_with_home;

/// Fork src/utils.ts:369-397 checks sensitive roots without requiring an existing directory.
pub fn sensitive_directory_refusal(dir_path: &Path) -> Option<String> {
    sensitive_directory_refusal_with_home(dir_path, real_home().as_deref())
}
