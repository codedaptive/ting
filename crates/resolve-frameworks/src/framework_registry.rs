//! An ordered, project-owned collection of framework resolvers.

use resolve_framework_api::FrameworkResolver;
use std::sync::Arc;

/// Registration order decides equal-confidence answers. No mutable registry is shared between projects.
pub struct FrameworkRegistry {
    pub(crate) resolvers: Vec<Arc<dyn FrameworkResolver>>,
}
