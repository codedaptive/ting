//! `ReExports`: the project's `@_exported import`s.

use std::collections::{BTreeMap, BTreeSet};

/// The project's `@_exported import`s, by the module that declares them: `by_identity` maps a module's
/// `swift_module_identity` to the module names its files re-export, and `by_name` a module's c99name to the identities
/// of the modules of that name that re-export anything (two packages may each have a `Core` target).
#[derive(Debug, Default)]
pub struct ReExports {
    pub by_identity: BTreeMap<String, BTreeSet<String>>,
    pub by_name: BTreeMap<String, BTreeSet<String>>,
}
