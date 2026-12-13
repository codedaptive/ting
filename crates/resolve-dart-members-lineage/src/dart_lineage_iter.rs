//! `DartLineage::iter`.

use crate::dart_lineage::DartLineage;

impl DartLineage {
    /// Each type with its supertype distance, in the order the walk found them.
    pub fn iter(&self) -> impl Iterator<Item = (&str, u32)> {
        self.entries.iter().map(|(name, depth)| (name.as_str(), *depth))
    }
}
