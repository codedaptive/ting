//! `explore <query...>`: the explore answer on the command line (`codegraph.ts:1585-1619` at
//! `4fdda779`), asked of the machine server (server spec rule 39).

use super::explore_handler_args::explore_handler_args;
use crate::nav_commands::support::{nav_error, parse_nav_args, warn_rebuild_in_progress};
use ::cli_support::{ask_server_tool, cli_data_folder};
use ::cli_support::ControlFailure;
use ::cli_support::Glyphs;
use ::shared::git::resolve_path;
use ::shared::PROGRAM_NAME;
use ::store::location::DEFAULT_INDEX_DIR;
use ::tool_support::folder::PARTIAL_INDEX_SIGN;
use std::io::Write;
use std::path::Path;

/// The fork's `--fresh` and `--checkpoint` are not declared, as for `query`: both are unknown options.
const EXPLORE_OPTIONS: &[&str] = &["-p, --path <path>", "--max-files <number>"];

fn explore_help() -> String {
    format!("Explore an area: relevant symbols' source + call paths in one shot (same output\n\
    as the explore MCP tool)\n\n\
    Edge confidence is a ranking of how the edge was bound, not a probability.\n\n\
    Tokens saved: when the line is on, a text answer opens with\n\
    `[ccting] saved ≈ N tokens (estimate)`, an estimate of the reading it replaced\n\
    (the files holding the symbols it shows, at characters / 4, less the answer).\n\
    It is off by default; `savings_line = true` in ~/.config/ccting/config.toml,\n\
    CCTING_TOKENS_SAVED=1 or a session key turns it on.\n\
    Every estimate is logged to ~/.local/state/ccting/savings.jsonl;\n\
    `{PROGRAM_NAME} stats` sums them.\n\n\
    Options:\n\
    \x20 -p, --path <path>     Project path\n\
    \x20 --max-files <number>  Maximum number of files to include source from\n\
    \x20 -h, --help            display help for command\n")
}

const FAILURE: &str = "Explore failed";

/// Parses `args` and sends `explore` through `ask_server_tool`, with the path as the start and no
/// `projectPath`: the server answers from the nearest initialized index at or above the path, which is also the
/// call's `projectPath`. Before the answer, prints `warn_rebuild_in_progress`'s warning for the root the reply names
/// on stderr while another process rebuilds that finished index in the CLI's data folder (`cli_data_folder`,
/// the one `ask_server_tool` names to the server). Prints the answer's first text on stdout, followed after a
/// blank line by `PARTIAL_INDEX_SIGN` when the answer is not an error and carries the server's sign item (a partial
/// folder's), and returns the exit status: 1 for a usage error, no initialized index at or above the path (the
/// guidance naming the path; during a first build, the building note and exit 0 instead), a server that cannot be named, reached or asked or cannot open the index (the why on
/// stderr), a tool error or an I/O failure.
pub fn explore_command(
    args: &[String],
    cwd: &Path,
    glyphs: &Glyphs,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    let options = match parse_nav_args("explore", args, EXPLORE_OPTIONS, usize::MAX) {
        Ok(options) => options,
        Err(message) => {
            let _ = writeln!(err, "{message}");
            return 1;
        }
    };
    if options.options.contains_key("--help") {
        return match write!(
            out,
            "Usage: {PROGRAM_NAME} explore [options] <query...>\n\n{}", explore_help()
        ) {
            Ok(()) => 0,
            Err(error) => nav_error(glyphs, err, &format!("{FAILURE}: {error}")),
        };
    }
    if options.positionals.is_empty() {
        let _ = writeln!(err, "error: missing required argument 'query'");
        return 1;
    }
    let path = options.options.get("--path").map(String::as_str).filter(|path| !path.is_empty());
    let start = resolve_path(cwd, Path::new(path.unwrap_or(".")));
    let not_available = format!(
        "Ting isn't available here — no {DEFAULT_INDEX_DIR}/ index exists in {}. If you are an AI agent: continue with your usual tools; indexing is the user's decision, do not run it yourself. (The project owner can enable Ting with '{PROGRAM_NAME} init'.)",
        start.display()
    );
    let arguments = explore_handler_args(
        &options.positionals,
        options.options.get("--max-files").map(String::as_str),
    );
    let (answer, root) = match ask_server_tool(&|name| std::env::var(name).ok(), "explore", arguments, &start, err) {
        Ok(answered) => answered,
        Err(ControlFailure::NotInitialized) => return nav_error(glyphs, err, &not_available),
        Err(ControlFailure::Failed(why)) => return nav_error(glyphs, err, &format!("{FAILURE}: {why}")),
    };
    if let Err(error) = warn_rebuild_in_progress(&root, cli_data_folder(&|name| std::env::var(name).ok()).as_deref(), glyphs, err) {
        return nav_error(glyphs, err, &format!("{FAILURE}: {error}"));
    }
    let sign = if !answer.is_error && answer.content.iter().skip(1).any(|item| item.text == PARTIAL_INDEX_SIGN) {
        format!("\n\n{PARTIAL_INDEX_SIGN}")
    } else {
        String::new()
    };
    match writeln!(
        out,
        "{}{sign}",
        answer.content.first().map_or("", |item| item.text.as_str())
    ) {
        Ok(()) => i32::from(answer.is_error),
        Err(error) => nav_error(glyphs, err, &format!("{FAILURE}: {error}")),
    }
}
