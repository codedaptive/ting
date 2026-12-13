//! `lexical_root_relative`: an absolute path as a project-relative one, worked out without the file system.

use std::ffi::OsString;
use std::path::Path;

use resolve_base_paths::{lexical_normalize, node_relative};

/// The path's components, made absolute and with `.` and `..` collapsed by text alone (`lexical_normalize`): `..`
/// drops the last name and stays put at the file-system root, as `path.resolve` does. The root and any prefix stay
/// leading components.
fn lexical_components(path: &Path) -> Option<Vec<OsString>> {
    let normal = lexical_normalize(&std::path::absolute(path).ok()?);
    Some(normal.components().map(|c| c.as_os_str().to_os_string()).collect())
}

/// `target` relative to `root`, `/`-separated, as the fork's `path.relative(root, path.resolve(target))` gives it:
/// both made absolute (a relative `root` against the working directory), `.` and `..` collapsed lexically (no
/// symlinks followed, no file-system access), then `node_relative` on the host's rule: one `..` per root component
/// left after the shared ones, and `""` when the two are equal. Components compare whole, so `/a/bc` is not under
/// `/a/b`; on Windows they compare case folded, and a target on another drive gives the target's absolute text.
/// None only when a path cannot be made absolute.
pub(super) fn lexical_root_relative(root: &Path, target: &Path) -> Option<String> {
    Some(node_relative(&lexical_components(root)?, &lexical_components(target)?, cfg!(windows)))
}
