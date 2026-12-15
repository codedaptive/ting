//! `cycles [path]`: circular imports between files (fork 4fdda779 src/bin/codegraph.ts:3160-3200).

use cli_nav_options::ask_nav_server;
use cli_nav_support::{nav_error, nav_start, parse_nav_args};
use super::cycles_help::cycles_help;
use cli_nav_options::CYCLES_OPTIONS;
use ::cli_support_terminal::Glyphs;
use std::io::Write;
use std::path::Path;

/// Runs `cycles` with the arguments after the command name. A parse error goes to stderr unpainted and `--help`
/// prints the help, with no index involved. Otherwise the machine server answers from the nearest index at or above
/// the path (`ask_nav_server`; `NavCliCommand` there): a project without an index, a failed open or a failed read is
/// an error line on stderr with a red glyph.
/// Returns the exit status: 1 when there are cycles or on any error, else 0.
pub fn cycles_command(
    server: &cli_support_requests::Server,
    args: &[String],
    cwd: &Path,
    glyphs: &Glyphs,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    let options = match parse_nav_args("cycles", args, CYCLES_OPTIONS, 1) {
        Ok(options) => options,
        Err(message) => {
            let _ = writeln!(err, "{message}");
            return 1;
        }
    };
    if options.options.contains_key("--help") {
        return match write!(out, "{}", cycles_help()) {
            Ok(()) => 0,
            Err(error) => nav_error(glyphs, err, &format!("cycles failed: {error}")),
        };
    }
    let start = nav_start(options.positionals.first().map(String::as_str), cwd);
    ask_nav_server(server, "cycles", args, &start, cwd, glyphs, out, err)
}
