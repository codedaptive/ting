//! `relative_to_root`: an absolute directory as a `/`-separated path from the project root (Node's `path.relative`).

use std::ffi::OsString;
use std::path::Path;

use resolve_base_paths::{lexical_normalize, node_relative};

/// The components of a path with `.` and `..` worked out on the text alone by `lexical_normalize`, as `path.resolve`
/// does: no link is followed and `..` at the filesystem root stays there. The root and any prefix stay leading
/// components, so two paths on different drives share none.
fn segments(path: &Path) -> Vec<OsString> {
    lexical_normalize(path).components().map(|c| c.as_os_str().to_os_string()).collect()
}

/// `dir` relative to `root`, both absolute, by `node_relative` on the host's rule: `""` for the root itself, leading
/// `..` segments for a directory outside it (`/usr/include` from `/project` is `../usr/include`), case folded on
/// Windows, where a directory on another drive gives its own absolute `/`-separated text.
pub(super) fn relative_to_root(root: &Path, dir: &Path) -> String {
    node_relative(&segments(root), &segments(dir), cfg!(windows))
}
