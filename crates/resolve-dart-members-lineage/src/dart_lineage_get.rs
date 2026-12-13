//! `DartLineage::get`.

use crate::dart_lineage::DartLineage;

impl DartLineage {
    /// The supertype distance of `name`, `None` when the lineage does not hold it. A linear scan: a lineage holds at
    /// most 40 types.
    pub fn get(&self, name: &str) -> Option<&u32> {
        self.entries.iter().find(|(n, _)| n == name).map(|(_, depth)| depth)
    }
}
