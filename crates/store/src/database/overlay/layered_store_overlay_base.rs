use ::shared::{ReferenceKind, UnresolvedReference};

use super::base_references_from_nodes::BaseReferencesFromNodes;

use super::failed_references_base::FailedReferencesBase;
use super::retryable_candidate::RetryableCandidate;
use super::layer_depth::LayerDepth;
use super::layer_pending_references::LayerPendingReferences;
use super::layered_store::LayeredStore;
use super::overlay_base::OverlayBase;
use crate::database::base::store_error::StoreError;

/// An overlay sits one deeper than its base. As a base it answers its merged view through `IndexRead`, so the
/// layer above filters that view with its own shadow, its vocabulary union through `SegmentVocabReads`, its
/// sync reads' merged view through `SyncReads`, its merged top-level signature nodes through
/// `TopLevelSignatureNodes`, and its merged failed references by tail or full name, unpaired, through
/// `FailedReferencesBase`, which the layer above pairs on its own merged view.
impl LayerDepth for LayeredStore {
    fn layer_depth(&self) -> u32 {
        self.depth
    }
}

impl FailedReferencesBase for LayeredStore {
    fn failed_references_in_files_unpaired(&self, files: &[String]) -> Result<Vec<UnresolvedReference>, StoreError> {
        self.layered_failed_references_in_files_unpaired(files)
    }

    fn failed_references_unpaired(&self) -> Result<Vec<UnresolvedReference>, StoreError> {
        self.layered_failed_references_unpaired()
    }

    fn failed_references_by_tail_unpaired(&self, tails: &[&str]) -> Result<Vec<UnresolvedReference>, StoreError> {
        self.layered_failed_references_by_tail_unpaired(tails)
    }

    fn failed_references_by_full_name_unpaired(&self, names: &[&str]) -> Result<Vec<UnresolvedReference>, StoreError> {
        self.layered_failed_references_by_full_name_unpaired(names)
    }

    fn failed_retryable_candidates(&self, names: &[&str]) -> Result<Vec<RetryableCandidate>, StoreError> {
        self.layered_failed_retryable_candidates(names)
    }
}

impl LayerPendingReferences for LayeredStore {
    fn layer_pending_references(&self) -> Result<Vec<usize>, StoreError> {
        let mut counts = self.overlay.pending_references_by_layer()?;
        counts.extend(self.base.layer_pending_references()?);
        Ok(counts)
    }
}

impl BaseReferencesFromNodes for LayeredStore {
    fn references_from_nodes_base(
        &self,
        ids: &[&str],
        kinds: &[ReferenceKind],
    ) -> Result<Vec<UnresolvedReference>, StoreError> {
        self.layered_references_from_nodes(ids, kinds)
    }
}

impl OverlayBase for LayeredStore {}
