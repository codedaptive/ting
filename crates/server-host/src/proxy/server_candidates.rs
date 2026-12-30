use crate::daemon::ServerPaths;
use std::path::PathBuf;

pub fn server_candidates(paths: &ServerPaths) -> Vec<PathBuf> {
    ccsrv_relay::server_candidates(&paths.into())
}
