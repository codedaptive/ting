//! The program's top-level help text.

use super::commander_help_item::commander_help_item;
use shared::PROGRAM_NAME;

/// The global options, as (term, description), in the fork's order (codegraph-ours 4fdda779,
/// src/bin/codegraph.ts: `.version`, the two `--color` options, then commander's own help option).
const OPTIONS: [(&str, &str); 4] = [
    ("-V, --version", "output the version number"),
    ("--color", "force ANSI colors even when stdout is not a TTY"),
    ("--no-color", "disable ANSI colors (NO_COLOR env is also honored)"),
    ("-h, --help", "display help for command"),
];

mod commands;
pub(crate) use commands::COMMANDS;

/// The program help as commander prints it to a stdout that is not a TTY (help width 80): the usage line, the
/// description, then the options and the commands, every term padded to the longest term of both sections. It
/// lists the commands Ting builds: the fork's telemetry and upgrade rows are left out, and its serve and
/// prompt-hook commands are hidden there. There is no ui command, so nothing is hidden for ui. The text ends in one
/// "\n"; the caller prints it with no added newline.
pub fn program_help() -> String {
    let term_width = OPTIONS
        .iter()
        .chain(COMMANDS.iter())
        .map(|(term, _)| term.chars().count())
        .max()
        .unwrap_or(0);
    let rows = |table: &[(&str, &str)]| -> String {
        table
            .iter()
            .map(|(term, description)| {
                commander_help_item(term, term_width, &description.replace("{program}", PROGRAM_NAME))
            })
            .collect()
    };
    format!(
        "Usage: {PROGRAM_NAME} [options] [command]\n\n\
         Code intelligence and knowledge graph for any codebase\n\n\
         Options:\n{}\nCommands:\n{}",
        rows(&OPTIONS),
        rows(&COMMANDS),
    )
}
