//! `Daemon::start`.

use server_host_housekeeping::DaemonHousekeeping;
use super::Daemon;
use ccsrv_daemon::{DaemonStartError, ServerPaths};
use server_host_transport::daemon::TingConnections;
use server_host_proxy::daemon::TING;
use crate::engine::Engine;
use crate::housekeeping::{housekeeping_interval, HOUSEKEEPING_INTERVAL_ENV};
use ccsrv_mcp::start_http_listener;
use crate::http::TingHttp;
use crate::maintenance::{wall_clock_ms, MaintenanceTimer, MaintenanceWindow};
use ::server_core_projects::projects::spawn_idle_closer;
use ccsrv_daemon::HostDaemon;
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// The longest the maintenance timer waits between checks.
const LONGEST_WAIT: Duration = Duration::from_secs(5 * 60);

impl Daemon {
    /// Starts the server of `paths`: takes the lock and binds the socket (`HostDaemon::bind`; LockHeld when
    /// another server holds it), starts maintenance (when `engine` has a builder) and housekeeping, accepts
    /// connections, closes idle projects, and serves MCP over HTTP on the recorded port when it can (a failure
    /// there is logged and leaves sessions on the socket).
    pub fn start(
        paths: &ServerPaths,
        engine: Engine,
        version: &str,
        process_tools: Option<String>,
    ) -> Result<Daemon, DaemonStartError> {
        let bound = HostDaemon::<TingConnections>::bind(&TING, paths, version, wall_clock_ms())?;
        let state = paths.state_dir.clone();
        let config = std::env::var_os("XDG_CONFIG_HOME").map(std::path::PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|home| std::path::PathBuf::from(home).join(".config")))
            .map(|dir| dir.join("ccting/config.toml"));
        let engine = Arc::new(engine.with_savings(move |key, enabled| {
            Box::new(server_savings::Account::new(&state, config.as_deref(), key, enabled))
        }));
        let maintenance = engine.builder.as_ref().map(|builder| {
            engine.last_call.touch(wall_clock_ms());
            let builder = builder.clone();
            MaintenanceTimer::start(
                MaintenanceWindow::new(
                    &paths.state_dir,
                    move || builder.run_maintenance().map(|answer| answer.map_err(|e| e.message().to_owned())),
                    Arc::new(wall_clock_ms),
                    engine.last_call.clone(),
                ),
                LONGEST_WAIT,
            )
        });
        let every = housekeeping_interval(std::env::var(HOUSEKEEPING_INTERVAL_ENV).ok().as_deref());
        let housekeeping = DaemonHousekeeping::start(&paths.state_dir, &engine, every);
        let host = bound
            .serve(Arc::new(TingConnections { engine: engine.clone(), process_tools: process_tools.clone() }));
        host.adopt_thread(spawn_idle_closer(engine.projects.clone()));
        let http = start_http_listener(
            &TING,
            &paths.http_port_file,
            Arc::new(TingHttp { engine: engine.clone(), process_tools }),
            host.stopping(),
            &mut std::io::stderr(),
        );
        Ok(Daemon {
            socket_path: host.socket_path.clone(),
            pid_file: host.pid_file.clone(),
            lock: host.lock.clone(),
            engine,
            http_port: http.as_ref().map(|listener| listener.port),
            host,
            maintenance,
            housekeeping,
            http: Mutex::new(http),
        })
    }
}
