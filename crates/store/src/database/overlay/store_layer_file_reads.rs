use super::layered_store::LayeredStore;
use crate::layer_file::{
    EdgeOverride, HeldPath, LayerBelow, LayerFileReads, LayerHides, LayerIdentity, NodePair,
    ReferenceOverride,
};
use crate::{LayerSearchTotals, Store, StoreError};

impl LayerFileReads for Store {
    fn layer_identity(&self) -> Result<LayerIdentity, StoreError> {
        LayerFileReads::layer_identity(layer_of(self)?)
    }

    fn layers_below_nearest_first(&self) -> Result<Vec<LayerBelow>, StoreError> {
        LayerFileReads::layers_below_nearest_first(layer_of(self)?)
    }

    fn search_totals(&self) -> Result<Option<LayerSearchTotals>, StoreError> {
        LayerFileReads::search_totals(layer_of(self)?)
    }

    fn held_paths(&self) -> Result<Vec<HeldPath>, StoreError> {
        LayerFileReads::held_paths(layer_of(self)?)
    }

    fn tombstones(&self) -> Result<Vec<String>, StoreError> {
        LayerFileReads::tombstones(layer_of(self)?)
    }

    fn pairs_of_layer_nodes(&self, layer_node_ids: &[&str]) -> Result<Vec<NodePair>, StoreError> {
        LayerFileReads::pairs_of_layer_nodes(layer_of(self)?, layer_node_ids)
    }

    fn pairs_of_base_nodes(&self, base_node_ids: &[&str]) -> Result<Vec<NodePair>, StoreError> {
        LayerFileReads::pairs_of_base_nodes(layer_of(self)?, base_node_ids)
    }

    fn edge_overrides(&self) -> Result<Vec<EdgeOverride>, StoreError> {
        LayerFileReads::edge_overrides(layer_of(self)?)
    }

    fn reference_overrides(&self) -> Result<Vec<ReferenceOverride>, StoreError> {
        LayerFileReads::reference_overrides(layer_of(self)?)
    }

    fn hides(&self) -> Result<LayerHides, StoreError> {
        LayerFileReads::hides(layer_of(self)?)
    }
}

fn layer_of(store: &Store) -> Result<&LayeredStore, StoreError> {
    store.layer.as_deref().ok_or_else(|| StoreError::NotAnOverlay {
        path: store.path.clone(),
    })
}
