// codechi:test zit
use super::{test_support::Stub, FrameworkRegistry, FrameworkResolver};
use crate::rust::RustMemo;
use ::resolve_base::context::{ColdContext, ResolutionContext};
use ::resolve_base::test_support::DirectorySource;
use ::resolve_base::types::{ResolvedRef, UnresolvedRef};
use std::path::Path;
use std::sync::Arc;

struct ProbeDetector { path: &'static str, direct: bool }

impl FrameworkResolver for ProbeDetector {
    fn name(&self) -> &str { "probe" }
    fn detect(&self, ctx: &dyn ResolutionContext) -> Result<bool, String> {
        if self.direct { let _ = ctx.dir_state(self.path); } else { let _ = ctx.is_directory(self.path); }
        Ok(true)
    }
    fn resolve(&self, _: &UnresolvedRef, _: &dyn ResolutionContext, _: &RustMemo) -> Option<ResolvedRef> { None }
}

#[test]
fn zut_detect_report_keeps_order_and_reports_only_observed_unread() {
    let ctx = ColdContext::with_source(Path::new("/p/root"), &[], &[], &[], &[], Arc::new(DirectorySource::default()));
    for (path, direct, expected, unread) in [
        ("dir", false, vec!["first", "probe", "last"], false),
        ("missing", false, vec!["first", "probe", "last"], false),
        ("unread", false, vec!["first", "last"], true),
        ("unread", true, vec!["first", "last"], true),
    ] {
        let mut registry = FrameworkRegistry { resolvers: Vec::new() };
        registry.register(Arc::new(Stub { name: "first", ..Default::default() }));
        registry.register(Arc::new(ProbeDetector { path, direct }));
        registry.register(Arc::new(Stub { name: "broken", detection: Err("error".into()), ..Default::default() }));
        registry.register(Arc::new(Stub { name: "absent", detection: Ok(false), ..Default::default() }));
        registry.register(Arc::new(Stub { name: "last", ..Default::default() }));
        let (detected, reported_unread) = registry.detect_report(&ctx);
        assert_eq!(detected.iter().map(|item| item.name()).collect::<Vec<_>>(), expected, "{path} direct={direct}");
        assert_eq!(reported_unread, unread, "{path} direct={direct}");
    }
}
