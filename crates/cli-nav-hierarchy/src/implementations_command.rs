//! `implementations_command`: `<program> implementations <symbol>` (fork 4fdda779 src/bin/codegraph.ts:2905-3006).

use cli_nav_options::ask_nav_server;
use cli_nav_support::{nav_error, nav_start, parse_nav_args};
use super::implementations_help::implementations_help;
use cli_nav_options::IMPLEMENTATIONS_OPTIONS;
use ::cli_support_terminal::Glyphs;
use std::io::Write;
use std::path::Path;

/// Lists the types that implement or extend a trait, interface or class; returns the exit code. Argument errors
/// print Commander's message, with no index involved. The machine server answers from the nearest index at or above
/// `--path` (`ask_nav_server`; `NavCliCommand` there): an uninitialized project and any failure print the error
/// glyph and return 1 (fork 2916-2919, 3002-3005); during a first build the server answers the building note
/// instead, exit 0. From a partial folder an exit-0 answer is followed by the partial
/// sign, through `signed_answer`.
pub fn implementations_command(
    server: &cli_support_requests::Server,
    args: &[String],
    cwd: &Path,
    glyphs: &Glyphs,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    let options = match parse_nav_args("implementations", args, IMPLEMENTATIONS_OPTIONS, 1) {
        Ok(options) => options,
        Err(message) => {
            let _ = writeln!(err, "{message}");
            return 1;
        }
    };
    if options.options.contains_key("--help") {
        return match write!(out, "{}", implementations_help()) {
            Ok(()) => 0,
            Err(error) => nav_error(glyphs, err, &format!("implementations failed: {error}")),
        };
    }
    if options.positionals.is_empty() {
        let _ = writeln!(err, "error: missing required argument 'symbol'");
        return 1;
    }
    let start = nav_start(options.options.get("--path").map(String::as_str), cwd);
    ask_nav_server(server, "implementations", args, &start, cwd, glyphs, out, err)
}
