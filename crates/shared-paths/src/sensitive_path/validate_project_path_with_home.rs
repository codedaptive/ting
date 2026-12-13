//! Project-root validation with an explicit home.

use std::fs;
use std::path::Path;

use super::resolved_path::resolved_path;
use super::sensitive_directory_refusal_with_home;

/// Fork src/utils.ts:345-360 gives a sensitive-directory refusal priority over stat errors.
pub fn validate_project_path_with_home(dir_path: &Path, home: Option<&Path>) -> Option<String> {
    if let Some(refusal) = sensitive_directory_refusal_with_home(dir_path, home) {
        return Some(refusal);
    }
    let resolved = resolved_path(dir_path);
    // Fork src/utils.ts:350-357 follows links and distinguishes a non-directory from a stat error.
    match fs::metadata(&resolved) {
        Ok(stats) if stats.is_dir() => None,
        Ok(_) => Some(format!("Path is not a directory: {}", resolved.to_string_lossy())),
        Err(_) => Some(format!(
            "Path does not exist or is not accessible: {}",
            resolved.to_string_lossy()
        )),
    }
}
