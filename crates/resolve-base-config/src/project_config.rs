//! `ProjectConfig`: the per-run cache of the project's import configuration.

use std::cell::{OnceCell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use super::manifest_scope::ManifestScope;
use resolve_base_aliases::AliasMap;
use resolve_base_packages::WorkspacePackages;
use ::shared_model::Language;

/// Reads the root aliases, the workspace packages, the nearest aliases of a directory, the manifest scope of a
/// directory and the C/C++ include directories on first use and keeps them, with each C/C++ include search's answer.
/// A run holds one; build a new one after the files change. Every read goes through the `ResolutionContext` passed to
/// the accessor, so one `ProjectConfig` serves one context.
#[derive(Default)]
pub struct ProjectConfig {
    pub(super) root_aliases: OnceCell<Option<AliasMap>>,
    pub(super) workspace: OnceCell<Option<WorkspacePackages>>,
    pub(super) nearest: RefCell<HashMap<String, Option<Rc<AliasMap>>>>,
    pub(super) scopes: RefCell<HashMap<String, Rc<ManifestScope>>>,
    pub(super) cpp_include_dirs: OnceCell<Vec<String>>,
    /// The file each (language, `#include` path) names in the include directories; `resolve_cpp_include_path` fills it.
    pub(crate) cpp_include_searches: RefCell<HashMap<(Language, String), Option<String>>>,
}

impl ProjectConfig {
    /// Reuse the first include search for the same language and header in this project.
    pub fn cached_include(&self, language: Language, path: &str, search: impl FnOnce() -> Option<String>) -> Option<String> {
        let key = (language, path.to_string());
        if let Some(hit) = self.cpp_include_searches.borrow().get(&key) {
            return hit.clone();
        }
        let found = search();
        self.cpp_include_searches.borrow_mut().insert(key, found.clone());
        found
    }
}
