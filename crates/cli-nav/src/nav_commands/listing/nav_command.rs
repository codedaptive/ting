//! Injectable dispatch for CLI navigation through the machine server.

use super::super::support::{nav_command_help, nav_error, nav_start, parse_nav_args};
use super::super::{ask_nav_server, nav_command_form};
use super::{node_args, node_text_answer};
use ::cli_support::Glyphs;
use ::shared::PROGRAM_NAME;
use std::io::Write;
use std::path::Path;

pub fn nav_command(
    command: &str,
    args: &[String],
    cwd: &Path,
    glyphs: &Glyphs,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Option<i32> {
    if matches!(command, "implementations" | "cycles") {
        return None;
    }
    let (declarations, positional_limit, failure) = nav_command_form(command)?;
    let options = match parse_nav_args(command, args, declarations, positional_limit) {
        Ok(options) => options,
        Err(message) => {
            let _ = writeln!(err, "{message}");
            return Some(1);
        }
    };
    if options.options.contains_key("--help") {
        return Some(match write!(out, "{}", nav_command_help(command)) {
            Ok(()) => 0,
            Err(error) => nav_error(glyphs, err, &format!("{failure}: {error}")),
        });
    }
    if command == "query" && options.positionals.is_empty() {
        let _ = writeln!(err, "error: missing required argument 'search'");
        return Some(1);
    }
    let handler_args = node_args(&options);
    if command == "node"
        && !handler_args.contains_key("file")
        && !handler_args.contains_key("symbol")
    {
        return Some(nav_error(glyphs, err, &format!(
            "Pass a symbol name (e.g. '{PROGRAM_NAME} node parseToken') or a file (e.g. '{PROGRAM_NAME} node -f src/auth.ts', or '{PROGRAM_NAME} node src/auth.ts')."
        )));
    }
    let json = command == "node" && options.options.contains_key("--json");
    let json_file = handler_args.get("file").and_then(|file| file.as_str());
    if json
        && (json_file.is_none()
            || handler_args.contains_key("symbol")
            || !options.options.contains_key("--symbols-only"))
    {
        return Some(nav_error(
            glyphs,
            err,
            "--json lists a file's symbols: pass --file <path> with --symbols-only.",
        ));
    }
    let start = nav_start(options.options.get("--path").map(String::as_str), cwd);
    let text = !options.options.contains_key("--json");
    match command {
        "node" if text => Some(node_text_answer(&options, &start, glyphs, out, err)),
        _ => Some(ask_nav_server(command, args, &start, cwd, glyphs, out, err)),
    }
}
