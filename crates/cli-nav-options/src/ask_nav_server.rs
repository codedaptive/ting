//! The CLI side of a navigation command the machine server answers (server spec rule 39, third bullet).
//! Owed no unit test (everything it does needs a real server); the integration tests in
//! crates/tessera/tests/cli/nav_through_server.rs and partial_answer_sign.rs run it through the built binary.

use super::nav_command_form::nav_command_form;
use cli_nav_support::{nav_error, not_initialized_text};
use ::cli_support::{ask_server_command, ControlFailure, GlyphChoice, Glyphs};
use ::server_core::protocol::CliCommandRequest;
use std::collections::BTreeMap;
use std::io::Write;
use std::path::Path;

/// Has the machine server answer `command` with the words after it, `args`, and prints its answer. The request
/// carries `args` as typed, `cwd` as the launch dir, `start` (the server answers from the nearest initialized index
/// at or above it) and the glyph choice of `glyphs`, and `ask_server_command` writes the server's stdout and
/// stderr: its exit code is returned. A server that finds no initialized index at or above `start` (and no first build in progress, which it answers with the
/// building note, exit 0) is
/// `not_initialized_text` after the error glyph and exit 1; a server that cannot be named, reached or asked,
/// or a failed write, is `<failure prefix>: <why>` and exit 1.
pub fn ask_nav_server(
    command: &str,
    args: &[String],
    start: &Path,
    cwd: &Path,
    glyphs: &Glyphs,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    let request = CliCommandRequest {
        command: command.to_string(),
        args: args.to_vec(),
        launch_dir: cwd.to_path_buf(),
        start: start.to_path_buf(),
        start_is_root: false,
        // ask_server_command sends the folder the CLI's environment names.
        folder: None,
        glyphs: serde_json::to_value(GlyphChoice::of(glyphs)).unwrap_or_default(),
        // The server-side renderers read no environment variable of the command's.
        env: BTreeMap::new(),
        stdin: None,
    };
    match ask_server_command(&|name| std::env::var(name).ok(), &request, out, err) {
        Ok(code) => code,
        Err(ControlFailure::NotInitialized) => nav_error(glyphs, err, &not_initialized_text(command, start)),
        Err(ControlFailure::Failed(why)) => {
            let failure = nav_command_form(command).map_or("", |(_, _, failure)| failure);
            nav_error(glyphs, err, &format!("{failure}: {why}"))
        }
    }
}
