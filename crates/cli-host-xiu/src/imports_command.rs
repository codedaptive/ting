//! `<program> imports <file>`: each import statement in one file (`imports`).

use cli_host_render::render_imports_text;
use super::xiu_command::xiu_command;
use super::xiu_form::XiuForm;
use ::cli_support_terminal::Glyphs;
use std::io::Write;
use std::path::Path;

const FORM: XiuForm = XiuForm {
    command: "imports",
    tool: "imports",
    operands: &["file"],
    variadic: false,
    tool_args: super::xiu_form::file_args,
    render: render_imports_text,
};

/// Runs `imports` on `args` (the words after the command) from `cwd` through `xiu_command` and returns the exit
/// code. `_glyphs` is unused: the `✗` lines carry a literal `✗`.
pub fn imports_command(server: &cli_support_requests::Server, args: &[String], cwd: &Path, _glyphs: &Glyphs, out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    xiu_command(server, &FORM, args, cwd, out, err)
}
