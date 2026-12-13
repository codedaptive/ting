//! `python_dotted_name`: a Python file's dotted module name below the longest root that holds it.

use super::python_module_index::PythonModuleIndex;

/// `stem` below `root`: all of it under the project root `""`, else what follows `root/`.
fn under<'a>(stem: &'a str, root: &str) -> Option<&'a str> {
    if root.is_empty() {
        return Some(stem);
    }
    stem.strip_prefix(root)?.strip_prefix('/')
}

/// `file`'s dotted module name (`pkg/sub/leaf.py` → `pkg.sub.leaf`) below the longest of the index's project and
/// local roots that holds it; a package's `__init__.py` gives the package's name. The file need not be indexed or on
/// disk. `None` for a file not ending in `.py`, and for the root's own `__init__.py`.
pub fn python_dotted_name(file: &str, index: &PythonModuleIndex) -> Option<String> {
    let stem = file.strip_suffix(".py")?;
    let (_, rel) = index
        .project_roots
        .iter()
        .chain(index.local_roots.keys())
        .filter_map(|root| Some((root.len(), under(stem, root)?)))
        .max_by_key(|(len, _)| *len)?;
    let rel = if rel == "__init__" { "" } else { rel.strip_suffix("/__init__").unwrap_or(rel) };
    (!rel.is_empty()).then(|| rel.replace('/', "."))
}
