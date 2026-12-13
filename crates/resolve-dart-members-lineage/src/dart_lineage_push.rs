//! `DartLineage::push`.

use crate::dart_lineage::DartLineage;

impl DartLineage {
    /// Record `name` at `depth`, after the types found before it. The walk records a type once, the first time it
    /// reaches it (`contains_key` first), so a type keeps its shortest distance.
    pub fn push(&mut self, name: String, depth: u32) {
        self.entries.push((name, depth));
    }
}
