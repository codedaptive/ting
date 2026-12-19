//! `ReferenceResolver::resolve_all_with_progress`: `resolve_all`, reporting how many references it has tried.

use super::is_prerequisite;
use super::ReferenceResolver;
use ::resolve_base::types::ResolutionResult;
use ::resolve_base::types::ResolutionStats;
use ::resolve_base::types::UnresolvedRef;
use ::shared::UnresolvedReference;

/// How many references are tried between two progress reports. The CLI's watchdog (its `pulse()` in cli-index
/// `index_commands/build_index.rs:37`) needs a pulse from inside a batch once sync raises the batch to 5,000
/// references; 100 references is the batch size that kept a debug build well under the 60 s watchdog.
const PROGRESS_EVERY: usize = 100;

impl ReferenceResolver<'_> {
    pub fn resolve_all_with_progress(
        &self,
        refs: &[UnresolvedReference],
        progress: &mut dyn FnMut(usize),
    ) -> ResolutionResult {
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
                progress(tried);
            }
        }
        let (resolved, unresolved) = (result.resolved.len(), result.unresolved.len());
        result.stats = ResolutionStats {
            total: resolved + unresolved,
            resolved,
            unresolved,
            ..result.stats
        };
        result
    }
}
