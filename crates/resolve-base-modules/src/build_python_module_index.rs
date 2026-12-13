//! `build_python_module_index`: index the project's Python files and roots (import-resolver.ts:687-743).

use std::collections::BTreeMap;
use std::collections::BTreeSet;

use super::is_within_dir::is_within_dir;
use super::python_module_index::PythonModuleIndex;
use resolve_base_model::context::ResolutionContext;
use resolve_base_paths::dir_of;
use resolve_base_paths::join_path;

/// Directory names that by convention hold code that is not the project's importable API (import-resolver.ts:609-626).
/// A service nested under one answers only importers inside that directory, never the whole project.
const PYTHON_NON_PROJECT_DIRS: &[&str] = &[
    "tests",
    "test",
    "testing",
    "fixtures",
    "testdata",
    "examples",
    "example",
    "samples",
    "vendor",
    "third_party",
];

/// The Python module index of the context's indexed files. Roots, where top-level modules are found from:
/// - the parent of every top-level regular package is a local root reaching itself;
/// - a service directory (the project root, or a directory with an indexed `setup.py` or a `pyproject.toml` or
///   `setup.cfg` on disk) is a root, and so is its `src` when that holds Python files and is not a package. A service
///   root answers the whole project (a project root) unless `service_reach` limits it (a local root).
///
/// Two local claims on one root keep the wider reach; a project root is never also local. Not ported: the package
/// directories a `pyproject.toml` or `setup.cfg` declares (fork `declaredPythonRoots`, import-resolver.ts:756-805).
pub fn build_python_module_index(ctx: &dyn ResolutionContext) -> PythonModuleIndex {
    let mut index = PythonModuleIndex::default();
    index.dirs.insert(String::new());
    for file in ctx.get_all_files() {
        if !file.ends_with(".py") {
            continue;
        }
        let mut dir = dir_of(&file);
        if file == "__init__.py" || file.ends_with("/__init__.py") {
            index.package_dirs.insert(dir.to_string());
        }
        while !dir.is_empty() && index.dirs.insert(dir.to_string()) {
            dir = dir_of(dir);
        }
        index.files.insert(file);
    }
    let mut local_roots = BTreeMap::new();
    for dir in &index.package_dirs {
        let mut top = dir.as_str();
        while !top.is_empty() && index.package_dirs.contains(dir_of(top)) {
            top = dir_of(top);
        }
        if !top.is_empty() {
            add_local(&mut local_roots, dir_of(top), dir_of(top));
        }
    }
    index.project_roots.insert(String::new());
    for service in &index.dirs {
        if !service.is_empty() && !has_python_config(service, &index, ctx) {
            continue;
        }
        let reach = service_reach(service, &index.package_dirs);
        let src = join_path(service, "src");
        let has_src = index.dirs.contains(&src) && !index.package_dirs.contains(&src);
        for root in std::iter::once(service.as_str()).chain(has_src.then_some(src.as_str())) {
            match reach {
                None => {
                    index.project_roots.insert(root.to_string());
                }
                Some(reach) => add_local(&mut local_roots, root, reach),
            }
        }
    }
    local_roots.retain(|root, _| !index.project_roots.contains(root));
    index.local_roots = local_roots;
    index
}

/// Whether `service` holds a Python build config: an indexed `setup.py`, or a `pyproject.toml` or `setup.cfg` on disk.
fn has_python_config(service: &str, index: &PythonModuleIndex, ctx: &dyn ResolutionContext) -> bool {
    index.files.contains(&join_path(service, "setup.py"))
        || ctx.file_exists(&join_path(service, "pyproject.toml"))
        || ctx.file_exists(&join_path(service, "setup.cfg"))
}

/// Where a service's roots may answer from (import-resolver.ts:700-711): everywhere (`None`) for the project root or
/// a service under neither a package nor a non-project directory; only itself when it is a package or a package
/// encloses it; else the nearest enclosing directory named in `PYTHON_NON_PROJECT_DIRS`.
fn service_reach<'a>(service: &'a str, package_dirs: &BTreeSet<String>) -> Option<&'a str> {
    if service.is_empty() {
        return None;
    }
    if package_dirs.contains(service) {
        return Some(service);
    }
    let mut above = dir_of(service);
    while !above.is_empty() {
        if package_dirs.contains(above) {
            return Some(service);
        }
        let name = above.rsplit('/').next().unwrap_or(above);
        if PYTHON_NON_PROJECT_DIRS.contains(&name) {
            return Some(above);
        }
        above = dir_of(above);
    }
    None
}

/// Records `root` as local with `reach`; a root claimed twice keeps the wider reach (import-resolver.ts:714-718).
fn add_local(local_roots: &mut BTreeMap<String, String>, root: &str, reach: &str) {
    if local_roots
        .get(root)
        .is_none_or(|prior| is_within_dir(prior, reach))
    {
        local_roots.insert(root.to_string(), reach.to_string());
    }
}
