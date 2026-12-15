//! `prompt_hook_in`: the hidden `prompt-hook` given the working directory as it was read.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use ::cli_host_hook::prompt_hook_command;
use ::cli_support_terminal::Glyphs;

/// Runs `prompt-hook args` from `cwd`, the result of reading the working directory. With a directory, it is
/// `prompt_hook_command`. Without one, the arguments still come first: help prints with 0, and an unknown option or
/// a positional is refused with 1, as `prompt_hook_command` answers them before it uses the directory. No arguments
/// and no directory end with no output, `input` unread, and 0: the fork's hook exits 0 on every failure
/// (codegraph.ts:1682-1692, :1694-1749).
pub fn prompt_hook_in(
    server: &cli_support_requests::Server,
    args: &[String],
    cwd: std::io::Result<PathBuf>,
    input: &mut dyn Read,
    glyphs: &Glyphs,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    match cwd {
        Ok(cwd) => prompt_hook_command(server, args, &cwd, input, glyphs, out, err),
        Err(_) if args.is_empty() => 0,
        // Any argument is help or refused before `prompt_hook_command` reads the directory, so none is needed.
        Err(_) => prompt_hook_command(server, args, Path::new(""), input, glyphs, out, err),
    }
}
