//! Filter extraction frameworks by their declared languages.

use resolve_framework_api::FrameworkResolver;
use ::shared_model::Language;
use std::sync::Arc;

pub fn applicable_frameworks(
    detected: &[Arc<dyn FrameworkResolver>],
    language: Language,
) -> Vec<Arc<dyn FrameworkResolver>> {
    detected
        .iter()
        .filter(|framework| {
            framework
                .languages()
                .is_none_or(|languages| languages.contains(&language))
        })
        .cloned()
        .collect()
}
