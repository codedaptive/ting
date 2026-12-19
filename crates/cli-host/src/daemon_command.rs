use crate::tool_forms::{command_help, commander_options};
use ::cli_support::format_duration;
use ::cli_support::Glyphs;
use ::cli_support::ServeEnv;
use ::server_host::control::probe_server;
use ::server_host::control::stop_server;
use ::server_host::control::StopOutcome;
use ::server_host::daemon::state_dir;
use ::server_host::daemon::ServerPaths;
use ::server_host::http::{probe_http_server, read_http_port, HttpProbe};
use std::io::Write;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const SERVER_STOP_WAIT: Duration = Duration::from_secs(10);
const STOP: &str = "--stop";
const HELP: &str = "-h, --help";
const DAEMON_OPTIONS: [(&str, &str); 2] = [
    (STOP, "Stop the running Ting server"),
    (HELP, "display help for command"),
];

pub fn daemon_command(
    args: &[String],
    env: &ServeEnv,
    glyphs: &Glyphs,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    let options = match commander_options(&DAEMON_OPTIONS.map(|(term, _)| term), "daemon", args) {
        Ok(options) => options,
        Err(line) => {
            let _ = writeln!(err, "{line}");
            return 1;
        }
    };
    if options.iter().any(|(term, _)| *term == HELP) {
        return command_help("daemon", &DAEMON_OPTIONS, out, err);
    }
    let stop = options.iter().any(|(term, _)| *term == STOP);
    let c = &glyphs.colors;
    let dir = match state_dir(env.state_dir.as_deref(), env.xdg_state_home.as_deref(), env.home.as_deref()) {
        Ok(dir) => dir,
        Err(why) => {
            let _ = writeln!(
                err,
                "{} Failed to reach the Ting server: {why}",
                c.paint(c.red, glyphs.err)
            );
            return 1;
        }
    };
    let none = |out: &mut dyn Write| {
        let _ = writeln!(out, "{} No Ting server running.", c.paint(c.blue, glyphs.info));
        0
    };
    let Some(paths) = ServerPaths::for_state_dir(&dir) else {
        return none(out);
    };
    if !stop {
        let Some(server) = probe_server(&paths) else {
            return none(out);
        };
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0);
        let up = format_duration(now.saturating_sub(server.started_at));
        let _ = writeln!(out, "pid {}  v{}  up {up}", server.pid, server.version);
        let _ = writeln!(out, "socket: {}", server.socket_path);
        let _ = writeln!(out, "http: {}", http_status(&paths, server.pid));
        let _ = writeln!(out, "state dir: {}", server.state_dir);
        return 0;
    }
    let log = ::cli_support::process_fault_log(env.fault_log.as_deref(), &dir);
    ::server_host::daemon::clear_dead_pid_files(&paths, log.as_ref());
    let report = stop_server(&paths, None, SERVER_STOP_WAIT);
    let pid = report.pid.unwrap_or(0);
    match report.outcome {
        StopOutcome::Stopped => {
            let version = report.version.unwrap_or_default();
            let _ = writeln!(
                out,
                "{} Stopped the Ting server (pid {pid}, v{version}).",
                c.paint(c.green, glyphs.ok)
            );
            0
        }
        StopOutcome::NotRunning => none(out),
        StopOutcome::StillRunning => {
            let _ = writeln!(
                err,
                "{} The Ting server (pid {pid}) did not exit when asked to stop. Stop it with `kill -9 {pid}`.",
                c.paint(c.red, glyphs.err)
            );
            1
        }
        StopOutcome::Unverified | StopOutcome::Kept => {
            let _ = writeln!(
                err,
                "{} Process {pid} holds the server lock but did not answer as the Ting server, so it was left \
                 running. If it is not a Ting server, delete the stale server.pid in the state dir.",
                c.paint(c.red, glyphs.err)
            );
            1
        }
    }
}

/// What serves MCP over HTTP for the server with `pid`: its URL when the recorded port answers with that pid;
/// otherwise what the probe found: no port recorded or readable, nothing listening on it, or
/// another program holding it (something accepts a connection there but does not answer with this server's
/// `Ccting-Server-Pid`).
fn http_status(paths: &ServerPaths, pid: u32) -> String {
    let port = match read_http_port(&paths.http_port_file) {
        Ok(Some(port)) => port,
        Ok(None) => return "no port recorded".to_string(),
        Err(e) => return format!("cannot read the port record: {e}"),
    };
    match probe_http_server(port) {
        HttpProbe::Serves { pid: answered } if answered == pid => format!("http://127.0.0.1:{port}/mcp"),
        HttpProbe::Serves { .. } | HttpProbe::Other => {
            format!("port {port} does not answer as this server")
        }
        HttpProbe::Nothing => format!("not listening on port {port}"),
    }
}
