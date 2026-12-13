//! `PathDeps`: the path dependencies a walk of the project finds.

use std::collections::BTreeMap;

/// What `collect_path_deps` finds: ohpm `file:` dependencies (name to target directory) and npm path dependencies by
/// the directory of the manifest that declares them (`""` is the root).
#[derive(Debug, Default)]
pub(super) struct PathDeps {
    pub ohpm: BTreeMap<String, String>,
    pub npm: BTreeMap<String, BTreeMap<String, String>>,
}
