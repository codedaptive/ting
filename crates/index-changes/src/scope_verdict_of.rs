//! Check one named path against the project scope.

use std::collections::HashMap;
use std::path::Path;

use crate::scope_verdict::ScopeVerdict;
use shared_model::Language;
use source_api::SourceLanguage;

impl ScopeVerdict {
    /// The verdict on root-relative `path`: `Ignored` when `scope` ignores it, else `NotIndexable` when discovery
    /// would not keep it by its name (`is_source_file` with the project's extension `overrides`), else `InScope`.
    pub fn of(
        sources: &dyn SourceLanguage,
        path: &str,
        root: &Path,
        overrides: Option<&HashMap<String, Language>>,
        ignored: impl FnOnce(&str) -> bool,
    ) -> ScopeVerdict {
        if ignored(path) {
            ScopeVerdict::Ignored
        } else if !sources.is_source_file(root, path, overrides) {
            ScopeVerdict::NotIndexable
        } else {
            ScopeVerdict::InScope
        }
    }
}
