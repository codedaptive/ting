use tool_protocol::Projects;
use server_core::projects::OpenProjects;
use project_fake::open_fake_project;
use server_core_tools::protocol::ToolRegistry;
use server_host_housekeeping::DaemonHousekeeping;
use server_host_session::engine::shutdown_settles_measurement::shutdown_settles_measurement;
use server_host_session::engine::Engine;
use shared::test_repo::TempDir;
use std::sync::Arc;

#[test]
fn stopping_background_work_settles_live_measurements_and_closes_the_project_table() {
    let _measurements = crate::MEASUREMENTS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let tmp = TempDir::new("shutdown");
    let engine = Arc::new(Engine::new(ToolRegistry::new(), OpenProjects::new(open_fake_project(), None)));
    let jobs = DaemonHousekeeping::start(&tmp.path, &engine, None);
    let stopping = engine.clone();
    shutdown_settles_measurement(move || {
        jobs.stop();
        stopping.stop();
    });
    assert!(engine.projects.open(&tmp.path).is_err());
}
