use super::daemon_housekeeping::DaemonHousekeeping;
use super::ting_connections::TingConnections;
use super::ServerLock;
use crate::engine::Engine;
use crate::http::HttpListener;
use crate::maintenance::MaintenanceTimer;
use ccsrv_daemon::HostDaemon;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

pub struct Daemon {
    pub socket_path: PathBuf,
    pub pid_file: PathBuf,
    pub lock: ServerLock,
    pub engine: Arc<Engine>,
    pub http_port: Option<u16>,
    pub(super) host: Arc<HostDaemon<TingConnections>>,
    pub(super) idle_exit: Arc<Mutex<Option<&'static str>>>,
    pub(super) maintenance: Option<MaintenanceTimer>,
    pub(super) housekeeping: DaemonHousekeeping,
    pub(super) http: Mutex<Option<HttpListener>>,
}
