use super::resolve_holder::resolve_holder;
use super::{
    builder_queue_empty, install_liveness_watchdog, serve_builder, serve_engine, shut_down_within,
    SERVER_STOP_BACKSTOP,
};
use ::cli_support::ServeEnv;
use ::server_core::projects::project_idle_timeout;
use ::server_core::protocol::ToolRegistry;
use ::server_host::daemon::{
    arm_stop_signal, client_sweep_interval, end_by_repeated_stop_signal, ensure_state_dir,
    install_changed_line, install_changed_reason, install_check_interval, repeated_stop_signal,
    state_dir, wait_for_stop_signal, Daemon, DaemonStartError, InstallStamp, ServerPaths,
};
use ::server_host::http::bind_http_port;
use ::shared::FileSource;
use std::io::Write;
use std::sync::Arc;
use std::time::{Duration, Instant};

const TAKEOVER_ATTEMPTS: usize = 5;
const TAKEOVER_RETRY: Duration = Duration::from_millis(100);
const IDLE_CHECK_EVERY: Duration = Duration::from_secs(30);

pub fn run_server_process(
    files: Arc<dyn FileSource>,
    registry: ToolRegistry,
    env: &ServeEnv,
    errors: &mut dyn Write,
) -> i32 {
    let install = std::env::current_exe()
        .ok()
        .and_then(|exe| InstallStamp::read(&exe).ok().map(|stamp| (exe, stamp)));
    let state = state_dir(env.state_dir.as_deref(), env.xdg_state_home.as_deref(), env.home.as_deref());
    let paths = state.and_then(|dir| {
        ensure_state_dir(&dir)
            .map_err(|e| format!("Cannot create the state dir {}: {e}", dir.display()))?;
        ServerPaths::for_state_dir(&dir).ok_or(format!("The state dir {} is gone.", dir.display()))
    });
    let paths = match paths {
        Ok(paths) => paths,
        Err(why) => {
            let _ = writeln!(errors, "[Ting daemon] {why}");
            return 1;
        }
    };
    let port = match bind_http_port(&paths.http_port_file) {
        Ok(port) => port,
        Err(why) => {
            let _ = writeln!(errors, "[Ting daemon] {why}; exiting.");
            return 1;
        }
    };
    arm_stop_signal();
    let idle = project_idle_timeout(env.project_idle.as_deref());
    let registry = Arc::new(registry);
    let builder = serve_builder(env);
    let version = env!("CARGO_PKG_VERSION");
    let faults = ::cli_support::process_fault_log(env.fault_log.as_deref(), &paths.state_dir);
    let mut attempts = 0;
    let daemon = loop {
        if attempts == TAKEOVER_ATTEMPTS {
            let _ = writeln!(
                errors,
                "[Ting daemon] Could not acquire the server lock; exiting."
            );
            return 0;
        }
        attempts += 1;
        let mut engine = serve_engine(Arc::clone(&files), registry.clone(), idle, builder.clone(), &paths.state_dir);
        engine.fault_log = Some(faults.clone());
        let (existing, contents) = match Daemon::start_on_port(&paths, engine, version, env.tools.clone(), port.clone()) {
            Ok(daemon) => break daemon,
            Err(DaemonStartError::LockHeld { existing, contents }) => (existing, contents),
            Err(why) => {
                let _ = writeln!(errors, "[Ting daemon] {why}");
                return 1;
            }
        };
        if let Some(exit) = resolve_holder(&paths, existing.as_ref(), contents.as_deref(), faults.as_ref(), errors) {
            return exit;
        }
        std::thread::sleep(TAKEOVER_RETRY);
    };
    let projects = daemon.engine.projects.clone();
    install_liveness_watchdog(env, &paths.state_dir, faults, move || drop(projects.roots()));
    if let Some(every) = client_sweep_interval(env.client_sweep.as_deref()) {
        daemon.sweep_dead_clients_every(every);
    }
    if let (Some(every), Some((exe, stamp))) =
        (install_check_interval(env.install_check.as_deref()), install)
    {
        daemon.check_install_every(every, move || install_changed_reason(&exe, &stamp, version));
    }
    let standing = env.login_service && cfg!(not(windows));
    let queued = builder.clone();
    daemon.exit_when_idle_every(
        move || std::thread::sleep(IDLE_CHECK_EVERY),
        Instant::now,
        standing,
        move || builder_queue_empty(queued.as_deref()),
    );
    let pid = daemon.lock.pid;
    let socket = daemon.socket_path.display();
    let _ = writeln!(
        errors,
        "[Ting daemon] Listening on {socket} (pid {pid}, v{version})."
    );
    let signal = wait_for_stop_signal(&|| {
        daemon
            .install_change()
            .map(|_| "install changed")
            .or_else(|| daemon.stop_requested().then_some("stop requested"))
            .or_else(|| daemon.idle_exit())
    });
    if let Some(reason) = daemon.install_change().filter(|_| signal == "install changed") {
        let _ = writeln!(errors, "{}", install_changed_line(&reason));
    }
    let clients = daemon.client_count();
    let _ = writeln!(
        errors,
        "[Ting daemon] Shutting down ({signal}; clients={clients})."
    );
    shut_down_within(
        SERVER_STOP_BACKSTOP,
        || {
            daemon.stop();
            if let Some(builder) = &builder {
                builder.stop();
            }
        },
        repeated_stop_signal,
        || {
            let _ = writeln!(
                std::io::stderr(),
                "[Ting daemon] Shutdown did not finish within {}ms; exiting anyway.",
                SERVER_STOP_BACKSTOP.as_millis()
            );
            std::process::exit(0);
        },
        end_by_repeated_stop_signal,
    );
    0
}
