use super::parse_suspects_cli_args::parse_suspects_cli_args;
use super::suspects_handler_args::suspects_handler_args;
use super::write_suspects_result::write_suspects_result;
use ::cli_support::{ask_server_tool, write_building_answer, write_lineage_guidance, CalledTool, ControlFailure, Glyphs};
use ::shared::git::resolve_path;
use ::shared::PROGRAM_NAME;
use std::io::Write;
use std::path::Path;

const SUSPECTS_HELP: &str =
    "List call edges the resolver bound by name only (std-collision (Rust and Swift),\n\
    missing-import, several-definitions, low-confidence)\n\n\
    Edge confidence is a ranking of how the edge was bound, not a probability.\n\n\
    Options:\n\
    \x20 -p, --path <path>    Project path (default: the nearest indexed project at or\n\
    \x20                      above the current directory)\n\
    \x20 --json               Print { version: 1, suspects } as JSON\n\
    \x20 -l, --limit <n|all>  How many targets to list, or \"all\" (default: 50)\n\
    \x20 -e, --edges <n>      Sample edges listed per target (default: 5)\n\
    \x20 -h, --help           display help for command\n";

pub fn suspects_command(
    args: &[String],
    cwd: &Path,
    _glyphs: &Glyphs,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    let asked = parse_suspects_cli_args(args).and_then(|parsed| {
        if parsed.help {
            return Ok(None);
        }
        let start = resolve_path(cwd, Path::new(parsed.path.as_deref().unwrap_or(".")));
        let no_index = format!(
            "✗ No Ting index at or above {}. Run `{PROGRAM_NAME} init` in the project first.",
            start.display()
        );
        let env = |name: &str| std::env::var(name).ok();
        ask_server_tool(&env, "suspects", suspects_handler_args(&parsed)?, &start, err)
            .map(|called| Some((called, parsed.json)))
            .map_err(|failure| match failure {
                ControlFailure::NotInitialized | ControlFailure::NotInitializedWithUnreadLineage => no_index,
                ControlFailure::Failed(why) => format!("✗ suspects failed: {why}"),
            })
    });
    match asked {
        Ok(Some((CalledTool { guidance: Some(text), .. }, json))) => {
            write_lineage_guidance(&text, json, out).unwrap_or(1)
        }
        Ok(None) => match write!(out, "Usage: {PROGRAM_NAME} suspects [options]\n\n{SUSPECTS_HELP}") {
            Ok(()) => 0,
            Err(error) => {
                let _ = writeln!(err, "✗ suspects failed: {error}");
                1
            }
        },
        Ok(Some((CalledTool { building: Some(root), queue_place, .. }, json))) => {
            write_building_answer(&root, queue_place, json, out).unwrap_or(1)
        }
        Ok(Some((CalledTool { result, .. }, json))) => write_suspects_result(&result, json, out, err),
        Err(line) => {
            let _ = writeln!(err, "{line}");
            1
        }
    }
}
