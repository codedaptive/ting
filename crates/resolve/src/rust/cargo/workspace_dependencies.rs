use std::collections::BTreeMap;

use ::resolve_base::cargo_manifest::{rust_manifest_dependencies, DependencyKind, ManifestDependency};

pub(super) fn workspace_dependencies(root_manifest: &str) -> BTreeMap<String, ManifestDependency> {
    rust_manifest_dependencies(root_manifest)
        .into_iter()
        .filter(|d| d.kind == DependencyKind::Workspace)
        .map(|d| (d.key.clone(), d))
        .collect()
}
