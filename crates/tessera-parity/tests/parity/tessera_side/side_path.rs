//! The physical (symlink-free) path of `<root>/<rel>`, so it compares equal to what the fake's `pwd -P` logs.
use std::path::Path;

pub fn side_path(root: &Path, rel: &str) -> String {
    root.join(rel).canonicalize().unwrap().display().to_string()
}
