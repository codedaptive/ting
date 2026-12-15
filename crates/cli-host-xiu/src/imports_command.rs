//! `<program> imports <file>`: each import statement in one file (`imports`).

use cli_host_render::render_imports_text;
use super::xiu_command::xiu_command;
use super::xiu_form::XiuForm;
use ::cli_support_terminal::Glyphs;
use serde_json::{Map, Value};
use std::io::Write;
use std::path::Path;

const FORM: XiuForm = XiuForm {
    command: "imports",
    tool: "imports",
    operands: &["file"],
    variadic: false,
    tool_args,
    render: render_imports_text,
};

/// `{"file": <the operand as typed>}`.
fn tool_args(operands: &[String]) -> Map<String, Value> {
    Map::from_iter([("file".to_string(), Value::from(operands.first().cloned()))])
}

/// Runs `imports` on `args` (the words after the command) from `cwd` through `xiu_command` and returns the exit
/// code. `_glyphs` is unused: the `✗` lines carry a literal `✗`.
pub fn imports_command(server: &cli_support_requests::Server, args: &[String], cwd: &Path, _glyphs: &Glyphs, out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    xiu_command(server, &FORM, args, cwd, out, err)
}
