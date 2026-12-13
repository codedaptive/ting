//! `FrameworkRegistry::register`: replacement takes the newest discovery position.

use crate::framework_registry::FrameworkRegistry;
use resolve_framework_api::FrameworkResolver;
use std::sync::Arc;

impl FrameworkRegistry {
    pub fn register(&mut self, resolver: Arc<dyn FrameworkResolver>) {
        self.resolvers
            .retain(|existing| existing.name() != resolver.name());
        self.resolvers.push(resolver);
    }
}
