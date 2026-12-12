use super::prefix_match::prefix_match;
use std::path::{Path, PathBuf};

pub fn package_manager_prefix_among<'a>(exe: &Path, prefixes: &[&'a str]) -> Option<&'a str> {
    prefix_match(
        &resolved(exe),
        &prefixes.iter().map(|&label| (label, resolved(Path::new(label)))).collect::<Vec<_>>(),
    )
}

fn resolved(path: &Path) -> PathBuf {
    std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf())
}
