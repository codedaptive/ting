//! `<program> suspects`: the call edges the resolver bound by name only (fork resolution/extension.ts
//! `registerSuspectsCommand`), answered by the machine server's `suspects` (server spec rule 39).

use cli_host_validation::parse_suspects_cli_args;
use cli_host_validation::suspects_handler_args;
use cli_host_replies::write_suspects_result;
use cli_support_requests::ask_server_tool;
use server_host_exchange::ControlFailure;
use cli_support_terminal::Glyphs;
use ::shared_paths::resolve_path;
use ::shared::PROGRAM_NAME;
use std::io::Write;
use std::path::Path;

/// Commander's help after the usage line, in its 80-column layout.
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

/// Runs `suspects` on `args` (the words after the command) from `cwd` and returns the exit code. In order: the
/// arguments are parsed; a help option read as a switch prints the help on `out` and returns 0; `--limit` then
/// `--edges` are checked, before the server is contacted; then the server runs `suspects` on the nearest
/// initialized index at or above `--path` (default `cwd`), and none is reported as no index at all. No `projectPath`
/// is sent: the server sets it to the index root it picks, so its call guard admits it under the anchor of the same
/// root and its worktree check finds no mismatch to prepend a notice for. The server's answer already carries the
/// partial-index sign for a partial folder. 0 with the report on `out`; 1 with the first failure's line on `err`.
/// `_glyphs` is unused: the lines carry a literal `✗`.
pub fn suspects_command(
    server: &cli_support_requests::Server,
    args: &[String],
    cwd: &Path,
    _glyphs: &Glyphs,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    // Commander answers a help option that no earlier option takes as its value, before it reports an unknown
    // option or extra arguments: the parser leaves those errors out when it reads one.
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
        ask_server_tool(server, &env, "suspects", suspects_handler_args(&parsed)?, &start, err)
            .map(|(result, _)| Some((result, parsed.json)))
            .map_err(|failure| match failure {
                ControlFailure::NotInitialized => no_index,
                ControlFailure::Failed(why) => format!("✗ suspects failed: {why}"),
            })
    });
    match asked {
        Ok(None) => match write!(out, "Usage: {PROGRAM_NAME} suspects [options]\n\n{SUSPECTS_HELP}") {
            Ok(()) => 0,
            Err(error) => {
                let _ = writeln!(err, "✗ suspects failed: {error}");
                1
            }
        },
        Ok(Some((result, json))) => write_suspects_result(&result, json, out, err),
        Err(line) => {
            let _ = writeln!(err, "{line}");
            1
        }
    }
}
