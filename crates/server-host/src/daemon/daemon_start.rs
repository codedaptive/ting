//! `Daemon::start`.

use super::{
    accept_connections, acquire_server_lock, bind_first_usable_socket, refresh_server_lock,
    remove_own_server_lock, Accepting, Daemon, DaemonStartError, LockAcquire, ServerHello,
    ServerLock, ServerPaths,
};
use super::daemon_housekeeping::DaemonHousekeeping;
use crate::engine::Engine;
use crate::http::{bind_http_port, start_http_listener, BoundHttpPort};
use crate::housekeeping::{housekeeping_interval, HOUSEKEEPING_INTERVAL_ENV};
use crate::maintenance::{wall_clock_ms, MaintenanceTimer, MaintenanceWindow};
use ::server_core::projects::spawn_idle_closer;
use std::collections::HashMap;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};
use std::time::Duration;

// Only bounds unnoticed wall-clock jumps (such as sleep); other wakes use the exact next deadline.
const LONGEST_WAIT: Duration = Duration::from_secs(5 * 60);

impl Daemon {
    /// Take the recorded port before examining the PID file or binding a socket.
    pub fn start(
        paths: &ServerPaths,
        engine: Engine,
        version: &str,
        process_tools: Option<String>,
    ) -> Result<Daemon, DaemonStartError> {
        let port = bind_http_port(&paths.http_port_file).map_err(DaemonStartError::Failed)?;
        Self::start_on_port(paths, engine, version, process_tools, port)
    }

    /// The detached process keeps the port across stale PID retries and until its builder stops.
    pub fn start_on_port(
        paths: &ServerPaths,
        engine: Engine,
        version: &str,
        process_tools: Option<String>,
        port: BoundHttpPort,
    ) -> Result<Daemon, DaemonStartError> {
        let first = paths.sockets.first().ok_or_else(|| {
            DaemonStartError::Failed("No socket path for the state dir.".to_string())
        })?;
        let mut lock = ServerLock {
            pid: std::process::id(),
            version: version.to_string(),
            socket_path: first.to_string_lossy().into_owned(),
            started_at: wall_clock_ms(),
            state_dir: paths.state_dir.to_string_lossy().into_owned(),
            state_id: paths.state_id.clone(),
        };
        let pid_file = paths.pid_file.clone();
        let acquired = acquire_server_lock(&pid_file, &lock)
            .map_err(|e| DaemonStartError::Failed(e.to_string()))?;
        if let LockAcquire::Taken { existing, contents } = acquired {
            return Err(DaemonStartError::LockHeld { existing, contents });
        }
        let initial = lock.encode();
        let (listener, bound) = match bind_first_usable_socket(&paths.sockets) {
            Ok(bound) => bound,
            Err(e) => {
                remove_own_server_lock(&pid_file, lock.pid);
                return Err(DaemonStartError::Failed(format!(
                    "Cannot listen on the server socket: {e}"
                )));
            }
        };
        lock.socket_path = bound.to_string_lossy().into_owned();
        if let Err(e) = refresh_server_lock(&pid_file, &initial, &lock) {
            remove_own_server_lock(&pid_file, lock.pid);
            let _ = std::fs::remove_file(&bound);
            return Err(DaemonStartError::Failed(e.to_string()));
        }
        let hello = ServerHello {
            ccting: version.to_string(),
            pid: lock.pid,
            socket_path: lock.socket_path.clone(),
            protocol: 1,
        };
        let engine = Arc::new(engine);
        let maintenance = engine.builder.as_ref().map(|builder| {
            engine.last_call.touch(wall_clock_ms());
            MaintenanceTimer::start(
                MaintenanceWindow::new(
                    &paths.state_dir,
                    builder.clone(),
                    Arc::new(wall_clock_ms),
                    engine.last_call.clone(),
                ),
                LONGEST_WAIT,
            )
        });
        // Read here from the process env, once per server, not from a `ServeEnv` field as the server's other
        // settings are: `ServeEnv::from_process` (cli-support) does not read it.
        let every = housekeeping_interval(std::env::var(HOUSEKEEPING_INTERVAL_ENV).ok().as_deref());
        let housekeeping = DaemonHousekeeping::start(&paths.state_dir, &engine, every);
        let stopping = Arc::new(AtomicBool::new(false));
        let clients = Arc::new(Mutex::new(HashMap::new()));
        let shared = Accepting {
            engine: engine.clone(),
            hello_line: serde_json::to_string(&hello).unwrap_or_default(),
            process_tools: process_tools.clone(),
            stopping: stopping.clone(),
            clients: clients.clone(),
        };
        let threads = vec![
            spawn_idle_closer(engine.projects.clone()),
            std::thread::spawn(move || accept_connections(listener, shared)),
        ];
        let http = start_http_listener(port, engine.clone(), process_tools, stopping.clone());
        Ok(Daemon {
            socket_path: bound,
            pid_file,
            lock,
            engine,
            http_port: Some(http.port),
            stopping,
            install_change: Arc::new(Mutex::new(None)),
            maintenance,
            housekeeping,
            clients,
            threads: Mutex::new(threads),
            http: Mutex::new(Some(http)),
        })
    }
}
