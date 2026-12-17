// codechi:test zit
use super::ReferenceResolver;
use ::resolve_base::context::MemoryContext;
use crate::frameworks::test_support::Stub;
use crate::frameworks::FrameworkRegistry;
use ::shared::Language;
use std::sync::Arc;

#[test]
fn selections_cache_resolution_languages_not_extraction_languages() {
    let mut registry = FrameworkRegistry::default();
    registry.register(Arc::new(Stub {
        name: "split",
        languages: Some(vec![Language::Swift]),
        resolving: Some(vec![Language::Rust]),
        ..Default::default()
    }));
    let ctx = MemoryContext::default();
    let resolver = ReferenceResolver::new(&ctx).with_frameworks(registry);
    assert!(resolver.frameworks_for(Language::Swift).is_empty());
    assert_eq!(resolver.frameworks_for(Language::Rust)[0].name(), "split");
    assert_eq!(resolver.frameworks_by_language.borrow().len(), 2);
    assert_eq!(resolver.frameworks_for(Language::Rust)[0].name(), "split");
    assert_eq!(resolver.frameworks_by_language.borrow().len(), 2);
}
