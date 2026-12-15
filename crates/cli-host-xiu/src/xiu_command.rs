//! `xiu_command`: one Xiu command run from the working directory, the body every Xiu command but `parse-check`
//! shares.
//!
//! It needs the real machine server, so it is owed no unit test (rule 11). Its refusals are `parse_xiu_cli_args`',
//! tested there and, for each command's missing operand, through the command's function, as is each command's
//! help; its answers need a real server, which the integration tests in crates/tessera/tests/cli/xiu_commands.rs,
//! crates/tessera/tests/server/xiu_part_b.rs and crates/tessera/tests/server/xiu_part_c.rs run.

use cli_host_forms::ask_tool_form;
use super::parse_xiu_cli_args::parse_xiu_cli_args;
use super::write_xiu_answer::write_xiu_answer;
use super::xiu_form::XiuForm;
use super::xiu_help::xiu_help;
use ::shared_paths::resolve_path;
use std::io::Write;
use std::path::Path;

/// Runs `form` on `args` (the words after the command) from `cwd` and returns the exit code. A refusal of the
/// arguments is its one `error:` line on `err`, exit 1, before any server contact. A `-h, --help` read as a switch
/// writes `xiu_help` of `form.command` on `out`, exit 0, with no server contact; a failed write is
/// `✗ <command> failed: <error>` on `err`, exit 1. Otherwise the machine server answers `form.tool` with
/// `form.tool_args` of the operands for `--path` (default `cwd`) from the nearest index (`ask_tool_form`), and
/// `write_xiu_answer` writes the answer; a failed call is its `✗` line on `err`, exit 1.
pub(crate) fn xiu_command(
    server: &cli_support_requests::Server,
    form: &XiuForm,
    args: &[String],
    cwd: &Path,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    let parsed = match parse_xiu_cli_args(form, args) {
        Ok(parsed) => parsed,
        Err(line) => {
            let _ = writeln!(err, "{line}");
            return 1;
        }
    };
    if parsed.help {
        return xiu_help(form.command, out, err);
    }
    let start = resolve_path(cwd, Path::new(parsed.path.as_deref().unwrap_or(".")));
    match ask_tool_form(server, form.tool, (form.tool_args)(&parsed.operands), &start, err) {
        Ok(result) => write_xiu_answer(&result, parsed.json, &form.render, out, err),
        Err(line) => {
            let _ = writeln!(err, "{line}");
            1
        }
    }
}
