use super::{EdgeOverride, HeldPath, LayerBelow, NodePair, OverrideCause, ReferenceOverride};
use crate::{EdgeKey, LayerSearchTotals, ReferenceKey, StoreError};

pub trait LayerFileWrites {
    fn replace_held_paths(
        &self,
        paths: &[&str],
        held: &[HeldPath],
        tombstones: &[&str],
    ) -> Result<(), StoreError>;
    fn replace_node_pairs(&self, path: &str, pairs: &[NodePair]) -> Result<usize, StoreError>;
    fn replace_edge_overrides(&self, overrides: &[EdgeOverride]) -> Result<(), StoreError>;
    fn replace_reference_overrides(&self, overrides: &[ReferenceOverride]) -> Result<(), StoreError>;
    fn drop_own_edges(&self, keys: &[EdgeKey]) -> Result<u64, StoreError>;
    fn retarget_own_edges(&self, moves: &[(EdgeKey, EdgeKey)]) -> Result<u64, StoreError>;
    fn drop_edge_overrides(&self, hidden: &[EdgeKey]) -> Result<u64, StoreError>;
    fn drop_reference_overrides(&self, hidden: &[ReferenceKey]) -> Result<u64, StoreError>;
    fn retarget_edge_overrides(&self, moves: &[(EdgeKey, EdgeKey)]) -> Result<u64, StoreError>;
    fn retarget_reference_overrides(
        &self,
        moves: &[(ReferenceKey, ReferenceKey)],
    ) -> Result<u64, StoreError>;
    fn drop_override_causes(&self, causes: &[OverrideCause]) -> Result<u64, StoreError>;
    fn replace_layers_below(&self, below: &[LayerBelow]) -> Result<(), StoreError>;
    fn write_search_totals(&self, totals: &LayerSearchTotals) -> Result<(), StoreError>;
}
