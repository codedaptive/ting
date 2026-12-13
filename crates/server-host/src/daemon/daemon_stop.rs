//! `Daemon::stop`.

use super::Daemon;
use ccsrv_ipc::lock_ignoring_poison;

impl Daemon {
    /// Stops the server once (a second call does nothing): maintenance, the pinned opener and the housekeeping
    /// timer first, then every client connection and the accept loop, then MCP over HTTP and the engine, and
    /// last the server's threads, its lock and its socket.
    pub fn stop(&self) {
        if !self.host.begin_stop() {
            return;
        }
        if let Some(maintenance) = &self.maintenance {
            maintenance.stop();
        }
        if let Some(opener) = &self.housekeeping.opener {
            opener.stop();
        }
        if let Some(timer) = &self.housekeeping.timer {
            timer.stop();
        }
        self.host.close_clients();
        let http = lock_ignoring_poison(&self.http).take();
        if let Some(mut http) = http {
            http.stop();
        }
        self.engine.stop();
        self.host.finish_stop();
    }
}
