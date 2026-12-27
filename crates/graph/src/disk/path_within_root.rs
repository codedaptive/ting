use std::path::{Component, Path, PathBuf};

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

pub(super) fn contained_path(
    root: &Path,
    file_path: &str,
    canonicalize: impl Fn(&Path) -> Option<PathBuf>,
) -> Option<PathBuf> {
    let lexical_root = resolve(root)?;
    let lexical = resolve(&lexical_root.join(file_path))?;
    if !lexical.starts_with(&lexical_root) {
        return None;
    }
    let real_root = canonicalize(&lexical_root)?;
    let real = canonicalize(&lexical)?;
    real.starts_with(&real_root).then_some(real)
}

pub fn path_within_root(root: &Path, file_path: &str) -> Option<PathBuf> {
    contained_path(root, file_path, |path| path.canonicalize().ok())
}
