//! `context <task...>`: relevant symbols, relationships and code blocks for a task, as markdown or JSON
//! (`codegraph.ts:1630-1677` at `4fdda779`), asked of the machine server.

use super::parse_context_command::{parse_context_command, FAILURE};
use cli_nav_support::{nav_error, nav_start, not_initialized_text};
use cli_support_requests::ask_server_command;
use server_host_exchange::ControlFailure;
use cli_support_terminal::{GlyphChoice, Glyphs};
use ::tool_protocol::CliCommandRequest;
use std::io::Write;
use std::path::Path;

/// Parses `args` (usage errors, help, a missing task, an unknown format and a bad max-nodes value are answered
/// here, before any index is looked for), then has the machine server answer (`ContextCliCommand`, server spec rule
/// 39) from the nearest initialized index at or above the start, `--path` resolved against `cwd` (`nav_start`); the
/// server's stdout and stderr are printed as they are. Exit 1 for an uninitialized project (the server finds no
/// initialized index at or above the start; during a first build it answers the building note instead, exit 0), a server that cannot be
/// reached or asked, or any failure the server reports; otherwise the server's exit status.
pub fn context_command(
    server: &cli_support_requests::Server,
    args: &[String],
    cwd: &Path,
    glyphs: &Glyphs,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    let parsed = match parse_context_command(args, glyphs, out, err) {
        Ok(parsed) => parsed,
        Err(code) => return code,
    };
    let start = nav_start(parsed.path.as_deref(), cwd);
    let request = CliCommandRequest {
        command: "context".to_string(),
        args: args.to_vec(),
        launch_dir: cwd.to_path_buf(),
        start: start.clone(),
        start_is_root: false,
        // ask_server_command sends the folder the CLI's environment names.
        folder: None,
        glyphs: serde_json::json!(GlyphChoice::of(glyphs)),
        // The server-side answer reads no environment variable of the command's.
        env: Default::default(),
        stdin: None,
    };
    match ask_server_command(server, &|name| std::env::var(name).ok(), &request, out, err) {
        Ok(code) => code,
        Err(ControlFailure::NotInitialized) => nav_error(glyphs, err, &not_initialized_text("context", &start)),
        Err(ControlFailure::Failed(why)) => nav_error(glyphs, err, &format!("{FAILURE}: {why}")),
    }
}
