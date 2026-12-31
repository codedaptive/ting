use std::cell::RefCell;
use store::layer_file::{
    EdgeOverride, HeldPath, LayerBelow, LayerFileReads, LayerFileWrites, LayerHides, LayerIdentity,
    NodePair, OverrideCause, ReferenceOverride,
};
use store::{EdgeKey, LayerSearchTotals, ReferenceKey, StoreError};

#[derive(Debug, PartialEq)]
pub(super) enum LayerWrite {
    Begin,
    Paths(Vec<String>, Vec<HeldPath>, Vec<String>),
    Pairs(String, Vec<NodePair>),
    Edges(Vec<EdgeOverride>),
    References(Vec<ReferenceOverride>),
    DropOwn(Vec<EdgeKey>),
    MoveOwn(Vec<(EdgeKey, EdgeKey)>),
    DropHidden(Vec<EdgeKey>),
    DropReferences(Vec<ReferenceKey>),
    MoveHidden(Vec<(EdgeKey, EdgeKey)>),
    MoveReferences(Vec<(ReferenceKey, ReferenceKey)>),
    Causes(Vec<OverrideCause>),
    Below(Vec<LayerBelow>),
    Totals(LayerSearchTotals),
}

pub(super) struct LayerFileStandIn {
    pub identity: LayerIdentity,
    pub below: Vec<LayerBelow>,
    pub held: Vec<HeldPath>,
    pub hides: LayerHides,
    pub edges: Vec<EdgeOverride>,
    pub references: Vec<ReferenceOverride>,
    pub log: RefCell<Vec<LayerWrite>>,
}

impl LayerFileReads for LayerFileStandIn {
    fn layer_identity(&self) -> Result<LayerIdentity, StoreError> {
        Ok(self.identity.clone())
    }

    fn layers_below_nearest_first(&self) -> Result<Vec<LayerBelow>, StoreError> {
        Ok(self.below.clone())
    }

    fn search_totals(&self) -> Result<Option<LayerSearchTotals>, StoreError> {
        Ok(None)
    }

    fn held_paths(&self) -> Result<Vec<HeldPath>, StoreError> {
        Ok(self.held.clone())
    }

    fn tombstones(&self) -> Result<Vec<String>, StoreError> {
        Ok(self.hides.tombstones.clone())
    }

    fn pairs_of_layer_nodes(&self, ids: &[&str]) -> Result<Vec<NodePair>, StoreError> {
        Ok(self.hides.pairs.iter().filter(|pair| ids.contains(&pair.layer_node_id.as_str()))
            .cloned().collect())
    }

    fn pairs_of_base_nodes(&self, ids: &[&str]) -> Result<Vec<NodePair>, StoreError> {
        Ok(self.hides.pairs.iter().filter(|pair| ids.contains(&pair.base_node_id.as_str()))
            .cloned().collect())
    }

    fn edge_overrides(&self) -> Result<Vec<EdgeOverride>, StoreError> {
        Ok(self.edges.clone())
    }

    fn reference_overrides(&self) -> Result<Vec<ReferenceOverride>, StoreError> {
        Ok(self.references.clone())
    }

    fn hides(&self) -> Result<LayerHides, StoreError> {
        Ok(self.hides.clone())
    }
}

impl LayerFileWrites for LayerFileStandIn {
    fn replace_held_paths(
        &self,
        paths: &[&str],
        held: &[HeldPath],
        tombstones: &[&str],
    ) -> Result<(), StoreError> {
        self.log.borrow_mut().push(LayerWrite::Paths(
            paths.iter().map(|path| path.to_string()).collect(), held.to_vec(),
            tombstones.iter().map(|path| path.to_string()).collect(),
        ));
        Ok(())
    }

    fn replace_node_pairs(&self, path: &str, pairs: &[NodePair]) -> Result<usize, StoreError> {
        self.log.borrow_mut().push(LayerWrite::Pairs(path.into(), pairs.to_vec()));
        Ok(pairs.len())
    }

    fn replace_edge_overrides(&self, overrides: &[EdgeOverride]) -> Result<(), StoreError> {
        self.log.borrow_mut().push(LayerWrite::Edges(overrides.to_vec()));
        Ok(())
    }

    fn replace_reference_overrides(&self, overrides: &[ReferenceOverride]) -> Result<(), StoreError> {
        self.log.borrow_mut().push(LayerWrite::References(overrides.to_vec()));
        Ok(())
    }

    fn drop_own_edges(&self, keys: &[EdgeKey]) -> Result<u64, StoreError> {
        self.log.borrow_mut().push(LayerWrite::DropOwn(keys.to_vec()));
        Ok(u64::try_from(keys.len()).unwrap())
    }

    fn retarget_own_edges(&self, moves: &[(EdgeKey, EdgeKey)]) -> Result<u64, StoreError> {
        self.log.borrow_mut().push(LayerWrite::MoveOwn(moves.to_vec()));
        Ok(u64::try_from(moves.len()).unwrap())
    }

    fn drop_edge_overrides(&self, hidden: &[EdgeKey]) -> Result<u64, StoreError> {
        self.log.borrow_mut().push(LayerWrite::DropHidden(hidden.to_vec()));
        Ok(u64::try_from(hidden.len()).unwrap())
    }

    fn drop_reference_overrides(&self, hidden: &[ReferenceKey]) -> Result<u64, StoreError> {
        self.log.borrow_mut().push(LayerWrite::DropReferences(hidden.to_vec()));
        Ok(u64::try_from(hidden.len()).unwrap())
    }

    fn retarget_edge_overrides(&self, moves: &[(EdgeKey, EdgeKey)]) -> Result<u64, StoreError> {
        self.log.borrow_mut().push(LayerWrite::MoveHidden(moves.to_vec()));
        Ok(u64::try_from(moves.len()).unwrap())
    }

    fn retarget_reference_overrides(&self, moves: &[(ReferenceKey, ReferenceKey)]) -> Result<u64, StoreError> {
        self.log.borrow_mut().push(LayerWrite::MoveReferences(moves.to_vec()));
        Ok(u64::try_from(moves.len()).unwrap())
    }

    fn drop_override_causes(&self, causes: &[OverrideCause]) -> Result<u64, StoreError> {
        self.log.borrow_mut().push(LayerWrite::Causes(causes.to_vec()));
        Ok(u64::try_from(causes.len()).unwrap())
    }

    fn replace_layers_below(&self, below: &[LayerBelow]) -> Result<(), StoreError> {
        self.log.borrow_mut().push(LayerWrite::Below(below.to_vec()));
        Ok(())
    }

    fn write_search_totals(&self, totals: &LayerSearchTotals) -> Result<(), StoreError> {
        self.log.borrow_mut().push(LayerWrite::Totals(*totals));
        Ok(())
    }
}
