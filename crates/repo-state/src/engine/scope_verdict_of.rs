use std::collections::HashMap;
use std::path::Path;

use super::scope_verdict::ScopeVerdict;
use ::shared::Language;
use ::source_files::{is_source_file_with, ScopeIgnore};

impl ScopeVerdict {
    pub fn of(
        files: &dyn ::shared::FileSource,
        path: &str,
        root: &Path,
        overrides: Option<&HashMap<String, Language>>,
        scope: &ScopeIgnore,
    ) -> ScopeVerdict {
        if scope.ignores(path) {
            ScopeVerdict::Ignored
        } else if !is_source_file_with(files, path, overrides, Some(root)) {
            ScopeVerdict::NotIndexable
        } else {
            ScopeVerdict::InScope
        }
    }
}
