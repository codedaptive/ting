//! `FactsCache::new`: a fresh cache over one `SuspectFacts`.

use super::{cargo_members, FactsCache, SuspectFacts};
use std::collections::HashMap;

impl<'a> FactsCache<'a> {
    /// Reads the Cargo crate map once (the fork's `cargoMembers(projectRoot)` at the start of a ranking).
    pub(crate) fn new(facts: &'a dyn SuspectFacts) -> Self {
        FactsCache {
            facts,
            members: cargo_members(&facts.cargo_crate_map()),
            definitions_by_key: HashMap::new(),
            imports_by_file: HashMap::new(),
        }
    }
}
