//! `serve`: the MCP server an agent launches for itself.

use super::serve_info_text::serve_info_text;
use super::serve_tty_text::SERVE_TTY_TEXT;
use ::cli_support::glyphs_for_terminal;
use super::parse_serve_args;
use super::run_server_process;
use super::serve_through_server;
use ::cli_support::ServeEnv;
use ::cli_support::ServeMode;
use ::server_core::focus::normalise_focus_args;
use ::server_core::protocol::ToolRegistry;
use ::server_host::supervise::arm_startup_alarm;
use ::server_host::supervise::startup_handshake_timeout;
use ::server_host::supervise::HeardInput;
use ::shared::git::resolve_path;
use ::shared::FileSource;
use std::io::{BufRead, Write};
use std::path::Path;
use std::sync::Arc;

pub fn serve_command(
    files: Arc<dyn FileSource>,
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
        ServeMode::Server => return run_server_process(files, registry, env, errors),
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
