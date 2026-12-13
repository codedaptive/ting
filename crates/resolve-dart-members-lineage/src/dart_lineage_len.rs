//! `DartLineage::len`.

use crate::dart_lineage::DartLineage;

impl DartLineage {
    /// How many types the lineage holds, the type itself included.
    pub fn len(&self) -> usize {
        self.entries.len()
    }
}
