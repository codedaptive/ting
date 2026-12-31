use std::ops::ControlFlow;

use super::is_prerequisite;
use super::ReferenceResolver;
use ::resolve_base::types::ResolutionResult;
use ::resolve_base::types::ResolutionStats;
use ::resolve_base::types::UnresolvedRef;
use ::shared::UnresolvedReference;

const PROGRESS_EVERY: usize = 100;

impl ReferenceResolver<'_> {
    pub fn resolve_all_with_progress(
        &self,
        refs: &[UnresolvedReference],
        progress: &mut dyn FnMut(usize) -> ControlFlow<()>,
    ) -> ControlFlow<(), ResolutionResult> {
        let all: Vec<UnresolvedRef> = refs
            .iter()
            .map(|r| UnresolvedRef::from_reference(r, self.ctx))
            .collect();
        let (first, rest): (Vec<UnresolvedRef>, Vec<UnresolvedRef>) =
            all.into_iter().partition(|r| is_prerequisite(&r.reference_kind));
        let mut result = ResolutionResult::default();
        for (i, r) in first.into_iter().chain(rest).enumerate() {
            match self.resolve_one(&r) {
                Some(found) => {
                    *result
                        .stats
                        .by_method
                        .entry(found.resolved_by.as_str().to_string())
                        .or_insert(0) += 1;
                    result.resolved.push(found);
                }
                None => result.unresolved.push(r),
            }
            let tried = i + 1;
            if tried % PROGRESS_EVERY == 0 && tried < refs.len() {
                progress(tried)?;
            }
        }
        let (resolved, unresolved) = (result.resolved.len(), result.unresolved.len());
        result.stats = ResolutionStats {
            total: resolved + unresolved,
            resolved,
            unresolved,
            ..result.stats
        };
        ControlFlow::Continue(result)
    }
}
