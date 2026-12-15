use cli_host_forms::ask_tool_form;
use cli_host_forms::command_help;
use cli_host_replies::write_tool_form_result;
use super::orphans_answer::orphans_answer;
use cli_host_validation::ORPHANS_OPTIONS;
use cli_host_validation::orphans_tool_args;
use cli_host_validation::parse_orphans_cli_args;
use ::cli_support_terminal::Glyphs;
use ::shared_paths::resolve_path;
use ::tool_orphans_run::base_required;
use std::io::Write;
use std::path::Path;

pub fn orphans_command(
    server: &cli_support_requests::Server,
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
    match ask_tool_form(server, "orphans", orphans_tool_args(&parsed), &start, err) {
        Ok(result) => write_tool_form_result(&orphans_answer(result), parsed.json, out, err),
        Err(line) => {
            let _ = writeln!(err, "{line}");
            1
        }
    }
}
