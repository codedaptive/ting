// codechi:test rit
use super::Engine;
use ::server_core::projects::open_fake_project;
use ::server_core::projects::OpenProjects;
use ::server_core::protocol::ToolRegistry;
use ::shared::test_repo::TempDir;

fn engine() -> Engine {
    Engine::new(ToolRegistry::new(), OpenProjects::new(open_fake_project(), None))
}

#[test]
fn engine_stop_ends_measurements_and_waits_for_them() {
    let (end, held) = super::held_measurement_end::HeldMeasurementEnd::new();
    let engine = Engine {
        end_measurements: end,
        ..engine()
    };
    held.assert_stop_waits(move || engine.stop());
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
