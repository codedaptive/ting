//! `FactsCache`: the per-call answers of a `SuspectFacts` (the fork's `definitionsCache` and `importsCache`).

use super::{CargoMember, SuspectFacts};
use std::collections::HashMap;

/// One ranking's view of the facts: the workspace members read once, and each definitions count and import list
/// asked at most once per key, as the fork's prepared statements behind their caches are.
pub(crate) struct FactsCache<'a> {
    pub(crate) facts: &'a dyn SuspectFacts,
    pub(crate) members: Vec<CargoMember>,
    /// Keyed by (language, name).
    pub(crate) definitions_by_key: HashMap<(String, String), usize>,
    pub(crate) imports_by_file: HashMap<String, Vec<String>>,
}

impl FactsCache<'_> {
    /// Function and method nodes named `name` in `language` (fork `definitionsOf`).
    pub(crate) fn definitions(&mut self, name: &str, language: &str) -> usize {
        let facts = self.facts;
        *self
            .definitions_by_key
            .entry((language.to_string(), name.to_string()))
            .or_insert_with(|| facts.definitions(name, language))
    }
}

impl FactsCache<'_> {
    /// The names of the `import` nodes in `file` (fork `importsOf`).
    pub(crate) fn imports(&mut self, file: &str) -> &[String] {
        let facts = self.facts;
        self.imports_by_file.entry(file.to_string()).or_insert_with(|| facts.imports(file))
    }
}
