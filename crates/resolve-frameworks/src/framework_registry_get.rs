//! `FrameworkRegistry::get`.

use crate::framework_registry::FrameworkRegistry;
use resolve_framework_api::FrameworkResolver;
use std::sync::Arc;

impl FrameworkRegistry {
    pub fn get(&self, name: &str) -> Option<Arc<dyn FrameworkResolver>> {
        self.resolvers
            .iter()
            .find(|resolver| resolver.name() == name)
            .cloned()
    }
}
