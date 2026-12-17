// codechi:test rit
use super::first_server_connection::first_server_connection;
use crate::daemon::ServerPaths;
use ::shared::test_repo::TempDir;
use std::time::Duration;

mod integration {
    use super::*;

    #[test]
    fn zit_nonexistent_candidates_give_no_connection() {
        let temp = TempDir::new("first-connection-none");
        let paths = ServerPaths {
            state_dir: temp.path.clone(),
            state_id: "test".into(),
            pid_file: temp.path.join("server.pid"),
            log_file: temp.path.join("server.log"),
            http_port_file: temp.path.join("http-port"),
            sockets: vec![temp.path.join("missing-a.sock"), temp.path.join("missing-b.sock")],
        };
        assert!(first_server_connection(&paths, Duration::from_secs(1)).is_none());
    }
}
