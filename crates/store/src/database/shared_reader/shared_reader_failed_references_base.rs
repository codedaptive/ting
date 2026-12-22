use ::shared::UnresolvedReference;
use crate::database::base::store_error::StoreError;
use crate::database::overlay::failed_references_base::FailedReferencesBase;
use crate::database::overlay::retryable_candidate::RetryableCandidate;
use super::shared_reader::SharedReader;

impl FailedReferencesBase for SharedReader {
    fn failed_references_unpaired(&self) -> Result<Vec<UnresolvedReference>, StoreError> {
        self.pick().failed_references_unpaired()
    }

    fn failed_references_in_files_unpaired(&self, files: &[String]) -> Result<Vec<UnresolvedReference>, StoreError> {
        self.pick().failed_references_in_files_unpaired(files)
    }

    fn failed_references_by_tail_unpaired(&self, tails: &[&str]) -> Result<Vec<UnresolvedReference>, StoreError> {
        self.pick().failed_references_by_tail_unpaired(tails)
    }

    fn failed_references_by_full_name_unpaired(&self, names: &[&str]) -> Result<Vec<UnresolvedReference>, StoreError> {
        self.pick().failed_references_by_full_name_unpaired(names)
    }

    fn failed_retryable_candidates(&self, names: &[&str]) -> Result<Vec<RetryableCandidate>, StoreError> {
        self.pick().failed_retryable_candidates(names)
    }
}
