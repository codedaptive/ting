//! `run_cwd_command`: runs a working-directory command word against a supplied directory and streams.

use std::io::Write;
use std::path::Path;

use ::cli_support_terminal::Glyphs;

use super::cwd_route::cwd_route;

/// Runs the command `command` names from `cwd` and returns its exit code, or `None` when the word is not a
/// working-directory command (nothing is written then). The words that route, and the arguments each gets, are
/// `cwd_route`'s. This is the supplied-stream seam: it reads no process stdio and no process working directory
/// itself, and the command writes to `out` and `err`, not the process's stdout and stderr. The routed command may
/// still read the process environment and working directory (its index lookup resolves a relative path against it)
/// or contact the machine server.
pub fn run_cwd_command(
    server: &cli_support_requests::Server,
    command: &str,
    args: &[String],
    cwd: &Path,
    glyphs: &Glyphs,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Option<i32> {
    let (routed, routed_args) = cwd_route(command, args)?;
    Some(match routed {
        crate::CwdCommand::Local(run) => run(&routed_args, cwd, glyphs, out, err),
        crate::CwdCommand::Remote(run) => run(server, &routed_args, cwd, glyphs, out, err),
    })
}
