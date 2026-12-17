use server_host_pinned::pinned_open::{root_is_pinned, PinnedEngine};
use server_core_projects::projects::OpenProjects;
use server_core_tools::protocol::ToolRegistry;
use server_host_session::engine::Engine;
use server_builder_fake::RecordingBuilder;
use server_pin_api::PinnedOpenerDeps;
use shared::test_support::TempDir;
use std::sync::Arc;

#[test]
fn holds() {
    let tmp = TempDir::new("pinned-engine");
    let root = tmp.join("repo");
    let state = tmp.join("state");
    let file = store_location::database_path(&root);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    let mut builder = RecordingBuilder::default();
    builder.take_holds = true;
    let table = OpenProjects::new(project_fake::open_fake_project(), None);
    let engine = Engine::new(ToolRegistry::new(), table).with_builder(Arc::new(builder));
    let deps = PinnedEngine { state_dir: state.clone(), engine: Arc::new(engine) };
    assert!(!root_is_pinned(&state, &root));
    assert_eq!(deps.unopenable_reason(&root), Some("no index"));
    std::fs::write(&file, "").unwrap();
    assert_eq!(deps.unopenable_reason(&file), Some("not a directory"));
    builder_registry::pin_project(&state, &root).unwrap();
    assert!(root_is_pinned(&state, &root));
    server_pin_api::contracts::pins(&deps, &root, &tmp.join("missing"));
}
