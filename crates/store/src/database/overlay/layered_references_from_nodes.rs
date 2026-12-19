use ::shared::{ReferenceKind, UnresolvedReference};

use super::encode::encode;
use super::layered_store::LayeredStore;
use crate::database::base::store_error::StoreError;

impl LayeredStore {
    pub(super) fn layered_references_from_nodes(
        &self,
        ids: &[&str],
        kinds: &[ReferenceKind],
    ) -> Result<Vec<UnresolvedReference>, StoreError> {
        let shadow = self.shadowed_reads()?;
        let mut references = self.base.references_from_nodes_base(ids, kinds)?;
        references.retain(|row| !shadow.hides_reference(row));
        for mut row in self.overlay.references_from_nodes(ids, kinds)? {
            row.row_id = row.row_id.map(|id| shadow.in_place.get(&id).copied().unwrap_or_else(|| encode(self.depth, id)));
            references.push(row);
        }
        references.sort_by(|a, b| {
            (&a.from_node_id, &a.reference_name, a.row_id).cmp(&(&b.from_node_id, &b.reference_name, b.row_id))
        });
        Ok(references)
    }
}
