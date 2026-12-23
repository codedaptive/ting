use super::{ContextReads, StoreContext};
use ::shared::EdgeKind;
use ::shared::ReferenceKind;

const SUPERTYPE_REFERENCES: [ReferenceKind; 2] = [
    ReferenceKind::Edge(EdgeKind::Extends),
    ReferenceKind::Edge(EdgeKind::Implements),
];

impl<S: ContextReads> StoreContext<'_, S> {
    pub(super) fn stored_supertype_names(&self, node_id: &str) -> Vec<String> {
        self.memoized("get_unresolved_supertype_names", node_id, |m| &mut m.supertype_names, || {
            let rows = self.read("references_from", || {
                self.store.references_from(node_id, &SUPERTYPE_REFERENCES)
            })?;
            let mut names: Vec<String> = rows.into_iter().map(|r| r.reference_name).collect();
            names.sort();
            names.dedup();
            Ok(names)
        })
    }
}
