// codechi:test zit
use super::Engine;
use ::server_core::projects::{open_fake_project, OpenProjects};
use ::server_core::protocol::ToolRegistry;
use ::shared::test_repo::TempDir;
use std::time::Instant;

#[test]
fn zit_own_layer_built_for_status_keeps_no_open_without_a_state_dir() {
    let tmp = TempDir::new("own-layer-built-for-status");
    let engine = Engine::new(ToolRegistry::new(), OpenProjects::new(open_fake_project(), None));
    let before = Instant::now();
    assert_eq!(engine.own_layer_built_for_status(&tmp.path, None), None);
    assert!(!engine.projects.opened_status_since(&tmp.path, None, before));
}
