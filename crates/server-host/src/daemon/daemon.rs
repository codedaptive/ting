//! A running Ting server.

use super::daemon_housekeeping::DaemonHousekeeping;
use super::{ServerLock, TingConnections};
use crate::engine::Engine;
use crate::http::HttpListener;
use crate::maintenance::MaintenanceTimer;
use ccsrv_daemon::HostDaemon;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

/// Ting's machine server: ccsrvlib's server (`host`: the lock, the socket, the accept loop and its clients)
/// serving Ting's sessions over one shared engine, with Ting's own parts beside it: the maintenance timer (when
/// the engine has a builder), housekeeping and the pinned-index opener, and MCP over HTTP.
pub struct Daemon {
    pub socket_path: PathBuf,
    pub pid_file: PathBuf,
    pub lock: ServerLock,
    pub engine: Arc<Engine>,
    pub http_port: Option<u16>,
    pub(super) host: HostDaemon<TingConnections>,
    pub(super) maintenance: Option<MaintenanceTimer>,
    pub(super) housekeeping: DaemonHousekeeping,
    pub(super) http: Mutex<Option<HttpListener>>,
}
