// codechi:test rit
use super::ReferenceResolver;
use ::resolve_base::context::MemoryContext;
use crate::frameworks::test_support::reference;
use crate::frameworks::test_support::Stub;
use crate::frameworks::FrameworkRegistry;
use ::resolve_base::types::ResolvedBy;
use ::resolve_base::types::ResolvedRef;
use std::sync::Arc;

#[test]
fn first_high_candidate_stops_discovery_and_preserves_extra_metadata() {
    let r = reference("claimed");
    let mut answer = ResolvedRef::new(&r, "target", 0.9, ResolvedBy::Framework);
    answer.metadata = Some(serde_json::Map::from_iter([(
        "extra".into(),
        "kept".into(),
    )]));
    let later = Arc::new(Stub {
        name: "later",
        answer: Some(ResolvedRef::new(
            &r,
            "later-target",
            1.0,
            ResolvedBy::Framework,
        )),
        ..Default::default()
    });
    let mut registry = FrameworkRegistry::default();
    registry.register(Arc::new(Stub {
        name: "first",
        answer: Some(answer),
        ..Default::default()
    }));
    registry.register(later.clone());
    let ctx = MemoryContext::default();
    let resolver = ReferenceResolver::new(&ctx).with_frameworks(registry);
    later.log.lock().unwrap().clear();
    let attempt = resolver.framework_candidates(&r);
    assert!(attempt.finished);
    let found = attempt.best.unwrap();
    assert_eq!(found.target_node_id, "target");
    assert_eq!(found.metadata.as_ref().unwrap()["framework"], "first");
    assert_eq!(found.metadata.as_ref().unwrap()["extra"], "kept");
    assert!(later.log.lock().unwrap().is_empty());
}

#[test]
fn an_owner_keeps_the_best_low_framework_and_can_finish_without_an_answer() {
    let r = reference("owned");
    for answer in [
        None,
        Some(ResolvedRef::new(&r, "target", 0.7, ResolvedBy::Framework)),
    ] {
        let mut registry = FrameworkRegistry::default();
        registry.register(Arc::new(Stub {
            owns: true,
            answer: answer.clone(),
            ..Default::default()
        }));
        let ctx = MemoryContext::default();
        let resolver = ReferenceResolver::new(&ctx).with_frameworks(registry);
        let attempt = resolver.framework_candidates(&r);
        assert!(attempt.finished);
        assert_eq!(
            attempt.best.map(|found| found.target_node_id),
            answer.map(|found| found.target_node_id)
        );
    }
}
