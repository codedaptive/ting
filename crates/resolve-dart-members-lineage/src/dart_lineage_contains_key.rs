//! `DartLineage::contains_key`.

use crate::dart_lineage::DartLineage;

impl DartLineage {
    /// Whether the lineage holds `name`.
    pub fn contains_key(&self, name: &str) -> bool {
        self.get(name).is_some()
    }
}
