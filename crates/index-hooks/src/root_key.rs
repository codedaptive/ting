//! `root_key`: how a hook block names its project root.

use std::path::Path;

/// The fork's `rootKey`: the resolved root (links followed where possible, else the absolute path) with forward
/// slashes, which Git for Windows' `sh` also accepts.
pub(super) fn root_key(project_root: &Path) -> String {
    let resolved = ::shared_paths::canonical_path(project_root);
    let text = resolved.to_string_lossy();
    if cfg!(windows) {
        text.replace('\\', "/")
    } else {
        text.into_owned()
    }
}
