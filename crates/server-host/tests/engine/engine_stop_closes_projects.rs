// codechi:test zit
use ::server_core::projects::{open_fake_project, OpenProjects};
use ::server_core::protocol::ToolRegistry;
use ::server_host::engine::Engine;
use ::shared::test_repo::TempDir;

#[test]
fn zit_engine_stop_closes_projects_and_can_be_called_twice() {
    let _measurements = ::repo_state::measurement_test_lock();
    let tmp = TempDir::new("engine-stop-projects");
    let engine = Engine::new(ToolRegistry::new(), OpenProjects::new(open_fake_project(), None));
    drop(engine.projects.open(&tmp.path).unwrap());
    assert_eq!(engine.projects.roots().len(), 1);
    engine.stop();
    assert!(engine.projects.roots().is_empty());
    assert!(engine.projects.open(&tmp.path).is_err());
    engine.stop();
}
