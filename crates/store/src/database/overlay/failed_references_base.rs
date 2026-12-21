//! `FailedReferencesBase`: a sealed supertrait of `OverlayBase` (public, in a module visible only inside `database`),
//! so a `LayeredStore` can read its base's failed references by tail or by full name, unpaired, whatever the base is.
//! Code outside the crate cannot name it, as `LayerStamps`.

use ::shared::UnresolvedReference;

use super::retryable_candidate::RetryableCandidate;
use crate::database::base::store_error::StoreError;

pub trait FailedReferencesBase {
    fn failed_references_in_files_unpaired(&self, files: &[String]) -> Result<Vec<UnresolvedReference>, StoreError>;

    fn failed_references_by_tail_unpaired(&self, tails: &[&str]) -> Result<Vec<UnresolvedReference>, StoreError>;

    fn failed_references_by_full_name_unpaired(&self, names: &[&str]) -> Result<Vec<UnresolvedReference>, StoreError>;

    fn failed_retryable_candidates(&self, names: &[&str]) -> Result<Vec<RetryableCandidate>, StoreError>;
}
