//! `FrameworkRegistry::detect`: a failed detector does not suppress other frameworks.

use crate::framework_registry::FrameworkRegistry;
use resolve_framework_api::FrameworkResolver;
use ::resolve_base_model::context::ResolutionContext;
use std::sync::Arc;

impl FrameworkRegistry {
    pub fn detect(&self, ctx: &dyn ResolutionContext) -> Vec<Arc<dyn FrameworkResolver>> {
        self.resolvers
            .iter()
            .filter(|resolver| resolver.detect(ctx) == Ok(true))
            .cloned()
            .collect()
    }
}
