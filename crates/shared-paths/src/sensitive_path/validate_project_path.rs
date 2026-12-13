//! Project-root validation using the process user's home.

use std::path::Path;

use super::real_home::real_home;
use super::validate_project_path_with_home;

/// Fork src/utils.ts:345-360 refuses sensitive directories before checking their type.
pub fn validate_project_path(dir_path: &Path) -> Option<String> {
    validate_project_path_with_home(dir_path, real_home().as_deref())
}
