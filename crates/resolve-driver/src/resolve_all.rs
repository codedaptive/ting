//! `ReferenceResolver::resolve_all`: resolve a batch of references and count the outcome.

use crate::reference_resolver::ReferenceResolver;
use resolve_base_model::types::ResolutionResult;
use shared_model::UnresolvedReference;
use resolve_gates::is_prerequisite;
use resolve_base_model::types::ResolutionStats;
use resolve_base_model::types::UnresolvedRef;

impl ReferenceResolver<'_> {
    /// Resolves every reference. Prerequisites (`imports`, `extends`, `implements`) go first, then the rest, and the
    /// results keep that order (fork `resolveAndPersist`'s prerequisite split and `mergeResults`). The stats count
    /// the total, the resolved and the unresolved, and the resolved per `ResolvedBy` text. It is
    /// `resolve_all_with_progress` with no one listening to the progress.
    pub fn resolve_all(&self, refs: &[UnresolvedReference]) -> ResolutionResult {
        self.resolve_all_with_progress(refs, &mut |_| {})
    }
}

/// How many references are tried between two progress reports. The CLI's watchdog (its `pulse()` in cli-index
/// `index_commands/build_index.rs:37`) needs a pulse from inside a batch once sync raises the batch to 5,000
/// references; 100 references is the batch size that kept a debug build well under the 60 s watchdog.
const PROGRESS_EVERY: usize = 100;

impl ReferenceResolver<'_> {
    /// Resolves every reference. Prerequisites (`imports`, `extends`, `implements`) go first, then the rest, and the
    /// results keep that order (fork `resolveAndPersist`'s prerequisite split and `mergeResults`). The stats count
    /// the total, the resolved and the unresolved, and the resolved per `ResolvedBy` text.
    ///
    /// `progress` is called with the number of references tried so far in this call, after every 100th, and never
    /// when that count is all of `refs`: the end is the caller's to report, after it has written the result. The
    /// fork yields after each reference instead (`resolveBatchYielding`'s `maybeYield()`,
    /// `src/resolution/index.ts:2561-2564` at 4fdda779, time-based at 250 ms in `cooperative-yield.ts:40-53`);
    /// counting references gives the same reports on any machine.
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
            all.into_iter().partition(is_prerequisite);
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
