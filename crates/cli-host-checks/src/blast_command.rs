use cli_host_forms::ask_tool_form;
use cli_host_forms::command_help;
use cli_host_replies::write_tool_form_result;
use cli_host_validation::BLAST_OPTIONS;
use cli_host_validation::blast_handler_args;
use cli_host_validation::parse_blast_argv;
use cli_host_validation::blast_asks_help;
use ::cli_support_terminal::Glyphs;
use ::shared_paths::resolve_path;
use std::io::Write;
use std::path::Path;

pub fn blast_command(
    server: &cli_support_requests::Server,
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
    match ask_tool_form(server, "blast", blast_handler_args(&parsed), &start, err) {
        Ok(result) => write_tool_form_result(&result, parsed.format.as_deref() == Some("json"), out, err),
        Err(line) => {
            let _ = writeln!(err, "{line}");
            1
        }
    }
}
