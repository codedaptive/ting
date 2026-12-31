use super::retryable_candidate::RetryableCandidate;
use crate::database::keys::{HideCauses, ReferenceKey};
use crate::layer_file::OverrideCause;

pub(super) fn retryable_name_causes(candidates: &[RetryableCandidate]) -> HideCauses<ReferenceKey> {
    let mut causes = HideCauses::new();
    for candidate in candidates.iter().filter(|candidate| !candidate.matched.is_empty()) {
        causes
            .entry(candidate.key.clone())
            .or_default()
            .extend(candidate.matched.iter().cloned().map(OverrideCause::Name));
    }
    causes
}
