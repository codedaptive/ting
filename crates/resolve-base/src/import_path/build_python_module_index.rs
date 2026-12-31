use std::collections::BTreeMap;
use std::collections::BTreeSet;

use super::declared_python_roots::declared_python_roots;
use super::pytest_python_paths::pytest_python_paths;
use super::is_within_dir::is_within_dir;
use super::python_module_index::PythonModuleIndex;
use crate::context::ResolutionContext;
use crate::paths::dir_of;
use crate::paths::join_path;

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
    add_service_roots(ctx, &mut index, &mut local_roots);
    local_roots.retain(|root, _| !index.project_roots.contains(root));
    index.local_roots = local_roots;
    index
}

fn add_service_roots(
    ctx: &dyn ResolutionContext,
    index: &mut PythonModuleIndex,
    local_roots: &mut BTreeMap<String, String>,
) {
    for service in &index.dirs {
        if !service.is_empty() && !has_python_config(service, index, ctx) {
            continue;
        }
        let reach = service_reach(service, &index.package_dirs);
        for root in service_roots(service, index, &|p| ctx.read_file(p)) {
            match reach {
                None => {
                    index.project_roots.insert(root);
                }
                Some(reach) => add_local(local_roots, &root, reach),
            }
        }
    }
}

fn service_roots(
    service: &str,
    index: &PythonModuleIndex,
    read: &dyn Fn(&str) -> Option<String>,
) -> Vec<String> {
    let mut roots = vec![service.to_owned()];
    let src = join_path(service, "src");
    if index.dirs.contains(&src) && !index.package_dirs.contains(&src) {
        roots.push(src);
    }
    for root in declared_python_roots(service, read)
        .into_iter()
        .chain(pytest_python_paths(service, read))
    {
        if index.dirs.contains(&root) && !roots.contains(&root) {
            roots.push(root);
        }
    }
    roots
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
