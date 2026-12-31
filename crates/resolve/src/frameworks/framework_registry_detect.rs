use super::{FrameworkRegistry, FrameworkResolver};
use ::resolve_base::context::ResolutionContext;
use std::sync::Arc;

impl FrameworkRegistry {
    pub fn detect(&self, ctx: &dyn ResolutionContext) -> Vec<Arc<dyn FrameworkResolver>> {
        self.detect_report(ctx).0
    }
}
