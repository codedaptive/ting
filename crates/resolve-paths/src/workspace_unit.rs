//! `workspace_unit`: the workspace unit a file is in, the deepest Cargo crate or JavaScript package folder holding it.

use resolve_rust_context::rust_crate_graph_of;
use resolve_scope_data::RustMemo;
use resolve_rust_context::RustCx;
use resolve_base_model::context::ResolutionContext;
use resolve_base_packages::load_workspace_packages;

/// Whether `folder` holds `file`: the project root (`""`) holds every file.
fn holds(folder: &str, file: &str) -> bool {
    folder.is_empty() || file.strip_prefix(folder).is_some_and(|rest| rest.starts_with('/'))
}

/// The unit `file` is in, whatever its language: the deepest folder holding it among the crate directories in the
/// crate graph the Rust resolver reads (`""` for the root package, which holds every file) and the package folders of
/// the JavaScript workspace (package.json workspaces, pnpm-workspace.yaml, ohpm and path dependencies, scoped ones
/// included). `None` when no such folder holds it. Each call builds a local `RustMemo`, so it reads the manifests
/// afresh.
pub fn workspace_unit(ctx: &dyn ResolutionContext, file: &str) -> Option<String> {
    let memo = RustMemo::default();
    let crates = rust_crate_graph_of(RustCx { ctx, memo: &memo });
    let packages = load_workspace_packages(ctx).unwrap_or_default();
    let package_dirs = packages.by_name.values().chain(packages.scoped_by_name.values().flat_map(|m| m.values()));
    crates
        .crates
        .keys()
        .chain(package_dirs)
        .filter(|folder| holds(folder, file))
        .max_by_key(|folder| folder.len())
        .cloned()
}
