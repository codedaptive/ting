//! `root_relative_path`: a caller's path, relative or absolute, as a root-relative, `/`-separated string.

use std::path::Path;

use crate::normalize_path::normalize_path;

/// `path` as the root-relative, `/`-separated form the scan lists: `Some("")` for the root itself, `None` when it is
/// not under `root`. A relative `path` is read from the root; `.` and `..` resolve lexically, and a `..` past the root
/// is `None`. An absolute `path` is stripped of the raw `root` first, then of whichever of its ancestors is the root
/// by another spelling, since the walk builds paths from the raw root, and `git_visible_files` compares the canonical
/// root with git's own top-level path (macOS `/var` is `/private/var`).
pub fn root_relative_path(root: &Path, path: &Path) -> Option<String> {
    if path.is_relative() {
        return lexical(&path.to_string_lossy());
    }
    if let Ok(rest) = path.strip_prefix(root) {
        return lexical(&rest.to_string_lossy());
    }
    lexical(&below_root_alias(root, path)?.to_string_lossy())
}

/// `path` below its nearest ancestor that canonicalizes to the canonical `root`. Only that ancestor's spelling is
/// resolved: the parts below it are kept as written, so a symlink under the root still names its place in the root,
/// and a missing tail is fine because missing ancestors fail to canonicalize and the search moves up.
fn below_root_alias<'a>(root: &Path, path: &'a Path) -> Option<&'a Path> {
    let root = root.canonicalize().ok()?;
    let ancestor = path.ancestors().find(|ancestor| ancestor.canonicalize().is_ok_and(|real| real == root))?;
    path.strip_prefix(ancestor).ok()
}

/// `path` with `/` separators and `.`, `..` and empty parts resolved; `None` when a `..` leaves the start.
fn lexical(path: &str) -> Option<String> {
    let path = normalize_path(path);
    let mut parts = Vec::new();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            _ => parts.push(part),
        }
    }
    Some(parts.join("/"))
}
