//! `<program> changed <paths...>`: the named paths re-read into the index now (`changed`).

use cli_host_render::render_changed_text;
use super::xiu_command::xiu_command;
use super::xiu_form::XiuForm;
use ::cli_support_terminal::Glyphs;
use serde_json::{Map, Value};
use std::io::Write;
use std::path::Path;

const FORM: XiuForm = XiuForm {
    command: "changed",
    tool: "changed",
    operands: &["paths"],
    variadic: true,
    tool_args,
    render: render_changed_text,
};

/// `{"paths": [<the operands as typed, in order>]}`.
fn tool_args(operands: &[String]) -> Map<String, Value> {
    Map::from_iter([("paths".to_string(), Value::from(operands.to_vec()))])
}

/// Runs `changed` on `args` (the words after the command) from `cwd` through `xiu_command` and returns the exit
/// code. `_glyphs` is unused: the `✗` lines carry a literal `✗`.
pub fn changed_command(server: &cli_support_requests::Server, args: &[String], cwd: &Path, _glyphs: &Glyphs, out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    xiu_command(server, &FORM, args, cwd, out, err)
}
