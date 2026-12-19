//! `FailedReferencesBase`: a sealed supertrait of `OverlayBase` (public, in a module visible only inside `database`),
//! so a `LayeredStore` can read its base's failed references by tail or by full name, unpaired, whatever the base is.
//! Code outside the crate cannot name it, as `LayerStamps`.

use ::shared::UnresolvedReference;

use super::retryable_candidate::RetryableCandidate;
use crate::database::base::store_error::StoreError;

/// A layer's failed references, as its merged view holds them (layered row ids), before any pairing with a node: the
/// layer above pairs them on its own merged view, where a from-node may exist that this layer lacks.
pub trait FailedReferencesBase {
    /// The failed references whose name tail is one of `tails`, not paired with any node and not filtered by whether
    /// their from-node exists. Order is not part of the contract.
    fn failed_references_by_tail_unpaired(&self, tails: &[&str]) -> Result<Vec<UnresolvedReference>, StoreError>;

    /// The failed references whose `reference_name` is one of `names` (any kind), not paired with any node and not
    /// filtered by whether their from-node exists. Order is not part of the contract.
    fn failed_references_by_full_name_unpaired(&self, names: &[&str]) -> Result<Vec<UnresolvedReference>, StoreError>;

    fn failed_retryable_candidates(&self, names: &[&str]) -> Result<Vec<RetryableCandidate>, StoreError>;
}
