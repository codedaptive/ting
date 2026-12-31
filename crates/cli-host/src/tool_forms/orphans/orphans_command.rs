use super::super::ask_tool_form::ask_tool_form;
use crate::tool_forms::command_help;
use super::super::write_tool_form_result::write_tool_form_result;
use super::orphans_answer::orphans_answer;
use super::orphans_options::ORPHANS_OPTIONS;
use super::orphans_tool_args::orphans_tool_args;
use super::parse_orphans_cli_args::parse_orphans_cli_args;
use ::cli_support::{write_building_answer, write_lineage_guidance, CalledTool, Glyphs};
use ::shared::git::resolve_path;
use ::tool_orphans::orphans::base_required;
use std::io::Write;
use std::path::Path;

pub fn orphans_command(
    args: &[String],
    cwd: &Path,
    _glyphs: &Glyphs,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    let parsed = match parse_orphans_cli_args(args) {
        Ok(None) => return command_help("orphans", &ORPHANS_OPTIONS, out, err),
        Ok(Some(parsed)) => parsed,
        Err(line) => {
            let _ = writeln!(err, "{line}");
            return 1;
        }
    };
    if let Some(line) = base_required(parsed.base.as_deref()) {
        let _ = writeln!(err, "{line}");
        return 1;
    }
    let start = resolve_path(cwd, Path::new(parsed.path.as_deref().unwrap_or(".")));
    match ask_tool_form("orphans", orphans_tool_args(&parsed), &start, err) {
        Ok(CalledTool { guidance: Some(text), .. }) => {
            write_lineage_guidance(&text, parsed.json, out).unwrap_or(1)
        }
        Ok(CalledTool { building: Some(root), queue_place, .. }) => {
            write_building_answer(&root, queue_place, parsed.json, out).unwrap_or(1)
        }
        Ok(CalledTool { result, .. }) => write_tool_form_result(&orphans_answer(result), parsed.json, out, err),
        Err(line) => {
            let _ = writeln!(err, "{line}");
            1
        }
    }
}
