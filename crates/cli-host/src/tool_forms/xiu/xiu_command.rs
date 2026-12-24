use super::super::ask_tool_form::ask_tool_form;
use super::parse_xiu_cli_args::parse_xiu_cli_args;
use super::write_xiu_answer::write_xiu_answer;
use super::xiu_form::XiuForm;
use super::xiu_help::xiu_help;
use ::cli_support::{write_building_answer, write_lineage_guidance, CalledTool};
use ::shared::git::resolve_path;
use std::io::Write;
use std::path::Path;

pub(crate) fn xiu_command(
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
    match ask_tool_form(form.tool, (form.tool_args)(&parsed.operands), &start, err) {
        Ok(CalledTool { guidance: Some(text), .. }) => {
            write_lineage_guidance(&text, parsed.json, out).unwrap_or(1)
        }
        Ok(CalledTool { building: Some(root), queue_place, .. }) => {
            write_building_answer(&root, queue_place, parsed.json, out).unwrap_or(1)
        }
        Ok(CalledTool { result, .. }) => write_xiu_answer(&result, parsed.json, &form.render, out, err),
        Err(line) => {
            let _ = writeln!(err, "{line}");
            1
        }
    }
}
