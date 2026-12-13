//! `rust_dependency_crates`: the crates the project's manifests depend on.

use std::collections::BTreeSet;
use std::sync::Arc;

use crate::cargo_workspace_crate_map::cargo_workspace_crate_map;
use ::resolve_base::cargo_manifest::rust_manifest_dependencies;
use crate::rust_crate_graph_of::rust_crate_graph_of;
use crate::rust_project_crates::rust_project_crates;
use crate::rust_cx::RustCx;

/// The crates the root manifest and the workspace members' manifests depend on, of any kind, by the name code writes
/// them (`futures_util`), less the project's own (the fork's `rustDependencyCrates`). A dependency that is not renamed
/// and whose package is a project crate's package is that crate, which code names by its crate name, so it is left
/// out; every other dependency is named by its key.
pub fn rust_dependency_crates(cx: RustCx) -> Arc<BTreeSet<String>> {
    if let Some(hit) = cx.memo.crate_names.get("dependencies") {
        return hit;
    }
    let mut manifests = BTreeSet::from(["Cargo.toml".to_string()]);
    manifests.extend(cargo_workspace_crate_map(cx).iter().map(|(_, dir)| format!("{dir}/Cargo.toml")));
    let graph = rust_crate_graph_of(cx);
    let packages: BTreeSet<&str> = graph.crates.values().map(|c| c.package.as_str()).collect();
    let mut deps = BTreeSet::new();
    for manifest in &manifests {
        let text = cx.ctx.read_file(manifest).unwrap_or_default();
        let named = rust_manifest_dependencies(&text).into_iter();
        deps.extend(named.filter(|d| d.renamed || !packages.contains(d.pkg.as_str())).map(|d| d.key));
    }
    for own in rust_project_crates(cx).iter() {
        deps.remove(own);
    }
    cx.memo.crate_names.put("dependencies".into(), Arc::new(deps))
}
