//! `python_module_under`: the module file of a dotted path below a root (import-resolver.ts:826-842).

use super::python_module_at::python_module_at;
use super::python_module_index::PythonModuleIndex;
use resolve_base_paths::join_path;

/// The module file for the dotted path `rel_path` (slash-joined, `pkg/sub/mod`) under `root`, walked as the import
/// system walks it: every prefix must be a package, regular (`__init__.py`) or a namespace directory, so a prefix
/// that is a plain module (`pkg/sub.py` with no `pkg/sub/__init__.py`) ends the walk and `pkg.sub.x` does not exist
/// even when `pkg/sub/x.py` does. An empty part (`pkg..x`, a trailing `pkg.`) names no module: the fork joins it
/// unnormalized and finds no file at a `//` path.
pub(crate) fn python_module_under(root: &str, rel_path: &str, index: &PythonModuleIndex) -> Option<String> {
    let parts: Vec<&str> = rel_path.split('/').collect();
    if parts.contains(&"") {
        return None;
    }
    let mut base = root.to_string();
    for part in &parts[..parts.len() - 1] {
        base = join_path(&base, part);
        if index.files.contains(&join_path(&base, "__init__.py")) {
            continue;
        }
        if index.files.contains(&format!("{base}.py")) || !index.dirs.contains(&base) {
            return None;
        }
    }
    python_module_at(&join_path(root, rel_path), index)
}
