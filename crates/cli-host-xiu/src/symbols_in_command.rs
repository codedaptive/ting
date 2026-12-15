//! `<program> symbols-in <file>`: the symbols the index holds for one file (`symbols_in`).

use cli_host_render::render_symbols_in_text;
use super::xiu_command::xiu_command;
use super::xiu_form::XiuForm;
use ::cli_support_terminal::Glyphs;
use std::io::Write;
use std::path::Path;

const FORM: XiuForm = XiuForm {
    command: "symbols-in",
    tool: "symbols_in",
    operands: &["file"],
    variadic: false,
    tool_args: super::xiu_form::file_args,
    render: render_symbols_in_text,
};

/// Runs `symbols-in` on `args` (the words after the command) from `cwd` through `xiu_command` and returns the exit
/// code. `_glyphs` is unused: the `✗` lines carry a literal `✗`.
pub fn symbols_in_command(
    server: &cli_support_requests::Server,
    args: &[String],
    cwd: &Path,
    _glyphs: &Glyphs,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    xiu_command(server, &FORM, args, cwd, out, err)
}
