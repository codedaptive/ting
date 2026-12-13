//! `DetectionContext::framework_names`: the frameworks detected over the context's files.

use crate::detection_context::DetectionContext;
use ::resolve::frameworks::FrameworkRegistry;

impl DetectionContext<'_> {
    /// The fork's `ensureDetectedFrameworks` name handoff (`4fdda779`, `src/extraction/index.ts`:2302-2309): the names
    /// of the frameworks the default registry detects through this context, in registry order.
    pub fn framework_names(&self) -> Vec<String> {
        FrameworkRegistry::default()
            .detect(self)
            .iter()
            .map(|resolver| resolver.name().to_string())
            .collect()
    }
}
