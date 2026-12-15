//! `<program> reachable <symbol>`: whether anything reaches one symbol, and from where (`reachable`).

use cli_host_render::render_reachable_text;
use super::xiu_command::xiu_command;
use super::xiu_form::XiuForm;
use ::cli_support_terminal::Glyphs;
use serde_json::{Map, Value};
use std::io::Write;
use std::path::Path;

const FORM: XiuForm = XiuForm {
    command: "reachable",
    tool: "reachable",
    operands: &["symbol"],
    variadic: false,
    tool_args,
    render: render_reachable_text,
};

/// `{"symbol": <the operand as typed>}`.
fn tool_args(operands: &[String]) -> Map<String, Value> {
    Map::from_iter([("symbol".to_string(), Value::from(operands.first().cloned()))])
}

/// Runs `reachable` on `args` (the words after the command) from `cwd` through `xiu_command` and returns the exit
/// code. `_glyphs` is unused: the `✗` lines carry a literal `✗`.
pub fn reachable_command(
    server: &cli_support_requests::Server,
    args: &[String],
    cwd: &Path,
    _glyphs: &Glyphs,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    xiu_command(server, &FORM, args, cwd, out, err)
}
