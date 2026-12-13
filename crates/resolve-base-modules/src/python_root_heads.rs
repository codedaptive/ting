//! `python_root_heads`: the roots providing a top-level module name (import-resolver.ts:844-865).

use super::python_module_at::python_module_at;
use super::python_module_index::PythonModuleIndex;
use resolve_base_paths::join_path;

/// How a root provides a top-level name.
enum HeadKind {
    /// A regular package or a module file.
    Concrete,
    /// A directory holding Python files somewhere below, with no file of its own.
    Namespace,
}

/// How `root` provides the top-level name `head`: concretely, as a namespace portion, or not at all.
fn python_head_kind(root: &str, head: &str, index: &PythonModuleIndex) -> Option<HeadKind> {
    let base = join_path(root, head);
    if python_module_at(&base, index).is_some() {
        return Some(HeadKind::Concrete);
    }
    index.dirs.contains(&base).then_some(HeadKind::Namespace)
}

/// Every root, project roots first and then local roots, that provides the top-level name `head`, split into
/// (concrete, namespace): a regular package or module shadows a namespace portion. Memoised per name on the index,
/// so a large monorepo scans its roots once per name, not once per reference.
pub(crate) fn python_root_heads(head: &str, index: &PythonModuleIndex) -> (Vec<String>, Vec<String>) {
    if let Some(hit) = index.heads.borrow().get(head) {
        return hit.clone();
    }
    let mut heads = (Vec::new(), Vec::new());
    for root in index.project_roots.iter().chain(index.local_roots.keys()) {
        match python_head_kind(root, head, index) {
            Some(HeadKind::Concrete) => heads.0.push(root.clone()),
            Some(HeadKind::Namespace) => heads.1.push(root.clone()),
            None => {}
        }
    }
    index
        .heads
        .borrow_mut()
        .insert(head.to_string(), heads.clone());
    heads
}
