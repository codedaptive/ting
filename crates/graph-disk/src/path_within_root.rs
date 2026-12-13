//! The read-path containment check of the fork's `validatePathWithinRoot`.

use std::path::{Component, Path, PathBuf};

/// `path.resolve`: `path` made absolute against the working directory, with `.` and `..` applied lexically (a
/// `..` at the filesystem root stays there).
fn resolve(path: &Path) -> Option<PathBuf> {
    let absolute = if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir().ok()?.join(path)
    };
    let mut out = PathBuf::new();
    for part in absolute.components() {
        match part {
            Component::ParentDir => {
                out.pop();
            }
            Component::CurDir => {}
            other => out.push(other.as_os_str()),
        }
    }
    Some(out)
}

/// The real path of `file_path` resolved against `root`, or `None` when it leaves the root lexically (after
/// `..` is applied: an absolute path inside the root, or one that leaves and comes back, is in), when its real
/// path (symlinks followed) is outside the root's real path, or when it does not exist: a file that cannot be read
/// declares nothing and has no source to show, so the fork's handling of a missing leaf for writes is not needed here.
pub fn path_within_root(root: &Path, file_path: &str) -> Option<PathBuf> {
    let lexical_root = resolve(root)?;
    let lexical = resolve(&lexical_root.join(file_path))?;
    if !lexical.starts_with(&lexical_root) {
        return None;
    }
    let real_root = lexical_root.canonicalize().ok()?;
    let real = lexical.canonicalize().ok()?;
    real.starts_with(&real_root).then_some(real)
}
