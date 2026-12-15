//! `<program> inline-check <symbol>`: whether one function's body can be inlined at its call sites
//! (`inline_check`).

use cli_host_render::render_inline_check_text;
use super::xiu_command::xiu_command;
use super::xiu_form::XiuForm;
use ::cli_support_terminal::Glyphs;
use std::io::Write;
use std::path::Path;

const FORM: XiuForm = XiuForm {
    command: "inline-check",
    tool: "inline_check",
    operands: &["symbol"],
    variadic: false,
    tool_args: super::xiu_form::symbol_args,
    render: render_inline_check_text,
};

/// Runs `inline-check` on `args` (the words after the command) from `cwd` through `xiu_command` and returns the exit
/// code. `_glyphs` is unused: the `✗` lines carry a literal `✗`.
pub fn inline_check_command(
    server: &cli_support_requests::Server,
    args: &[String],
    cwd: &Path,
    _glyphs: &Glyphs,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    xiu_command(server, &FORM, args, cwd, out, err)
}
