// codechi:test zit
use super::{BuilderFreshSync, ProjectBuilder, ProjectEnsureOutcome};
use std::path::Path;
use std::sync::Arc;

struct FakeBuilder;

impl ProjectBuilder for FakeBuilder {
    fn ensure(&self, _: &Path, _: &Path) -> ProjectEnsureOutcome {
        ProjectEnsureOutcome::default()
    }

    fn release(&self, _: &Path) {}
    fn stop(&self) {}
}

#[test]
fn new_retains_the_given_builder_not_another_builder() {
    let first: Arc<dyn ProjectBuilder> = Arc::new(FakeBuilder);
    let second: Arc<dyn ProjectBuilder> = Arc::new(FakeBuilder);
    let handle = BuilderFreshSync::new(first.clone());

    assert!(Arc::ptr_eq(&handle.builder, &first));
    assert!(!Arc::ptr_eq(&handle.builder, &second));
}
