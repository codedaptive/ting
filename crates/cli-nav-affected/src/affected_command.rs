//! `affected [files...]`: the test files that depend, directly or transitively, on changed files
//! (`codegraph.ts:3018-3146` at `4fdda779`), asked of the machine server.

use super::parse_affected_command::{parse_affected_command, FAILURE};
use cli_nav_support::{nav_error, nav_start, not_initialized_text};
use cli_support_requests::ask_server_command;
use server_host_exchange::ControlFailure;
use cli_support_terminal::{GlyphChoice, Glyphs};
use ::tool_protocol::CliCommandRequest;
use std::io::{Read, Write};
use std::path::Path;

/// Parses `args` (usage errors and help are answered here), reads `input` whole under `--stdin`, and has the
/// machine server answer (`AffectedCliCommand`, server spec rule 39) with the words and that text, from the
/// nearest initialized index at or above the start, `--path` resolved against `cwd` (`nav_start`); the server's
/// stdout and stderr are printed as they are. Exit 1 for an uninitialized project (the server finds no
/// initialized index at or above the start; during a first build it answers the building note instead, exit 0), a failure to read `input`, a server that cannot be
/// reached or asked, or any failure the server reports; otherwise the server's exit status.
pub fn affected_command(
    server: &cli_support_requests::Server,
    args: &[String],
    cwd: &Path,
    glyphs: &Glyphs,
    input: &mut dyn Read,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    let options = match parse_affected_command(args, glyphs, out, err) {
        Ok(options) => options,
        Err(code) => return code,
    };
    let start = nav_start(options.options.get("--path").map(String::as_str), cwd);
    let mut stdin = None;
    if options.options.contains_key("--stdin") {
        let mut text = String::new();
        if let Err(error) = input.read_to_string(&mut text) {
            return nav_error(glyphs, err, &format!("{FAILURE}: {error}"));
        }
        stdin = Some(text);
    }
    let request = CliCommandRequest {
        command: "affected".to_string(),
        args: args.to_vec(),
        launch_dir: cwd.to_path_buf(),
        start: start.clone(),
        start_is_root: false,
        // ask_server_command sends the folder the CLI's environment names.
        folder: None,
        glyphs: serde_json::json!(GlyphChoice::of(glyphs)),
        // The server-side answer reads no environment variable of the command's.
        env: Default::default(),
        stdin,
    };
    match ask_server_command(server, &|name| std::env::var(name).ok(), &request, out, err) {
        Ok(code) => code,
        Err(ControlFailure::NotInitialized) => nav_error(glyphs, err, &not_initialized_text("affected", &start)),
        Err(ControlFailure::Failed(why)) => nav_error(glyphs, err, &format!("{FAILURE}: {why}")),
    }
}
