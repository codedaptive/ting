//! `root_relative`: a real path written as the index's key for it.

use std::path::Path;

/// `path`, a real path inside `root`, relative to `root` in the index's `/`-separated form; None when it is not
/// under `root`. The strip is by components, so `path` and `root` must be in the same form (both canonical).
pub fn root_relative(root: &Path, path: &Path) -> Option<String> {
    Some(
        path.strip_prefix(root)
            .ok()?
            .components()
            .map(|part| part.as_os_str().to_string_lossy())
            .collect::<Vec<_>>()
            .join("/"),
    )
}
