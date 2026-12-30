use super::base_references_from_nodes::BaseReferencesFromNodes;
use super::content_chain::ContentChain;
use super::counts_at::CountsAt;
use super::failed_parse_count_at::FailedParseCountAt;
use super::failed_references_base::FailedReferencesBase;
use super::latest_indexed_outside::LatestIndexedOutside;
use super::layer_branches::LayerBranches;
use super::layer_depth::LayerDepth;
use super::layer_identities::LayerIdentities;
use super::layer_pending_references::LayerPendingReferences;
use super::layer_stamps::LayerStamps;
use super::layered_row_ids::LayeredRowIds;
use super::top_level_signature_nodes::TopLevelSignatureNodes;
use crate::database::layered::{
    IndexRead, QualifiedNamePrefixReads, SegmentVocabReads, SyncReads, TopLevelSignatureReads,
};

pub trait OverlayBase:
    IndexRead
    + QualifiedNamePrefixReads
    + SegmentVocabReads
    + SyncReads
    + TopLevelSignatureReads
    + Send
    + Sync
    + LatestIndexedOutside
    + LayerDepth
    + LayeredRowIds
    + LayerPendingReferences
    + ContentChain
    + LayerIdentities
    + LayerStamps
    + LayerBranches
    + TopLevelSignatureNodes
    + CountsAt
    + FailedParseCountAt
    + FailedReferencesBase
    + BaseReferencesFromNodes
{
}
