//! `lexical_normalize`: a native path with `.` and `..` collapsed on the text alone, as `path.resolve` does.

use std::path::{Component, Path, PathBuf};

/// `path` with `.` and empty segments dropped and each `..` taking off the name before it; `..` at a file-system root
/// or prefix stays at the root, and a relative path keeps the leading `..` it cannot pop. No file-system access: a
/// symlink is not followed and a relative path is not made absolute.
pub fn lexical_normalize(path: &Path) -> PathBuf {
    let mut out: Vec<Component> = Vec::new();
    for c in path.components() {
        match c {
            Component::CurDir => {}
            Component::ParentDir => match out.last() {
                Some(Component::Normal(_)) => {
                    out.pop();
                }
                Some(Component::RootDir | Component::Prefix(_)) => {}
                _ => out.push(c),
            },
            _ => out.push(c),
        }
    }
    out.iter().collect()
}
