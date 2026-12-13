use std::fmt::Display;
use std::path::{Path, PathBuf};

/// The `cargo:rerun-if-changed=` lines for the files that move when HEAD moves: `root_of(dir)` finds the working-copy
/// root (`dir` itself need not hold the store), then `watch_paths_of(root)` names the files, one line each, in order.
/// When either read fails, one `cargo:warning=` line naming that read and its cause, so a build that follows no HEAD
/// says so.
pub fn head_watch_lines<E: Display>(
    dir: &Path,
    root_of: impl Fn(&Path) -> Result<PathBuf, E>,
    watch_paths_of: impl Fn(&Path) -> Result<Vec<PathBuf>, E>,
) -> Vec<String> {
    let root = match root_of(dir) {
        Ok(root) => root,
        Err(err) => {
            return vec![format!("cargo:warning=no HEAD watch: working_copy_root({}) failed: {err}", dir.display())]
        }
    };
    match watch_paths_of(&root) {
        Ok(paths) => paths.iter().map(|path| format!("cargo:rerun-if-changed={}", path.display())).collect(),
        Err(err) => vec![format!("cargo:warning=no HEAD watch: head_watch_paths({}) failed: {err}", root.display())],
    }
}
