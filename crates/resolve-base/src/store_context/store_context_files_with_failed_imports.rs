use super::{ContextReads, StoreContext};
use ::shared::{EdgeKind, ReferenceKind};
use ::store::ReferenceReads;
use std::collections::BTreeSet;

impl<S: ContextReads> StoreContext<'_, S> {
    pub(super) fn stored_files_with_failed_imports(&self, tails: &[&str]) -> Vec<String> {
        let references = self.read("files_with_failed_imports", || {
            self.keep(ReferenceReads::failed_references_named(self.store, tails))
        });
        let mut files = BTreeSet::new();
        for (reference, node) in references {
            if reference.reference_kind != ReferenceKind::Edge(EdgeKind::Imports) {
                continue;
            }
            files.insert(reference.file_path.unwrap_or(node.file_path));
        }
        files.into_iter().collect()
    }
}
