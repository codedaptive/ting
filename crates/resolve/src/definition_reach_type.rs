use std::collections::BTreeSet;

use ::shared::Language;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DefinitionReach {
    pub target_names: BTreeSet<String>,
    pub parked_keys: BTreeSet<String>,
    pub unknown: BTreeSet<Language>,
}
