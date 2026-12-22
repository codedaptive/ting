use super::encode::encode;
use super::layered_store::LayeredStore;
use super::retryable_candidate::RetryableCandidate;
use crate::database::base::store_error::StoreError;

impl LayeredStore {
    pub(super) fn layered_failed_retryable_candidates(
        &self,
        names: &[&str],
    ) -> Result<Vec<RetryableCandidate>, StoreError> {
        let shadow = self.shadowed_reads()?;
        let mut out: Vec<RetryableCandidate> = self
            .base
            .failed_retryable_candidates(names)?
            .into_iter()
            .filter(|candidate| !shadow.hides_base_key(&candidate.key, candidate.file_path.as_deref()))
            .collect();
        out.extend(self.overlay.failed_retryable_candidates(names)?.into_iter().map(|mut cand| {
            cand.row_id = shadow
                .in_place
                .get(&cand.row_id)
                .copied()
                .unwrap_or_else(|| encode(self.depth, cand.row_id));
            cand
        }));
        Ok(out)
    }
}
