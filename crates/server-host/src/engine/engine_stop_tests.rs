// codechi:test zut
use super::Engine;
use ::server_core::projects::open_fake_project;
use ::server_core::projects::OpenProjects;
use ::server_core::protocol::ToolRegistry;

fn engine() -> Engine {
    Engine::new(ToolRegistry::new(), OpenProjects::new(open_fake_project(), None))
}

#[test]
fn engine_stop_calls_measurement_end_and_waits_for_it() {
    let (end, held) = super::held_measurement_end::HeldMeasurementEnd::new();
    let engine = Engine {
        end_measurements: end,
        ..engine()
    };
    held.assert_stop_waits(move || engine.stop());
}
