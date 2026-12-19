//! `<program> botlink`: one MCP operation for an agent that cannot hold an MCP connection.

use super::{
    bot_call, bot_failure, bot_list, bot_ping, bot_rpc, connect_bot_transport, connect_http_transport,
    parse_bot_args, read_rpc_frame, BotExit, BotOutcome, BotVerb,
};
use ::cli_support::ServeEnv;
use std::io::{Read, Write};
use std::path::Path;

/// Runs `botlink` with `args` (after the command name) and returns the exit code, as mootx01's botLink does
/// (spec item 23): one process, one MCP operation (`ping`, `list`, `call`, `rpc`), and on `stdout` exactly one
/// JSON value and a newline (none for an `rpc` notification), never a banner; it writes nothing on stderr
/// (rule 23): every failure is the JSON on stdout. Exit 0 for a result, 2 when the tool answered
/// `isError: true`, 1 for a transport or server failure and 64 for bad arguments or a refused address (a
/// non-local `--socket` or `--http` URL). Exits 1 and 64 print `{"ok":false,"error":...}`, except that an `rpc`
/// reply carrying a JSON-RPC `error` exits 1 with that reply frame printed whole (`bot_rpc`).
///
/// The arguments (`parse_bot_args`), and for `rpc` its frame, from the command line or `stdin`
/// (`read_rpc_frame`), are checked before anything connects; after connecting, the server's answer is checked
/// on either road: a server of another version is refused, and so is an answer that is no Ting server's.
/// The one Ting server on this machine is reached over MCP streamable HTTP with `--http`
/// (`connect_http_transport`), otherwise on its socket (`connect_bot_transport`); with no `--socket` and no
/// `--http` URL given, either road starts it when none runs, and a given socket or URL is never started.
/// Either way its session is anchored at `launch_dir` (the working directory; None when it cannot be read, a
/// failure) and allowed the tools `env.tools` (`CCTING_MCP_TOOLS`) allows.
pub fn botlink_command(
    args: &[String],
    env: &ServeEnv,
    launch_dir: Option<&Path>,
    stdin: &mut dyn Read,
    stdout: &mut dyn Write,
) -> i32 {
    let outcome = run(args, env, launch_dir, stdin);
    if let Some(value) = &outcome.stdout {
        let _ = writeln!(stdout, "{value}");
        let _ = stdout.flush();
    }
    outcome.exit as i32
}

fn run(
    args: &[String],
    env: &ServeEnv,
    launch_dir: Option<&Path>,
    stdin: &mut dyn Read,
) -> BotOutcome {
    let request = match parse_bot_args(args) {
        Ok(request) => request,
        Err(usage) => return bot_failure(BotExit::Usage, &usage),
    };
    let frame = match &request.verb {
        BotVerb::Rpc { frame } => match read_rpc_frame(frame.as_deref(), stdin) {
            Ok(frame) => Some(frame),
            Err(outcome) => return outcome,
        },
        _ => None,
    };
    let Some(launch_dir) = launch_dir else {
        return bot_failure(BotExit::Transport, "cannot read the working directory");
    };
    let mut transport = match connect(&request, env, launch_dir, frame.as_ref()) {
        Ok(transport) => transport,
        Err(outcome) => return outcome,
    };
    match (&request.verb, frame) {
        (BotVerb::Ping, _) => bot_ping(&mut transport),
        (BotVerb::List, _) => bot_list(&mut transport),
        (BotVerb::Call { tool, arguments }, _) => bot_call(&mut transport, tool, arguments),
        (BotVerb::Rpc { .. }, Some(frame)) => bot_rpc(&mut transport, &frame),
        (BotVerb::Rpc { .. }, None) => bot_failure(BotExit::Usage, "the rpc frame is missing"),
    }
}

fn connect(
    request: &super::BotRequest,
    env: &ServeEnv,
    launch_dir: &Path,
    frame: Option<&serde_json::Value>,
) -> Result<super::BotTransport, BotOutcome> {
    let started = std::time::Instant::now();
    match request.http.as_ref().map_or_else(
        || connect_bot_transport(request.socket.as_deref(), env, launch_dir),
        |http| connect_http_transport(http, env, launch_dir),
    ) {
        Ok(transport) => Ok(transport),
        Err(e) => {
            failed_connection(env, &request.verb, frame, started.elapsed());
            Err(bot_failure(BotExit::Transport, &e))
        }
    }
}

fn failed_connection(
    env: &ServeEnv,
    verb: &BotVerb,
    frame: Option<&serde_json::Value>,
    elapsed: std::time::Duration,
) {
    let Ok(state) = ::server_host::daemon::state_dir(
        env.state_dir.as_deref(), env.xdg_state_home.as_deref(), env.home.as_deref(),
    ) else {
        return;
    };
    let root = match verb {
        BotVerb::Call { arguments, .. } => arguments.get("projectPath"),
        BotVerb::Rpc { .. } => frame.and_then(|value| value.pointer("/params/arguments/projectPath")),
        _ => None,
    }.and_then(serde_json::Value::as_str).map(Path::new);
    let log = ::cli_support::process_fault_log(env.fault_log.as_deref(), &state);
    ::server_host::control::unreachable_fault(log.as_ref(), &state, root, false, elapsed);
}
