//! `StoreContext::cobol_module`: `has_cobol_module`'s answer from the file records and the module nodes.

use super::StoreContext;
use ::shared_model::Language;
use ::shared_model::NodeKind;

impl StoreContext<'_> {
    /// Whether a COBOL module is indexed, read from the file records first (`all_files`, read afresh): with no
    /// COBOL file it answers false and reads no node; otherwise it reads the module nodes (`nodes_by_kind`). Counted
    /// as `has_cobol_module`. Not memoized: the CICS framework asks it once each time a resolver on this context
    /// detects its frameworks.
    pub(super) fn cobol_module(&self) -> bool {
        self.method("has_cobol_module", || {
            let files = self.errors.keep(self.read("all_files", || self.store.all_files()));
            if !files.iter().any(|f| f.language == Language::Cobol) {
                return false;
            }
            let modules = self.errors.keep(self.read("nodes_by_kind", || self.store.nodes_by_kind(NodeKind::Module)));
            modules.iter().any(|n| n.language == Language::Cobol)
        })
    }
}
