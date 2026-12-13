//! The class or function a Python module declares, as seen from a file.

use resolve_base_model::context::ResolutionContext;
use shared_model::Node;

use crate::python_def_node::python_def_node;
use crate::python_unique::python_unique;
use crate::python_def_kind::PythonDefKind;

/// The class `class_name` declared in the Python module `module_path` as seen from `from_file` (`pkg.a`, `.a`,
/// `..core`), or `None` (fork `pythonModuleClass`, name-matcher.ts:28347-28373). A relative path is anchored at
/// `from_file`'s directory, one level up per dot after the first, and `None` when it climbs past the root. The
/// module is `<rel>.py`, `<rel>/__init__.py` or `<rel>.pyi`; an absolute one also matches under a source root by
/// path suffix (`src/pkg/a.py`). The node must be unique among Python nodes of that name and kind; with
/// `PythonDefKind::Function` only a module-level function (qualified name equal to its name) counts. A class a
/// package `__init__` re-exports from another file is not found.
pub fn python_module_class(
    module_path: &str,
    class_name: &str,
    from_file: &str,
    ctx: &dyn ResolutionContext,
    kind: PythonDefKind,
) -> Option<Node> {
    let dots = module_path.len() - module_path.trim_start_matches('.').len();
    let rel = module_file_path(&module_path[dots..], dots, from_file)?;
    let wanted = [format!("{rel}.py"), format!("{rel}/__init__.py"), format!("{rel}.pyi")];
    let in_module = |n: &Node| {
        let fp = n.file_path.replace('\\', "/");
        wanted.iter().any(|w| fp == *w || (dots == 0 && fp.ends_with(&format!("/{w}"))))
    };
    python_unique(ctx.get_nodes_by_name(class_name).into_iter().filter(|n| python_def_node(n, kind) && in_module(n)))
}

/// The module's path without extension (fork name-matcher.ts:28354-28364): its dots as slashes, a relative one
/// (`dots` leading dots) anchored at `from_file`'s directory and one level up per dot after the first; `None` when
/// that climbs past the root or the path is empty.
fn module_file_path(module: &str, dots: usize, from_file: &str) -> Option<String> {
    let rel = module.replace('.', "/");
    if dots == 0 {
        return Some(rel).filter(|r| !r.is_empty());
    }
    let from = from_file.replace('\\', "/");
    let mut dir: Vec<&str> = from.split('/').collect();
    dir.pop();
    for _ in 1..dots {
        dir.pop()?;
    }
    if !rel.is_empty() {
        dir.push(&rel);
    }
    Some(dir.join("/")).filter(|r| !r.is_empty())
}
