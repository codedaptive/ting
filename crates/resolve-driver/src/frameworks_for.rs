//! The detected frameworks whose resolution reads a language.

use crate::reference_resolver::ReferenceResolver;
use resolve_frameworks::resolving_frameworks;
use resolve_framework_api::FrameworkResolver;
use shared_model::Language;
use std::sync::Arc;
use resolve_gates::{gate_framework_language, higher_confidence};
use resolve_framework_syntax::FrameworkAttempt;
use resolve_base_model::types::UnresolvedRef;

impl ReferenceResolver<'_> {
    pub(crate) fn frameworks_for(&self, language: Language) -> Vec<Arc<dyn FrameworkResolver>> {
        self.frameworks_by_language
            .borrow_mut()
            .entry(language)
            .or_insert_with(|| resolving_frameworks(&self.detected_frameworks, language))
            .clone()
    }
}

impl ReferenceResolver<'_> {
    pub(crate) fn framework_candidates(&self, r: &UnresolvedRef) -> FrameworkAttempt {
        let frameworks = self.frameworks_for(r.language);
        let mut best = None;
        for framework in &frameworks {
            let Some(mut result) =
                gate_framework_language(framework.resolve(r, self.ctx, &self.rust), r, self.ctx)
            else {
                continue;
            };
            result
                .metadata
                .get_or_insert_with(Default::default)
                .insert("framework".into(), framework.name().into());
            // The fork treats 0.9 as decisive: stop in discovery order rather than search for a higher score.
            if result.confidence >= 0.9 {
                return FrameworkAttempt {
                    best: Some(result),
                    finished: true,
                };
            }
            best = higher_confidence(best, Some(result));
        }
        FrameworkAttempt {
            best,
            finished: frameworks
                .iter()
                .any(|framework| framework.owns_reference(r, self.ctx)),
        }
    }
}
