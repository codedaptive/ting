//! `ManifestDependency`: one dependency a Cargo manifest names.

use super::dependency_kind::DependencyKind;

/// A dependency as a manifest writes it (the fork's `RustManifestDependency`).
#[derive(Debug, Clone, PartialEq)]
pub struct ManifestDependency {
    /// The name code writes for it (`futures_util`): the key with `-` as `_`.
    pub key: String,
    /// The package it is: its key, unless `package = "…"` renames it (also with `-` as `_`).
    pub pkg: String,
    /// True when the manifest writes `package = "…"` for it; code then names it by its key.
    pub renamed: bool,
    /// Its `path = "…"`, from the manifest's directory, with `/`.
    pub path: Option<String>,
    /// `workspace = true`: the workspace's `[workspace.dependencies]` declares it.
    pub workspace: bool,
    pub kind: DependencyKind,
}
