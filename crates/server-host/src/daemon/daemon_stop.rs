//! `Daemon::stop`.

use super::{lock_ignoring_poison, remove_own_server_lock, Daemon};
use crate::local_ipc::LocalStream;
use std::net::Shutdown;
use std::sync::atomic::Ordering;

impl Daemon {
    /// Shuts the server down, as the fork's `Daemon.stop`: no new connection is served, every connection is
    /// closed (each client's proxy then answers its calls with an error until it reaches a server again), the
    /// open projects are let go and every status change-count measurement is ended, and the lock (if it is still this process's) and the socket file
    /// (unix only) are removed. Maintenance stops first: its timer is joined or abandoned mid-window, with no record written
    /// after stop; an abandoned builder RPC ends when the builder's owner stops the builder. Then the pinned
    /// opener stops (no new pass, no new open) and the housekeeping timer is joined, before the clients and the
    /// engine; an opener pass already waiting on the builder's `ensure` is not waited for, and the open it then
    /// tries finds the table closed and lets the builder go of the root (`Engine::open_pinned`). The HTTP
    /// listener stops after the socket clients are closed and before the engine: its accept loop is joined and
    /// its connections are shut. The detached process holds the port until its builder stops. The first call returns once the
    /// accept loops and the idle closer have ended. Idempotent; a concurrent second call returns at once
    /// without waiting for the first.
    /// The stop transition locks the install-change slot so no change is recorded after stop begins.
    pub fn stop(&self) {
        if {
            let _install_change = self.install_change.lock().unwrap_or_else(|e| e.into_inner());
            self.stopping.swap(true, Ordering::SeqCst)
        } {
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
        let clients: Vec<LocalStream> = {
            let mut map = self.clients.lock().unwrap_or_else(|e| e.into_inner());
            map.drain().map(|(_, c)| c.stream).collect()
        };
        for stream in clients {
            let _ = stream.shutdown(Shutdown::Both);
        }
        // The accept loop polls the stop flag; one connection can wake it to see the flag sooner.
        let _ = LocalStream::connect(&self.socket_path);
        let http = lock_ignoring_poison(&self.http).take();
        if let Some(mut http) = http {
            http.stop();
        }
        self.engine.stop();
        let threads = std::mem::take(&mut *self.threads.lock().unwrap_or_else(|e| e.into_inner()));
        for thread in threads {
            let _ = thread.join();
        }
        remove_own_server_lock(&self.pid_file, self.lock.pid);
        #[cfg(unix)]
        let _ = std::fs::remove_file(&self.socket_path);
        // A named pipe has no file to remove: it goes when its last handle closes (fork src/mcp/daemon.ts:482-483).
        #[cfg(windows)]
        {}
    }
}
