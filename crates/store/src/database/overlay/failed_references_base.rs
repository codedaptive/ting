use ::shared::UnresolvedReference;

use super::retryable_candidate::RetryableCandidate;
use crate::database::base::store_error::StoreError;

pub trait FailedReferencesBase {
    fn failed_references_unpaired(&self) -> Result<Vec<UnresolvedReference>, StoreError>;

    fn failed_references_in_files_unpaired(&self, files: &[String]) -> Result<Vec<UnresolvedReference>, StoreError>;

    fn failed_references_by_tail_unpaired(&self, tails: &[&str]) -> Result<Vec<UnresolvedReference>, StoreError>;

    fn failed_references_by_full_name_unpaired(&self, names: &[&str]) -> Result<Vec<UnresolvedReference>, StoreError>;

    fn failed_retryable_candidates(&self, names: &[&str]) -> Result<Vec<RetryableCandidate>, StoreError>;
}
