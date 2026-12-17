// codechi:test rit
use super::Engine;
use ::server_core::projects::{open_fake_project, OpenProjects};
use ::server_core::protocol::ToolRegistry;

#[test]
fn savings_use_only_the_configured_state_directory() {
    let engine = Engine::new(ToolRegistry::new(), OpenProjects::new(open_fake_project(), None));
    assert_eq!(engine.savings_dir, None);
    assert_eq!(engine.with_savings_dir("/state".into()).savings_dir, Some("/state".into()));
}
