use super::layered_store::LayeredStore;
use crate::layer_file::{
    EdgeOverride, HeldPath, LayerBelow, LayerFileWrites, NodePair, OverrideCause, ReferenceOverride,
};
use crate::{EdgeKey, LayerSearchTotals, ReferenceKey, Store, StoreError};

impl LayerFileWrites for Store {
    fn replace_held_paths(
        &self,
        paths: &[&str],
        held: &[HeldPath],
        tombstones: &[&str],
    ) -> Result<(), StoreError> {
        LayerFileWrites::replace_held_paths(layer_of(self)?, paths, held, tombstones)
    }

    fn replace_node_pairs(&self, path: &str, pairs: &[NodePair]) -> Result<usize, StoreError> {
        LayerFileWrites::replace_node_pairs(layer_of(self)?, path, pairs)
    }

    fn replace_edge_overrides(&self, overrides: &[EdgeOverride]) -> Result<(), StoreError> {
        LayerFileWrites::replace_edge_overrides(layer_of(self)?, overrides)
    }

    fn replace_reference_overrides(&self, overrides: &[ReferenceOverride]) -> Result<(), StoreError> {
        LayerFileWrites::replace_reference_overrides(layer_of(self)?, overrides)
    }

    fn drop_own_edges(&self, keys: &[EdgeKey]) -> Result<u64, StoreError> {
        LayerFileWrites::drop_own_edges(layer_of(self)?, keys)
    }

    fn retarget_own_edges(&self, moves: &[(EdgeKey, EdgeKey)]) -> Result<u64, StoreError> {
        LayerFileWrites::retarget_own_edges(layer_of(self)?, moves)
    }

    fn drop_edge_overrides(&self, hidden: &[EdgeKey]) -> Result<u64, StoreError> {
        LayerFileWrites::drop_edge_overrides(layer_of(self)?, hidden)
    }

    fn drop_reference_overrides(&self, hidden: &[ReferenceKey]) -> Result<u64, StoreError> {
        LayerFileWrites::drop_reference_overrides(layer_of(self)?, hidden)
    }

    fn retarget_edge_overrides(&self, moves: &[(EdgeKey, EdgeKey)]) -> Result<u64, StoreError> {
        LayerFileWrites::retarget_edge_overrides(layer_of(self)?, moves)
    }

    fn retarget_reference_overrides(
        &self,
        moves: &[(ReferenceKey, ReferenceKey)],
    ) -> Result<u64, StoreError> {
        LayerFileWrites::retarget_reference_overrides(layer_of(self)?, moves)
    }

    fn drop_override_causes(&self, causes: &[OverrideCause]) -> Result<u64, StoreError> {
        LayerFileWrites::drop_override_causes(layer_of(self)?, causes)
    }

    fn replace_layers_below(&self, below: &[LayerBelow]) -> Result<(), StoreError> {
        LayerFileWrites::replace_layers_below(layer_of(self)?, below)
    }

    fn write_search_totals(&self, totals: &LayerSearchTotals) -> Result<(), StoreError> {
        LayerFileWrites::write_search_totals(layer_of(self)?, totals)
    }
}

fn layer_of(store: &Store) -> Result<&LayeredStore, StoreError> {
    store.layer.as_deref().ok_or_else(|| StoreError::NotAnOverlay {
        path: store.path.clone(),
    })
}
