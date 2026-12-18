use ::tool_support::handlers::xiu::root_relative;
use std::path::{Path, PathBuf};

pub fn relative_in_root(root: &Path, path: &str) -> String {
    let asked = Path::new(path);
    if !asked.is_absolute() {
        return path.to_string();
    }
    root_relative(root, asked)
        .or_else(|| real_relative(root, asked))
        .filter(|relative| !relative.is_empty())
        .unwrap_or_else(|| path.to_string())
}

fn real_relative(root: &Path, asked: &Path) -> Option<String> {
    let real_root = root.canonicalize().ok()?;
    root_relative(&real_root, &real_path(asked)?)
}

fn real_path(asked: &Path) -> Option<PathBuf> {
    asked.canonicalize().ok().or_else(|| {
        Some(
            asked
                .parent()?
                .canonicalize()
                .ok()?
                .join(asked.file_name()?),
        )
    })
}
