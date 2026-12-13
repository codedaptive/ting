use crate::ShadowedReads;
use crate::Stack;
use shared::UnresolvedReference;
use std::collections::BTreeSet;
use std::collections::HashSet;
use std::sync::Arc;
use store_kit::StoreError;
use store_graph_adapter::native::OverlayBase;
use store_types::EdgeKey;
use store_types::ReferenceKey;

/// The keys of the base's edges out of any of `sources` (every kind) that `shadow` does not hide: the edges a merged
/// read shows from the base. A key's source is its edge's, so the keys a write names are all among the edges out of
/// those keys' sources; one base read answers them all.
pub fn visible_base_edge_keys<'a>(
    base: &dyn OverlayBase,
    shadow: &ShadowedReads,
    sources: impl IntoIterator<Item = &'a str>,
) -> Result<HashSet<EdgeKey>, StoreError> {
    let sources: Vec<&str> = sources.into_iter().collect::<BTreeSet<_>>().into_iter().collect();
    if sources.is_empty() {
        return Ok(HashSet::new());
    }
    Ok(base.edges_out_of(&sources, &[])?.iter().filter(|edge| !shadow.hides_edge(edge)).map(EdgeKey::from).collect())
}

/// The base's references with `key`'s columns that `shadow` does not hide, in the base's `references_from` order:
/// every identical duplicate of the key, or none.
pub fn visible_base_references(
    base: &dyn OverlayBase,
    shadow: &ShadowedReads,
    key: &ReferenceKey,
) -> Result<Vec<UnresolvedReference>, StoreError> {
    Ok(base
        .references_from(&key.from_node_id, &[key.reference_kind])?
        .into_iter()
        .filter(|reference| ReferenceKey::from(reference) == *key && !shadow.hides_reference(reference))
        .collect())
}

impl Stack {
    /// The `ShadowedReads` a write decides by: the cached set while the pin is current (`shadowed_reads`), and one
    /// built afresh when it is stale (`unpinned_shadow`), since writes never check the pin. A reader is refused first
    /// (`StoreError::ReadOnly`), before any base read, so a write on `LayeredStore::open_reader` is `ReadOnly` whatever
    /// the base answers. A base that is itself a stale overlay still refuses the base reads the set needs.
    pub fn write_shadow(&self) -> Result<Arc<ShadowedReads>, StoreError> {
        store_handle::database(&self.overlay).require_writer()?;
        match self.shadowed_reads() {
            Err(StoreError::StaleLayer { .. }) => Ok(Arc::new(self.unpinned_shadow()?)),
            current => current,
        }
    }
}
