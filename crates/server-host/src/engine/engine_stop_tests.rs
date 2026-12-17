// codechi:test rit
use super::Engine;
use ::server_core::projects::open_fake_project;
use ::server_core::projects::OpenProjects;
use ::server_core::protocol::ToolRegistry;
use ::shared::test_repo::TempDir;

fn engine() -> Engine {
    Engine::new(ToolRegistry::new(), OpenProjects::new(open_fake_project(), None))
}

#[cfg(unix)]
#[test]
fn rit_engine_stop_settles_live_measurement() {
    let _measurements = ::repo_state::measurement_test_lock();
    let engine = engine();
    super::shutdown_settles_measurement::shutdown_settles_measurement(move || engine.stop());
}

#[test]
fn engine_stop_closes_projects_and_can_be_called_twice() {
    let _measurements = ::repo_state::measurement_test_lock();
    let tmp = TempDir::new("engine-stop-projects");
    let engine = engine();
    drop(engine.projects.open(&tmp.path).unwrap());
    assert_eq!(engine.projects.roots().len(), 1);
    engine.stop();
    assert!(engine.projects.roots().is_empty());
    assert!(engine.projects.open(&tmp.path).is_err());
    engine.stop();
}
