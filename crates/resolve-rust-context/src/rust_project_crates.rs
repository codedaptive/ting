//! `rust_project_crates`: the project's own crate names.

use std::collections::BTreeSet;
use std::sync::Arc;

use crate::cargo_workspace_crate_map::cargo_workspace_crate_map;
use ::resolve_base::cargo_manifest::parse_crate_name;
use crate::rust_cx::RustCx;

/// The project's own crate names as code writes them (`tokio`, `tokio_util`): the root manifest's crate name and the
/// workspace's members' (the fork's `rustProjectCrates`), each the `[lib]` name when set, else the package name with
/// `-` as `_`. The manifests are no indexed files; they are read from disk.
pub fn rust_project_crates(cx: RustCx) -> Arc<BTreeSet<String>> {
    if let Some(hit) = cx.memo.crate_names.get("project") {
        return hit;
    }
    let mut crates = BTreeSet::new();
    if let Some(root) = cx.ctx.read_file("Cargo.toml").and_then(|t| parse_crate_name(&t)) {
        crates.insert(root);
    }
    crates.extend(cargo_workspace_crate_map(cx).iter().map(|(name, _)| name.clone()));
    cx.memo.crate_names.put("project".into(), Arc::new(crates))
}
