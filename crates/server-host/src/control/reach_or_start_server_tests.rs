use super::reach_or_start_server;
use crate::daemon::Daemon;
use crate::daemon::ServerPaths;
use crate::engine::Engine;
use crate::proxy::ReachFailure;
use ::server_core::projects::open_fake_project;
use ::server_core::projects::OpenProjects;
use ::server_core::protocol::ToolRegistry;
use ::shared::test_repo::TempDir;

const LINE: &str = "{\"ccting_client\":1,\"control\":1,\"pid\":5,\"hostPid\":null}";

mod integration {
    use super::*;

    #[test]
    fn a_running_server_is_reached_and_a_state_dir_that_cannot_be_made_is_said() {
        let _measurements = ::repo_state::measurement_test_lock();
        let tmp = TempDir::new("reach-or-start");
        let paths = ServerPaths::for_state_dir(&crate::daemon::TING, &tmp.path).unwrap();
        let engine = Engine::new(ToolRegistry::new(), OpenProjects::new(open_fake_project(), None));
        let daemon = Daemon::start(&paths, engine, "7.0.0", None).unwrap();
        let reached = reach_or_start_server(&tmp.path, "7.0.0", LINE, false);
        assert!(reached.is_ok(), "running server of this version: {:?}", reached.err());
        daemon.stop();

        // A state dir below a plain file cannot be created, so no server is started there.
        let file = tmp.join("a-file");
        std::fs::write(&file, "").unwrap();
        let state = file.join("state");
        let failed = reach_or_start_server(&state, "7.0.0", LINE, false);
        assert!(
            matches!(&failed, Err(ReachFailure::StateDirNotCreated { state_dir, .. }) if state_dir == &state),
            "state dir under a file: {:?}",
            failed.err()
        );
    }
}
