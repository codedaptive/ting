// codechi:test rit
use super::request_project_seed;
use crate::daemon::ServerPaths;
use ::shared::test_repo::TempDir;
use std::path::Path;
use std::time::Duration;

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
}
