use std::collections::BTreeSet;

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct AmbientReach {
    pub target_names: BTreeSet<String>,
    pub parked_keys: BTreeSet<String>,
    pub unknown: BTreeSet<::shared::Language>,
}
