mod support;
use support::Stub;
use resolve_frameworks::{FrameworkRegistry};
use ::resolve_base_model::context::MemoryContext;
use std::sync::Arc;

#[test]
fn failed_detection_is_isolated_without_reordering_successes() {
    let mut registry = FrameworkRegistry::default();
    registry.register(Arc::new(Stub {
        name: "first",
        ..Default::default()
    }));
    registry.register(Arc::new(Stub {
        name: "broken",
        detection: Err("unread manifest".into()),
        ..Default::default()
    }));
    registry.register(Arc::new(Stub {
        name: "absent",
        detection: Ok(false),
        ..Default::default()
    }));
    registry.register(Arc::new(Stub {
        name: "last",
        ..Default::default()
    }));
    assert_eq!(
        registry
            .detect(&MemoryContext::default())
            .iter()
            .map(|framework| framework.name())
            .collect::<Vec<_>>(),
        ["first", "last"]
    );
}
