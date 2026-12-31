use super::{
    EdgeOverride, HeldPath, LayerBelow, LayerHides, LayerIdentity, NodePair, ReferenceOverride,
};
use crate::{LayerSearchTotals, StoreError};

pub trait LayerFileReads {
    fn layer_identity(&self) -> Result<LayerIdentity, StoreError>;
    fn layers_below_nearest_first(&self) -> Result<Vec<LayerBelow>, StoreError>;
    fn search_totals(&self) -> Result<Option<LayerSearchTotals>, StoreError>;
    fn held_paths(&self) -> Result<Vec<HeldPath>, StoreError>;
    fn tombstones(&self) -> Result<Vec<String>, StoreError>;
    fn pairs_of_layer_nodes(&self, layer_node_ids: &[&str]) -> Result<Vec<NodePair>, StoreError>;
    fn pairs_of_base_nodes(&self, base_node_ids: &[&str]) -> Result<Vec<NodePair>, StoreError>;
    fn edge_overrides(&self) -> Result<Vec<EdgeOverride>, StoreError>;
    fn reference_overrides(&self) -> Result<Vec<ReferenceOverride>, StoreError>;
    fn hides(&self) -> Result<LayerHides, StoreError>;
}
