// codechi:test zit
use super::ReferenceResolver;
use ::resolve_base::context::MemoryContext;
use crate::frameworks::test_support::Stub;
use crate::frameworks::FrameworkRegistry;
use ::shared::Language;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};

#[test]
fn initialize_clears_owned_caches_before_detection_and_invalidates_language_selections() {
    let enabled = Arc::new(AtomicBool::new(false));
    let log = Arc::default();
    let mut registry = FrameworkRegistry::default();
    let stub = Stub {
        enabled: enabled.clone(),
        log,
        ..Default::default()
    };
    let log = stub.log.clone();
    registry.register(Arc::new(stub));
    let ctx = MemoryContext::default();
    let mut resolver = ReferenceResolver::new(&ctx).with_frameworks(registry);
    assert!(resolver.frameworks_for(Language::Swift).is_empty());
    enabled.store(true, Ordering::SeqCst);
    log.lock().unwrap().clear();
    resolver.initialize();
    assert_eq!(*log.lock().unwrap(), ["clear", "detect"]);
    assert_eq!(resolver.frameworks_for(Language::Swift)[0].name(), "stub");
}
