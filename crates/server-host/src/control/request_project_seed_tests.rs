// codechi:test rit
use super::request_project_seed;
use crate::daemon::{Daemon, ServerPaths};
use crate::engine::Engine;
use ::server_core::projects::{open_fake_project, OpenProjects};
use ::server_core::protocol::ToolRegistry;
use ::shared::test_repo::TempDir;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

const GUIDANCE: &str = "/r has 9 lineage levels; Ting serves a folder with at most 8. Reduce the depth: set the \
    folder's parent nearer the trunk (branch.<branch>.ccvcslibParent), or rebase onto a branch nearer it; or build Ting \
    with a higher shared::LINEAGE_LEVEL_CEILING.";

mod integration {
    use super::*;

    #[test]
    fn zit_nonexistent_candidates_mean_no_server() {
        let temp = TempDir::new("seed-no-server");
        let paths = ServerPaths {
            state_dir: temp.path.clone(),
            state_id: "test".into(),
            pid_file: temp.path.join("server.pid"),
            log_file: temp.path.join("server.log"),
            http_port_file: temp.path.join("http-port"),
            sockets: vec![temp.path.join("missing-a.sock"), temp.path.join("missing-b.sock")],
        };
        assert_eq!(request_project_seed(&paths, Path::new("/r"), None, Duration::from_secs(1)), None);
    }

    #[test]
    fn zit_a_server_answers_the_guidance_for_a_folder_past_the_lineage_ceiling() {
        let _measurements = ::repo_state::measurement_test_lock();
        for (case, levels, expected) in [
            ("past the ceiling", Some(9), Some(Err(GUIDANCE.to_string()))),
            ("within it, no builder to route to", None, None),
        ] {
            let temp = TempDir::new("seed-lineage");
            let paths = ServerPaths::for_state_dir(&temp.path).unwrap();
            let engine = Engine::new(ToolRegistry::new(), OpenProjects::new(open_fake_project(), None))
                .with_lineage_check(Arc::new(move |path| levels.filter(|_| path == Path::new("/r"))));
            let daemon = Daemon::start(&paths, engine, "1.0.0", None).unwrap();
            let answer = request_project_seed(&paths, Path::new("/r"), None, Duration::from_secs(5));
            daemon.stop();
            assert_eq!(answer, expected, "{case}");
        }
    }
}
