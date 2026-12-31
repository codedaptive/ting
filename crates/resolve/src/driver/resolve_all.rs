use std::ops::ControlFlow;

use super::ReferenceResolver;
use ::resolve_base::types::ResolutionResult;
use ::shared::UnresolvedReference;

impl ReferenceResolver<'_> {
    pub fn resolve_all(&self, refs: &[UnresolvedReference]) -> ResolutionResult {
        match self.resolve_all_with_progress(refs, &mut |_| ControlFlow::Continue(())) {
            ControlFlow::Continue(result) => result,
            ControlFlow::Break(()) => unreachable!(),
        }
    }
}
