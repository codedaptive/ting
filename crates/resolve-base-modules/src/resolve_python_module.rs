//! `resolve_python_module`: a Python import specifier to the file of the module it names (import-resolver.ts:867-946).

use super::is_python_external_head::is_python_external_head;
use super::is_within_dir::is_within_dir;
use super::python_module_at::python_module_at;
use super::python_module_index::PythonModuleIndex;
use super::python_module_under::python_module_under;
use super::python_root_heads::python_root_heads;
use resolve_base_paths::dir_of;
use resolve_base_paths::join_path;

/// The file of the module `specifier` names, seen from `from_file`: `pkg.sub.mod` -> `pkg/sub/mod.py`, `pkg` ->
/// `pkg/__init__.py`, `..sibling` relative to the importer's package. `None` for a specifier that is not a dotted name
/// (`^\.*[\w.]*$`, non-empty), an absolute one headed by a standard-library name (`is_python_external_head`), a
/// module the index does not hold, a relative import that climbs out of its top-level package, or two roots outside
/// the importer that both provide it. Not ported: the fork's last fall-back, a module only a script's own folder provides
/// (`pythonModuleOfScript`, import-resolver.ts:964-985).
pub fn resolve_python_module(specifier: &str, from_file: &str, index: &PythonModuleIndex) -> Option<String> {
    let well_formed = specifier
        .bytes()
        .skip_while(|&b| b == b'.')
        .all(|b| b == b'.' || b == b'_' || b.is_ascii_alphanumeric());
    if specifier.is_empty() || !well_formed {
        return None;
    }
    let importer_dir = dir_of(from_file);
    let rest = specifier.trim_start_matches('.');
    let dots = specifier.len() - rest.len();
    if dots > 0 {
        return relative_module(dots, rest, importer_dir, index);
    }
    if is_python_external_head(specifier) {
        return None;
    }
    let head = specifier.split('.').next().unwrap_or(specifier);
    absolute_module(&specifier.replace('.', "/"), head, importer_dir, index)
}

/// A relative specifier (import-resolver.ts:883-899): one dot is the importer's own package, each further dot climbs a
/// directory. Python refuses to climb out of a top-level regular package, and nothing is above the root.
fn relative_module(dots: usize, rest: &str, importer_dir: &str, index: &PythonModuleIndex) -> Option<String> {
    let mut base = importer_dir;
    for _ in 1..dots {
        // Only a regular package proves where the top is; a namespace package's boundary is unknown.
        if index.package_dirs.contains(base) && !index.package_dirs.contains(dir_of(base)) {
            return None;
        }
        if base.is_empty() {
            return None;
        }
        base = dir_of(base);
    }
    if !rest.is_empty() {
        return python_module_under(base, &rest.replace('.', "/"), index);
    }
    // `from . import x`: the package itself, its `__init__.py`.
    let init = join_path(base, "__init__.py");
    index.files.contains(&init).then_some(init)
}

/// An absolute specifier (import-resolver.ts:901-946). A root containing the importer is on its path, nearest first:
/// the first holding the module answers, and one holding `head` concretely without the module stops the search, as
/// Python stops there. Otherwise a root elsewhere whose reach includes the importer: a single one holding `head`
/// concretely answers, several are ambiguous; with none, the namespace portions must agree on one file.
fn absolute_module(rel_path: &str, head: &str, importer_dir: &str, index: &PythonModuleIndex) -> Option<String> {
    let containing = containing_roots(head, importer_dir, index);
    let mut head_is_local = false;
    for root in &containing {
        if let Some(hit) = python_module_under(root, rel_path, index) {
            return Some(hit);
        }
        head_is_local |= python_module_at(&join_path(root, head), index).is_some();
    }
    if head_is_local {
        return None;
    }
    let reaches = |root: &String| {
        !containing.contains(&root.as_str())
            && (index.project_roots.contains(root)
                || index
                    .local_roots
                    .get(root)
                    .is_some_and(|reach| is_within_dir(importer_dir, reach)))
    };
    let (concrete, namespace) = python_root_heads(head, index);
    let concrete: Vec<&String> = concrete.iter().filter(|root| reaches(root)).collect();
    match concrete.as_slice() {
        [only] => return python_module_under(only, rel_path, index),
        [] => {}
        _ => return None,
    }
    let mut found: Option<String> = None;
    for root in namespace.iter().filter(|root| reaches(root)) {
        let Some(hit) = python_module_under(root, rel_path, index) else {
            continue;
        };
        if found.as_ref().is_some_and(|prior| *prior != hit) {
            return None;
        }
        found = Some(hit);
    }
    found
}

/// The importer's directory and each directory above it, nearest first, that is a root (import-resolver.ts:906-914):
/// a project or local root, or a directory that is not a package and is the importer's own or holds the importer under
/// `head`.
fn containing_roots<'a>(head: &str, importer_dir: &'a str, index: &PythonModuleIndex) -> Vec<&'a str> {
    let mut out = Vec::new();
    let mut dir = Some(importer_dir);
    while let Some(d) = dir {
        let is_root = index.project_roots.contains(d)
            || index.local_roots.contains_key(d)
            || (!index.package_dirs.contains(d)
                && (d == importer_dir || is_within_dir(importer_dir, &join_path(d, head))));
        if is_root {
            out.push(d);
        }
        dir = (!d.is_empty()).then(|| dir_of(d));
    }
    out
}
