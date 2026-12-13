//! Filter resolution frameworks, preferring their explicit resolution-language list.

use resolve_framework_api::FrameworkResolver;
use ::shared_model::Language;
use std::sync::Arc;

pub fn resolving_frameworks(
    detected: &[Arc<dyn FrameworkResolver>],
    language: Language,
) -> Vec<Arc<dyn FrameworkResolver>> {
    detected
        .iter()
        .filter(|framework| {
            framework
                .resolve_languages()
                .or_else(|| framework.languages())
                .is_none_or(|languages| languages.contains(&language))
        })
        .cloned()
        .collect()
}
