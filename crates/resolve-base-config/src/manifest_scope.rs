//! `ManifestScope`: the package names a directory's manifests own and depend on.

use std::collections::BTreeSet;

/// The packages the `package.json` of a directory and of every enclosing one declare (fork `manifestScope`).
#[derive(Debug, Clone, Default)]
pub(super) struct ManifestScope {
    /// The packages of the repository itself: a manifest's own name, and dependencies on a workspace, file, link or
    /// portal path.
    pub own: BTreeSet<String>,
    /// The packages from outside the repository, including Deno import-map entries that name a registry or a URL.
    pub deps: BTreeSet<String>,
}
