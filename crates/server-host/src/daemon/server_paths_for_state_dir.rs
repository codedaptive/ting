use super::{ServerPaths, TING};
use std::path::Path;

impl ServerPaths {
    pub fn for_state_dir(dir: &Path) -> Option<ServerPaths> {
        ccsrv_daemon::ServerPaths::for_state_dir(&TING, dir).map(ServerPaths::from)
    }
}

impl From<ccsrv_daemon::ServerPaths> for ServerPaths {
    fn from(paths: ccsrv_daemon::ServerPaths) -> ServerPaths {
        ServerPaths {
            state_dir: paths.state_dir,
            state_id: paths.state_id,
            pid_file: paths.pid_file,
            log_file: paths.log_file,
            http_port_file: paths.http_port_file,
            sockets: paths.sockets,
        }
    }
}

impl From<&ServerPaths> for ccsrv_daemon::ServerPaths {
    fn from(paths: &ServerPaths) -> ccsrv_daemon::ServerPaths {
        let paths = paths.clone();
        ccsrv_daemon::ServerPaths {
            state_dir: paths.state_dir,
            state_id: paths.state_id,
            pid_file: paths.pid_file,
            log_file: paths.log_file,
            http_port_file: paths.http_port_file,
            sockets: paths.sockets,
        }
    }
}
