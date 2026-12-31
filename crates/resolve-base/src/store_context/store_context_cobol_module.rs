use super::{ContextReads, StoreContext};
use ::shared::Language;
use ::shared::NodeKind;

impl<S: ContextReads> StoreContext<'_, S> {
    pub(super) fn cobol_module(&self) -> bool {
        self.method("has_cobol_module", || {
            let counts = self.keep(self.read("file_language_counts", || self.store.file_language_counts()));
            if !counts.into_iter().any(|(language, count)| language == Language::Cobol && count > 0) {
                return false;
            }
            let modules = self.keep(self.read("nodes_by_kind", || self.store.nodes_by_kind(NodeKind::Module)));
            modules.iter().any(|n| n.language == Language::Cobol)
        })
    }
}
