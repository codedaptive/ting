//! `<program> parse-check <path>`: whether stdin's text parses as the file at `<path>` would
//! (`parse_check`).
//!
//! Owed no unit test for its server answers: the integration test `zit_xiu_parse_check_reports_stdin_content` in
//! crates/tessera/tests/cli/xiu_commands.rs runs them.

use cli_host_forms::ask_tool_form;
use super::parse_xiu_cli_args::parse_xiu_cli_args;
use cli_host_render::render_parse_check_text;
use super::write_xiu_answer::write_xiu_answer;
use super::xiu_form::XiuForm;
use super::xiu_help::xiu_help;
use ::cli_support_terminal::Glyphs;
use ::shared_paths::resolve_path;
use serde_json::{Map, Value};
use std::io::{Read, Write};
use std::path::Path;

const FORM: XiuForm = XiuForm {
    command: "parse-check",
    tool: "parse_check",
    operands: &["path"],
    variadic: false,
    tool_args,
    render: render_parse_check_text,
};

/// `{"path": <the operand as typed>}`.
fn tool_args(operands: &[String]) -> Map<String, Value> {
    Map::from_iter([("path".to_string(), Value::from(operands.first().cloned()))])
}

/// Runs `parse-check` on `args` (the words after the command) from `cwd` and returns the exit code. A refusal of
/// the arguments is its one `error:` line on `err`, exit 1, before stdin is read. A `-h, --help` read as a switch
/// writes parse-check's help on `out` (`xiu_help`), exit 0, also before stdin is read; a failed write is
/// `✗ parse-check failed: <error>` on `err`, exit 1. Otherwise all of stdin is read and
/// decoded as UTF-8, invalid bytes as U+FFFD; a failed read is `✗ cannot read stdin: <error>` on `err`, exit 1.
/// Both come before any server contact. The machine server then answers `parse_check` with the path and
/// that text as `content`, for `--path` (default `cwd`), with the nearest initialized index at or above it picked
/// as the root (`ask_tool_form`; none there is its no-index line); a failed call is
/// its `✗` line on `err`, exit 1. `write_xiu_answer` writes the answer, its text form prefixed with the path as
/// typed and two spaces. `_glyphs` is unused: the `✗` lines carry a literal `✗`.
pub fn parse_check_command(
    server: &cli_support_requests::Server,
    args: &[String],
    cwd: &Path,
    _glyphs: &Glyphs,
    stdin: &mut dyn Read,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    let parsed = match parse_xiu_cli_args(&FORM, args) {
        Ok(parsed) => parsed,
        Err(line) => {
            let _ = writeln!(err, "{line}");
            return 1;
        }
    };
    if parsed.help {
        return xiu_help(FORM.command, out, err);
    }
    let mut bytes = Vec::new();
    if let Err(error) = stdin.read_to_end(&mut bytes) {
        let _ = writeln!(err, "✗ cannot read stdin: {error}");
        return 1;
    }
    let start = resolve_path(cwd, Path::new(parsed.path.as_deref().unwrap_or(".")));
    let mut arguments = (FORM.tool_args)(&parsed.operands);
    arguments.insert("content".to_string(), Value::String(String::from_utf8_lossy(&bytes).into_owned()));
    let operand = &parsed.operands[0];
    match ask_tool_form(server, FORM.tool, arguments, &start, err) {
        Ok(result) => {
            let render = |answer: &Value| format!("{operand}  {}", (FORM.render)(answer));
            write_xiu_answer(&result, parsed.json, &render, out, err)
        }
        Err(line) => {
            let _ = writeln!(err, "{line}");
            1
        }
    }
}
