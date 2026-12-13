use crate::LayeredStore;
use shared::ReferenceKind;
use shared::UnresolvedReference;
use store_kit::StoreError;
use store_shadow::encode;
use store_graph_adapter::native::FailedReferencesBase;

impl LayeredStore {
    /// The base's failed references with a full name in `names` that the overlay does not hide (row ids unchanged),
    /// and the overlay's, by full name and whether or not their from-node is in the overlay (a base reference parked
    /// through the layer is written into the overlay), with layered row ids as `references_from` maps them. Nothing
    /// is paired with a node; unordered.
    pub(crate) fn layered_failed_references_by_full_name_unpaired(
        &self,
        names: &[&str],
    ) -> Result<Vec<UnresolvedReference>, StoreError> {
        let shadow = self.stack.shadowed_reads()?;
        let mut references: Vec<UnresolvedReference> = self
            .stack
            .base
            .failed_references_by_full_name_unpaired(names)?
            .into_iter()
            .filter(|reference| !shadow.hides_reference(reference))
            .collect();
        references.extend(self.stack.overlay.failed_references_by_full_name_unpaired(names)?.into_iter().map(
            |mut reference| {
                reference.row_id = reference
                    .row_id
                    .map(|id| shadow.in_place.get(&id).copied().unwrap_or_else(|| encode(self.stack.depth, id)));
                reference
            },
        ));
        Ok(references)
    }

    /// The base's failed references named by `tails` that the overlay does not hide (row ids unchanged), and the
    /// overlay's, by tail and whether or not their from-node is in the overlay (a base reference parked through the
    /// layer is written into the overlay), with layered row ids as `references_from` maps them. Nothing is paired with
    /// a node; unordered.
    pub(crate) fn layered_failed_references_by_tail_unpaired(
        &self,
        tails: &[&str],
    ) -> Result<Vec<UnresolvedReference>, StoreError> {
        let shadow = self.stack.shadowed_reads()?;
        let mut references: Vec<UnresolvedReference> = self
            .stack
            .base
            .failed_references_by_tail_unpaired(tails)?
            .into_iter()
            .filter(|reference| !shadow.hides_reference(reference))
            .collect();
        references.extend(self.stack.overlay.failed_references_by_tail_unpaired(tails)?.into_iter().map(
            |mut reference| {
                reference.row_id = reference
                    .row_id
                    .map(|id| shadow.in_place.get(&id).copied().unwrap_or_else(|| encode(self.stack.depth, id)));
                reference
            },
        ));
        Ok(references)
    }

    /// The base's failed references of `kinds` held by `ids` that the overlay does not hide (row ids unchanged), and
    /// the overlay's, with layered row ids as `references_from` maps them; ordered as
    /// `Store::failed_references_from_nodes`, by from-node id, then row id. No ids or no kinds give no rows.
    pub(crate) fn layered_failed_references_from_nodes(
        &self,
        ids: &[&str],
        kinds: &[ReferenceKind],
    ) -> Result<Vec<UnresolvedReference>, StoreError> {
        let shadow = self.stack.shadowed_reads()?;
        let mut references: Vec<_> = self
            .stack
            .base
            .failed_references_from_nodes(ids, kinds)?
            .into_iter()
            .filter(|reference| !shadow.hides_reference(reference))
            .collect();
        references.extend(self.stack.overlay.failed_references_from_nodes(ids, kinds)?.into_iter().map(
            |mut reference| {
                reference.row_id = reference
                    .row_id
                    .map(|id| shadow.in_place.get(&id).copied().unwrap_or_else(|| encode(self.stack.depth, id)));
                reference
            },
        ));
        references.sort_by(|a, b| (&a.from_node_id, a.row_id).cmp(&(&b.from_node_id, b.row_id)));
        Ok(references)
    }
}
