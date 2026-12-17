//! `serve --mcp` as the detached machine server.

use super::{install_liveness_watchdog, serve_builder, serve_engine, stop_within, SERVER_STOP_BACKSTOP};
use ::cli_support::ServeEnv;
use ::host_lock::lockfile::is_process_alive;
use ::server_core::projects::project_idle_timeout;
use ::server_core::protocol::ToolRegistry;
use ::server_host::control::{judge_lock_holder, probe_server_identity, LockHolder};
use ::server_host::daemon::{
    arm_stop_signal, clear_stale_server_lock, client_sweep_interval, ensure_state_dir,
    install_changed_line, install_changed_reason, install_check_interval, state_dir,
    wait_for_stop_signal, Daemon, DaemonStartError, InstallStamp, ServerPaths,
};
use ::server_host::http::bind_http_port;
use std::io::Write;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// Rounds of take-the-lock, as the fork's: the lock resolves on the first in practice, and the rest only
/// cover clearing a stale lock (a dead holder, one that did not answer as the server, a copied record).
const TAKEOVER_ATTEMPTS: usize = 5;
const TAKEOVER_RETRY: Duration = Duration::from_millis(100);
/// How long a probe of the lock's holder waits for its hello.
const PROBE_TIMEOUT: Duration = Duration::from_secs(1);

/// Runs this process as the machine server of the user's state dir until long idle, a signal or an install
/// change, and returns the exit code; `errors` is its log (`<state>/server.log`). The install check runs only
/// when enabled and the executable path and startup metadata are available. As the fork's `startDaemonProcess`:
/// a lock held by a live server (`judge_lock_holder`) makes this one redundant, so it says so and exits 0 (its
/// launcher connects to the holder); a stale lock is cleared (`clear_stale_server_lock`, only while it still holds the
/// text judged) and taken on the next round; a state dir it cannot name, create or bind in exits 1, and the
/// launcher answers each call with why. The stop handlers are armed (`arm_stop_signal`) once the state dir is
/// named and created, before the lock is taken: the first SIGTERM or SIGINT from then on is recorded instead of
/// killing the process, and once serving the wait returns it at once and the stop removes the lock and socket.
/// The early returns after arming (the lock held by another server, the takeover attempts exhausted, a start
/// that fails) leave the handlers armed and do not restore the defaults on return: a signal that arrived before
/// then was recorded and is not acted on (the first one restored the defaults, as `arm_stop_signal` says), and
/// `serve` exits with the returned code. In a process that keeps running after it returns (only its unit
/// tests), the first SIGTERM or SIGINT is absorbed and restores the defaults. Once serving, it sweeps for dead
/// clients and runs the liveness watchdog (its heartbeat goes through the shared open-project table). Its
/// engine opens projects from their indexes and runs the index builder of the state dir (`serve_builder`:
/// started by the first tool call, stopped once the server has stopped).
/// The stop runs under `SERVER_STOP_BACKSTOP`: on overrun the watcher attempts to log one line and exits 0. A
/// later server can clear a stale lock and reuse a stale socket path, subject to the usual takeover and
/// filesystem checks.
pub fn run_server_process(registry: ToolRegistry, env: &ServeEnv, errors: &mut dyn Write) -> i32 {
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
    // Keep the same listener across stale PID retries and through builder shutdown.
    let port = match bind_http_port(&paths.http_port_file) {
        Ok(port) => port,
        Err(why) => {
            let _ = writeln!(errors, "[Ting daemon] {why}; exiting.");
            return 1;
        }
    };
    // Before `Daemon::start_on_port` can publish the lock: a SIGTERM or SIGINT during startup is then recorded, and the
    // wait below returns it at once, so the stop removes the lock and socket.
    arm_stop_signal();
    let idle = project_idle_timeout(env.project_idle.as_deref());
    let registry = std::sync::Arc::new(registry);
    // One builder for every attempt: only the attempt that becomes the server answers calls, and only a call
    // starts it.
    let builder = serve_builder(env);
    let version = env!("CARGO_PKG_VERSION");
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
        let engine = serve_engine(registry.clone(), idle, builder.clone(), &paths.state_dir);
        let (existing, contents) = match Daemon::start_on_port(&paths, engine, version, env.tools.clone(), port.clone()) {
            Ok(daemon) => break daemon,
            Err(DaemonStartError::LockHeld { existing, contents }) => (existing, contents),
            Err(why) => {
                let _ = writeln!(errors, "[Ting daemon] {why}");
                return 1;
            }
        };
        let probe = |lock: &_| probe_server_identity(lock, PROBE_TIMEOUT);
        let holder = judge_lock_holder(
            existing.as_ref(),
            &paths.state_id,
            now_ms(),
            &is_process_alive,
            &probe,
        );
        let LockHolder::Stale { disproved_live } = holder else {
            let pid = existing.map_or("unknown".to_string(), |l| l.pid.to_string());
            let _ = writeln!(
                errors,
                "[Ting daemon] Another server (pid {pid}) already holds the lock; exiting."
            );
            return 0;
        };
        if let Some(contents) = contents {
            clear_stale_server_lock(&paths.pid_file, &contents, disproved_live);
        }
        std::thread::sleep(TAKEOVER_RETRY);
    };
    let projects = daemon.engine.projects.clone();
    install_liveness_watchdog(env, move || drop(projects.roots()));
    if let Some(every) = client_sweep_interval(env.client_sweep.as_deref()) {
        daemon.sweep_dead_clients_every(every);
    }
    if let (Some(every), Some((exe, stamp))) =
        (install_check_interval(env.install_check.as_deref()), install)
    {
        daemon.check_install_every(every, move || install_changed_reason(&exe, &stamp, version));
    }
    let pid = daemon.lock.pid;
    let socket = daemon.socket_path.display();
    let _ = writeln!(
        errors,
        "[Ting daemon] Listening on {socket} (pid {pid}, v{version})."
    );
    let signal = wait_for_stop_signal(&|| {
        daemon.install_change().map(|_| "install changed")
            .or_else(|| daemon.idle_at(now_ms()).then_some("idle"))
    });
    // Only when the install change ended the wait: one recorded just after a signal does not explain it.
    if let Some(reason) = daemon.install_change().filter(|_| signal == "install changed") {
        let _ = writeln!(errors, "{}", install_changed_line(&reason));
    }
    let clients = daemon.client_count();
    let _ = writeln!(
        errors,
        "[Ting daemon] Shutting down ({signal}; clients={clients})."
    );
    stop_within(
        SERVER_STOP_BACKSTOP,
        || {
            daemon.stop();
            if let Some(builder) = &builder {
                builder.stop();
            }
        },
        || {
            let _ = writeln!(
                std::io::stderr(),
                "[Ting daemon] Shutdown did not finish within {}ms; exiting anyway.",
                SERVER_STOP_BACKSTOP.as_millis()
            );
            std::process::exit(0);
        },
    );
    0
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}
