use project_fake::FakeProject;
use cli_host_hook_index::IndexedHookIndex;
use cli_host_injection::HookIndex;

#[test]
fn symbol_miss_clears_the_pending_error() {
    let project = FakeProject::new("/fixture");
    let index = IndexedHookIndex { project: std::sync::Arc::new(project) };
    index.project.record_error(store::StoreError::ReadOnly.into());
    assert!(!index.has_symbol("missing"));
    assert!(index.project.take_error().is_none());
}
