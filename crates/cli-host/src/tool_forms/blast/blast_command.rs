use super::super::ask_tool_form::ask_tool_form;
use crate::tool_forms::command_help;
use super::super::write_tool_form_result::write_tool_form_result;
use super::blast_options::BLAST_OPTIONS;
use super::blast_handler_args::blast_handler_args;
use super::parse_blast_argv::parse_blast_argv;
use super::blast_asks_help::blast_asks_help;
use ::cli_support::{write_building_answer, write_lineage_guidance, CalledTool, Glyphs};
use ::shared::git::resolve_path;
use std::io::Write;
use std::path::Path;

pub fn blast_command(
    args: &[String],
    cwd: &Path,
    _glyphs: &Glyphs,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    match blast_asks_help(args) {
        Err(line) => {
            let _ = writeln!(err, "{line}");
            return 1;
        }
        Ok(true) => return command_help("blast", &BLAST_OPTIONS, out, err),
        Ok(false) => {}
    }
    let parsed = parse_blast_argv(args);
    if let Some(error) = &parsed.error {
        let _ = writeln!(err, "{error}");
        return 1;
    }
    let start = resolve_path(cwd, Path::new(parsed.path.as_deref().unwrap_or(".")));
    let json = parsed.format.as_deref() == Some("json");
    match ask_tool_form("blast", blast_handler_args(&parsed), &start, err) {
        Ok(CalledTool { guidance: Some(text), .. }) => {
            write_lineage_guidance(&text, json, out).unwrap_or(1)
        }
        Ok(CalledTool { building: Some(root), queue_place, .. }) => {
            write_building_answer(&root, queue_place, json, out).unwrap_or(1)
        }
        Ok(CalledTool { result, .. }) => write_tool_form_result(&result, json, out, err),
        Err(line) => {
            let _ = writeln!(err, "{line}");
            1
        }
    }
}
