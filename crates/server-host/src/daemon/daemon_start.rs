use super::bind_server::bind_server;
use super::daemon_housekeeping::DaemonHousekeeping;
use super::ting_connections::TingConnections;
use super::{Daemon, DaemonStartError, ServerPaths};
use crate::engine::Engine;
use crate::http::{bind_http_port, start_http_listener_with_drain, BoundHttpPort};
use crate::housekeeping::{housekeeping_interval, HOUSEKEEPING_INTERVAL_ENV};
use crate::maintenance::{wall_clock_ms, MaintenanceTimer, MaintenanceWindow};
use ::server_core::projects::spawn_idle_closer;
use ccsrv_daemon::Drain;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};
use std::time::Duration;

const LONGEST_WAIT: Duration = Duration::from_secs(5 * 60);

impl Daemon {
    pub fn start(
        paths: &ServerPaths,
        engine: Engine,
        version: &str,
        process_tools: Option<String>,
    ) -> Result<Daemon, DaemonStartError> {
        let port = bind_http_port(&paths.http_port_file).map_err(DaemonStartError::Failed)?;
        Self::start_on_port(paths, engine, version, process_tools, port)
    }

    pub fn start_on_port(
        paths: &ServerPaths,
        mut engine: Engine,
        version: &str,
        process_tools: Option<String>,
        port: BoundHttpPort,
    ) -> Result<Daemon, DaemonStartError> {
        let bound = bind_server(paths, version)?;
        engine.state_dir = Some(paths.state_dir.clone());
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
        let every = housekeeping_interval(std::env::var(HOUSEKEEPING_INTERVAL_ENV).ok().as_deref());
        let housekeeping = DaemonHousekeeping::start(&paths.state_dir, &engine, every);
        let drain = Drain::new();
        let connections = TingConnections {
            engine: engine.clone(),
            process_tools: process_tools.clone(),
            drain: drain.clone(),
            stop_requested: cfg!(windows).then(AtomicBool::default),
            activity: Arc::default(),
        };
        let host = bound.serve(Arc::new(connections), drain.clone());
        host.adopt_thread(spawn_idle_closer(engine.projects.clone()));
        let http = start_http_listener_with_drain(
            port,
            engine.clone(),
            process_tools,
            host.stopping(),
            drain,
        );
        Ok(Daemon {
            socket_path: host.socket_path.clone(),
            pid_file: host.pid_file.clone(),
            lock: host.lock.clone(),
            engine,
            http_port: Some(http.port),
            host: Arc::new(host),
            idle_exit: Arc::new(Mutex::new(None)),
            maintenance,
            housekeeping,
            http: Mutex::new(Some(http)),
        })
    }
}
