//! `serve`: the MCP server an agent launches for itself.

use super::serve_info_text::serve_info_text;
use super::serve_tty_text::SERVE_TTY_TEXT;
use ::cli_support_terminal::glyphs_for_terminal;
use super::parse_serve_args::parse_serve_args;
use super::run_server_process::run_server_process;
use super::serve_through_server::serve_through_server;
use ::cli_support_server::ServeEnv;
use ::cli_support_server::ServeMode;
use ::session_focus::focus::normalise_focus_args;
use ::server_core_tools::protocol::ToolRegistry;
use ::ccsrv_daemon::supervise::arm_startup_alarm;
use ::ccsrv_daemon::supervise::startup_handshake_timeout;
use ::ccsrv_daemon::supervise::HeardInput;
use ::shared_paths::resolve_path;
use std::io::{BufRead, Write};
use std::path::Path;

/// Runs `serve` with `args` (after the command name) and returns the exit code. `cwd` is the working
/// directory, `registry` the tools to serve, `env` what the process's environment says (`ServeEnv`),
/// `interactive` whether stdin is a terminal; `input` and `output` are the MCP client's stdio and `errors` is
/// stderr.
///
/// In order: an option error, then a refused `--focus` value (checked before anything starts, so no session
/// runs with a focus it could not use), print the message and give 1; a refusal or failure of ours starts
/// with the error glyph, as the fork's `error()` prints it (`glyphs_for_terminal`). Without `--mcp` the info
/// text is printed and the result is 0. On a terminal the explanation is printed instead of waiting for
/// JSON-RPC, 0. Otherwise the launch directory (`-p`, resolved against `cwd`, or `cwd`) fixes the repo anchor
/// and `env.mode` decides who serves: the machine server through this process as its proxy
/// (`serve_through_server`), or, in the detached server itself, every client (`run_server_process`). A proxy
/// whose state dir cannot be named prints why, with the error glyph, and gives 1 before serving anything. A
/// client session that hears no byte within `CCTING_STARTUP_HANDSHAKE_TIMEOUT_MS` is an abandoned launch
/// and exits 0 (`arm_startup_alarm`). The session ends when `input` closes: 0, or 1
/// when reading or writing fails.
pub fn serve_command(
    args: &[String],
    cwd: &Path,
    registry: ToolRegistry,
    env: &ServeEnv,
    interactive: bool,
    input: impl BufRead,
    output: impl Write + Send + 'static,
    errors: &mut dyn Write,
) -> i32 {
    let options = match parse_serve_args(args) {
        Ok(options) => options,
        Err(message) => return fail(errors, &message),
    };
    let focus = match normalise_focus_args(&options.focus) {
        Ok(focus) => focus,
        Err(refused) => return fail(errors, &format!("{} {refused}", glyphs_for_terminal().err)),
    };
    if !options.mcp {
        let _ = errors.write_all(serve_info_text(glyphs_for_terminal()).as_bytes());
        return 0;
    }
    if interactive {
        let _ = errors.write_all(SERVE_TTY_TEXT.as_bytes());
        return 0;
    }
    let launch_dir = match &options.path {
        Some(path) => resolve_path(cwd, Path::new(path)),
        None => cwd.to_path_buf(),
    };
    let served = match env.mode {
        ServeMode::Server => return run_server_process(registry, env, errors),
        ServeMode::Proxy => {
            let input = armed(input, env);
            serve_through_server(&launch_dir, &focus, registry, env, input, output, errors)
        }
    };
    match served {
        Ok(()) => 0,
        Err(e) => fail(errors, &format!("{} {e}", glyphs_for_terminal().err)),
    }
}

/// A client session's `input` with the startup-handshake alarm armed: no byte within
/// `CCTING_STARTUP_HANDSHAKE_TIMEOUT_MS` means an abandoned launch, and the process exits 0.
fn armed<R>(input: R, env: &ServeEnv) -> HeardInput<R> {
    let alarm = startup_handshake_timeout(env.startup_handshake.as_deref());
    arm_startup_alarm(input, alarm, || {
        eprintln!(
            "[Ting MCP] No MCP traffic since startup; assuming an abandoned launch and shutting down. Tune \
             with CCTING_STARTUP_HANDSHAKE_TIMEOUT_MS (0 disables)."
        );
        std::process::exit(0);
    })
}

/// Writes `message` and a newline to stderr; the exit code of a refused or failed `serve`.
fn fail(errors: &mut dyn Write, message: &str) -> i32 {
    let _ = writeln!(errors, "{message}");
    1
}
