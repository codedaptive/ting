//! A running Ting server.

use server_host_housekeeping::DaemonHousekeeping;
use ccsrv_daemon::ServerLock;
use server_host_transport::daemon::TingConnections;
use crate::engine::Engine;
use ccsrv_mcp::HttpListener;
use crate::maintenance::MaintenanceTimer;
use ccsrv_daemon::HostDaemon;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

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

impl Daemon {
    /// How many socket connections are being served.
    pub fn client_count(&self) -> usize {
        self.host.client_count()
    }

    /// Closes the connections whose launcher or host has exited; returns how many.
    pub fn reap_dead_clients(&self, is_alive: &dyn Fn(u32) -> bool) -> usize {
        self.host.reap_dead_clients(is_alive)
    }

    /// Asks `changed` every `every` whether the install changed (`HostDaemon::check_install_every`).
    pub fn check_install_every(&self, every: Duration, changed: impl Fn() -> Option<String> + Send + 'static) {
        self.host.check_install_every(every, changed);
    }

    /// The install change recorded, if any.
    pub fn install_change(&self) -> Option<String> {
        self.host.install_change()
    }

    /// Reaps dead clients every `every` until the server stops.
    pub fn sweep_dead_clients_every(&self, every: Duration) {
        self.host.sweep_dead_clients_every(every);
    }

    /// One housekeeping pass now, whatever CCTING_HOUSEKEEPING_INTERVAL_MS says: the same pass the timer runs
    /// (`DaemonHousekeeping::start`), returning once it is done; the opener pass it ends with, with a builder, is
    /// started and not waited for. A no-op once `stop` has begun.
    pub fn housekeeping_tick(&self) {
        if self.host.is_stopping() {
            return;
        }
        self.housekeeping.tick();
    }
}
