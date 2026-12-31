use super::{detection_probe_context::DetectionProbeContext, FrameworkRegistry, FrameworkResolver};
use ::resolve_base::context::ResolutionContext;
use std::sync::Arc;

impl FrameworkRegistry {
    pub fn detect_report(
        &self,
        ctx: &dyn ResolutionContext,
    ) -> (Vec<Arc<dyn FrameworkResolver>>, bool) {
        let mut detected = Vec::new();
        let mut unread = false;
        for resolver in &self.resolvers {
            let probe = DetectionProbeContext::new(ctx);
            match (resolver.detect(&probe), probe.unread()) {
                (_, true) => unread = true,
                (Ok(true), false) => detected.push(Arc::clone(resolver)),
                _ => {}
            }
        }
        (detected, unread)
    }
}
