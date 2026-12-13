//! `crate_dependency_dir`: the project crate a manifest's dependency is.

use crate::add_crate::add_crate;
use resolve_rust_cargo::GraphBuild;
use ::resolve_base::cargo_manifest::ManifestDependency;
use ::resolve_base::paths::normalize_path;
use crate::rust_cx::RustCx;

/// `rel` from the project directory `dir`, as a project directory; `None` when it leaves the project.
fn join(dir: &str, rel: &str) -> Option<String> {
    if dir.is_empty() && rel.starts_with('/') {
        return None;
    }
    let joined = normalize_path(&if dir.is_empty() { rel.to_string() } else { format!("{dir}/{rel}") });
    (joined != ".." && !joined.starts_with("../")).then_some(joined)
}

/// The directory of the project crate that `dep`, named in the manifest of the crate at `dir`, is: the one at its
/// `path` (the workspace's, through `shared`, for `workspace = true`), added to the graph when it is no member; else
/// the first crate of its package name. `None` for a crate from outside the project.
pub(crate) fn crate_dependency_dir(
    cx: RustCx,
    dir: &str,
    dep: &ManifestDependency,
    shared: Option<&ManifestDependency>,
    build: &mut GraphBuild,
) -> Option<String> {
    let at = match shared {
        Some(s) => s.path.as_deref().and_then(|p| join("", p)),
        None => dep.path.as_deref().and_then(|p| join(dir, p)),
    };
    if let Some(at) = at.filter(|at| add_crate(cx, at, build)) {
        return Some(at);
    }
    let pkg = shared.map_or(&dep.pkg, |s| &s.pkg);
    build.by_name.get(pkg).cloned()
}
