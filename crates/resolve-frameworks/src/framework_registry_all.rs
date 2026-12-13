//! `FrameworkRegistry::all`.

use crate::framework_registry::FrameworkRegistry;
use resolve_framework_api::FrameworkResolver;
use std::sync::Arc;

impl FrameworkRegistry {
    pub fn all(&self) -> Vec<Arc<dyn FrameworkResolver>> {
        self.resolvers.clone()
    }
}
