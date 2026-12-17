//! The program's top-level help text.

use crate::commander_help_item::commander_help_item;
use shared::PROGRAM_NAME;

/// The global options, as (term, description), in the fork's order (codegraph-ours 4fdda779,
/// src/bin/codegraph.ts: `.version`, the two `--color` options, then commander's own help option).
const OPTIONS: [(&str, &str); 4] = [
    ("-V, --version", "output the version number"),
    ("--color", "force ANSI colors even when stdout is not a TTY"),
    ("--no-color", "disable ANSI colors (NO_COLOR env is also honored)"),
    ("-h, --help", "display help for command"),
];

/// The commands Ting builds, as (term, description), in the order the fork registers them and with its
/// description strings (codegraph-ours 4fdda779: src/bin/codegraph.ts and its host, queries, blast, orphans and
/// resolution extensions), saying Ting, `.ccting/` and the bare MCP tool names where the fork names itself, then Ting's own Xiu commands (symbol, symbols-in, changed, parse-check, references,
/// reachable, orphaned-by, module-path, imports, inline-check), install and uninstall; commander's own
/// `help [command]` comes last. The suspects row carries the spec's sentence that edge confidence is a ranking, not
/// a probability, in place of the fork's ranking phrase.
/// A description's `{program}` is replaced by `PROGRAM_NAME` when the help is printed.
pub(crate) const COMMANDS: [(&str, &str); 39] = [
    (
        "init [options] [path]",
        "Initialize Ting in a project directory and build the initial index",
    ),
    ("uninit [options] [path]", "Remove Ting from a project (deletes .ccting/ directory)"),
    ("index [options] [path]", "Rebuild the full index from scratch (same result as a fresh init)"),
    ("sync [options] [path]", "Sync changes since last index"),
    ("status [options] [path]", "Show index status and statistics"),
    ("query [options] <search>", "Search for symbols in the codebase"),
    (
        "explore [options] <query...>",
        "Explore an area: relevant symbols' source + call paths in one shot (same output as the \
         explore MCP tool)",
    ),
    (
        "context [options] <task...>",
        "Build context for a task: relevant symbols, relationships, and code blocks",
    ),
    (
        "node [options] [name]",
        "One symbol's source + caller/callee trail, or read a file with line numbers + dependents \
         (same output as the node MCP tool)",
    ),
    ("files [options]", "Show project file structure from the index"),
    ("tests [options]", "List indexed test files and levels"),
    (
        "daemon|daemons [options]",
        "Show the running Ting MCP server (one per machine) and optionally stop it",
    ),
    ("unlock [path]", "Remove a stale lock file that is blocking indexing"),
    ("callers [options] <symbol>", "Find all functions/methods that call a specific symbol"),
    ("callees [options] <symbol>", "Find all functions/methods called by a specific symbol"),
    ("impact [options] <symbol>", "Analyze what code is affected by changing a symbol"),
    (
        "implementations [options] <symbol>",
        "List the types that implement or extend a trait, interface or class",
    ),
    ("affected [options] [files...]", "Find test files affected by changed source files"),
    ("cycles [options] [path]", "List circular imports between files (exits 1 when there are any)"),
    ("version", "Print the installed Ting version (also: -v, --version)"),
    (
        "checkpoint [options] [path]",
        "Show the workspace state the index reflects (git HEAD, uncommitted-change hash, files \
         pending); exit 0 fresh, 3 not fresh",
    ),
    ("project", "List, seed, pin, unpin or unregister the projects Ting manages"),
    (
        "grep [options] <pattern>",
        "Search every indexed file, with each hit grouped under its enclosing symbol and the \
         groups ranked by incoming edges",
    ),
    (
        "blast [options]",
        "List the symbols and files that depend on the lines changed since a base ref, grouped by \
         directory",
    ),
    (
        "orphans [options]",
        "List the symbols added since the merge base of a base ref and HEAD with no callers found",
    ),
    (
        "suspects [options]",
        "List call edges the resolver bound by name only (std-collision (Rust and Swift), \
         missing-import, several-definitions, low-confidence). Edge confidence is a ranking of how \
         the edge was bound, not a probability.",
    ),
    (
        "symbol [options] <symbol>",
        "One symbol's place, byte span, file hash and source, by id or name (same answer as the \
         symbol MCP tool)",
    ),
    (
        "symbols-in [options] <file>",
        "Every symbol of one file with its lines and byte spans, and the file's hash (same answer \
         as the symbols_in MCP tool)",
    ),
    (
        "changed [options] <paths...>",
        "Re-read changed files into the index now and list the paths accepted and refused (same \
         answer as the changed MCP tool)",
    ),
    (
        "parse-check [options] <path>",
        "Check whether the text on stdin parses as the given file, and where each error is (same \
         answer as the parse_check MCP tool)",
    ),
    (
        "references [options] <symbol>",
        "Every place where one symbol's own name is written, so that replacing each span renames it \
         (same answer as the references MCP tool)",
    ),
    (
        "reachable [options] <symbol>",
        "Who reaches one symbol: each use the index counts, and whether a caller may sit outside this \
         folder (same answer as the reachable MCP tool)",
    ),
    (
        "orphaned-by [options] <symbols...>",
        "Which further symbols deleting a set of symbols would leave unreached (same answer as the \
         orphaned_by MCP tool)",
    ),
    (
        "module-path [options] <file> <language>",
        "How other files name one file's items (same answer as the module_path MCP tool)",
    ),
    (
        "imports [options] <file>",
        "Each import statement in one file, at any depth, in order (same answer as the \
         imports MCP tool)",
    ),
    (
        "inline-check [options] <symbol>",
        "Whether one function or method can be inlined (same answer as the inline_check MCP \
         tool)",
    ),
    (
        "install [options]",
        "Place the {program} binary in ~/.local/bin and wire it into the detected harnesses",
    ),
    ("uninstall [options]", "Remove exactly what install placed"),
    ("help [command]", "display help for command"),
];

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
