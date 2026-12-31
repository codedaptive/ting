use ::shared::{ReferenceKind, UnresolvedReference};

use super::base_references_from_nodes::BaseReferencesFromNodes;

use super::failed_references_base::FailedReferencesBase;
use super::retryable_candidate::RetryableCandidate;
use super::layer_depth::LayerDepth;
use super::layer_pending_references::LayerPendingReferences;
use super::overlay_base::OverlayBase;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;

/// A full index sits at depth 0: its row ids are its own SQLite row ids, unchanged.
impl LayerDepth for Store {
    fn layer_depth(&self) -> u32 {
        0
    }
}

impl FailedReferencesBase for Store {
    fn failed_references_in_files_unpaired(&self, files: &[String]) -> Result<Vec<UnresolvedReference>, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return layer.layered_failed_references_in_files_unpaired(files);
        }
        self.failed_references_in_files(files)
    }

    fn failed_references_unpaired(&self) -> Result<Vec<UnresolvedReference>, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return layer.layered_failed_references_unpaired();
        }
        self.failed_references()
    }

    fn failed_references_by_tail_unpaired(&self, tails: &[&str]) -> Result<Vec<UnresolvedReference>, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return layer.layered_failed_references_by_tail_unpaired(tails);
        }
        self.failed_references_by_tail(tails)
    }

    fn failed_references_by_full_name_unpaired(&self, names: &[&str]) -> Result<Vec<UnresolvedReference>, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return layer.layered_failed_references_by_full_name_unpaired(names);
        }
        self.failed_references_by_full_name(names)
    }

    fn failed_retryable_candidates(&self, names: &[&str]) -> Result<Vec<RetryableCandidate>, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return layer.layered_failed_retryable_candidates(names);
        }
        Store::failed_retryable_candidates(self, names)
    }
}

impl LayerPendingReferences for Store {
    fn layer_pending_references(&self) -> Result<Vec<usize>, StoreError> {
        self.pending_references_by_layer()
    }
}

impl BaseReferencesFromNodes for Store {
    fn references_from_nodes_base(
        &self,
        ids: &[&str],
        kinds: &[ReferenceKind],
    ) -> Result<Vec<UnresolvedReference>, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return layer.references_from_nodes_base(ids, kinds);
        }
        self.references_from_nodes(ids, kinds)
    }
}

impl OverlayBase for Store {}
