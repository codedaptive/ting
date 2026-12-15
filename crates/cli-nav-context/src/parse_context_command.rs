//! `parse_context_command`: the `context` command's words, read the same way in the CLI and in the server
//! (`codegraph.ts:1630-1652` at `4fdda779`).

use super::context_args::ContextArgs;
use super::context_options::context_options;
use cli_nav_support::{nav_error, parse_nav_args};
use ::cli_support_terminal::Glyphs;
use ::shared::PROGRAM_NAME;
use std::io::Write;

/// The prefix of the command's failure lines.
pub(super) const FAILURE: &str = "Context build failed";

const CONTEXT_OPTIONS: &[&str] = &[
    "-p, --path <path>",
    "-f, --format <format>",
    "-n, --max-nodes <number>",
    "--no-code",
];

/// Commander's help after the usage line, in its 80-column layout: the format's default wraps under the
/// description column.
const CONTEXT_HELP: &str = "Build context for a task: relevant symbols, relationships, and code blocks\n\nOptions:\n\
    \x20 -p, --path <path>         Project path\n\
    \x20 -f, --format <format>     Output format: markdown or json (default:\n\
    \x20                           \"markdown\")\n\
    \x20 -n, --max-nodes <number>  Maximum number of symbols to include\n\
    \x20 --no-code                 Omit code blocks (structure only)\n\
    \x20 -h, --help                display help for command\n";

/// The parsed words, or the exit status once their answer is written: a usage error or a missing task on `err`
/// (1), help on `out` (0), an unknown format or a max-nodes value `parseInt` does not read as at least 1 after the
/// error glyph (1).
pub(super) fn parse_context_command(
    args: &[String],
    glyphs: &Glyphs,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<ContextArgs, i32> {
    let options = parse_nav_args("context", args, CONTEXT_OPTIONS, usize::MAX).map_err(|message| {
        let _ = writeln!(err, "{message}");
        1
    })?;
    if options.options.contains_key("--help") {
        return Err(match write!(out, "Usage: {PROGRAM_NAME} context [options] <task...>\n\n{CONTEXT_HELP}") {
            Ok(()) => 0,
            Err(error) => nav_error(glyphs, err, &format!("{FAILURE}: {error}")),
        });
    }
    if options.positionals.is_empty() {
        let _ = writeln!(err, "error: missing required argument 'task'");
        return Err(1);
    }
    let (json, max_nodes) = context_options(&options).map_err(|message| nav_error(glyphs, err, &message))?;
    Ok(ContextArgs {
        path: options.options.get("--path").cloned(),
        task: options.positionals.join(" "),
        json,
        max_nodes,
        include_code: !options.options.contains_key("--no-code"),
    })
}
