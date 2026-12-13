//! Check one named path against the project scope.

use std::collections::HashMap;
use std::path::Path;

use crate::scope_verdict::ScopeVerdict;
use ::shared::Language;
use ::source_files::is_source_file;
use ::source_model::ScopeIgnore;

impl ScopeVerdict {
    /// The verdict on root-relative `path`: `Ignored` when `scope` ignores it, else `NotIndexable` when discovery
    /// would not keep it by its name (`is_source_file` with the project's extension `overrides`), else `InScope`.
    pub fn of(
        path: &str,
        root: &Path,
        overrides: Option<&HashMap<String, Language>>,
        scope: &ScopeIgnore,
    ) -> ScopeVerdict {
        if scope.ignores(path) {
            ScopeVerdict::Ignored
        } else if !is_source_file(path, overrides, Some(root)) {
            ScopeVerdict::NotIndexable
        } else {
            ScopeVerdict::InScope
        }
    }
}
