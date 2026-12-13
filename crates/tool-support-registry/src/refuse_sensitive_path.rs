//! Sensitive-path admission shared by project-backed tools and grep's nearest-root lookup.

use std::path::Path;

/// Fork src/mcp/tools.ts:2696-2705 checks existing paths and selected roots. Shared admission calls this
/// before the tool opens the project; grep also calls it after opening. Missing paths may still walk up.
pub fn refuse_sensitive_path(
    project_path: &Path,
    resolved_root: Option<&Path>,
    validate: impl Fn(&Path) -> Option<String>,
) -> Option<String> {
    // Fork src/mcp/tools.ts:3704-3711 (#2982): a file gets its folder's refusal.
    let checked =
        if project_path.is_file() { project_path.parent().unwrap_or(project_path) } else { project_path };
    if checked.exists() {
        if let Some(message) = validate(checked) {
            return Some(message);
        }
    }
    resolved_root.and_then(validate)
}
