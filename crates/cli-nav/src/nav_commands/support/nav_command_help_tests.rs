// codechi:test zut
//! Commander's help for each navigation command, from the fork's declarations at f2b04c92 (query at 4fdda779 is
//! 1493-1498, unchanged): query `codegraph.ts:1371-1376`, node
//! 1750-1756, files 1824-1832, callers/callees 2427-2434, impact 2565-2570, without `--fresh`/`--checkpoint`
//! (left out of this port). Commander 14's documented layout supplies usage, description, `Options:` and help last.

use super::nav_command_help;
use ::shared::PROGRAM_NAME;

fn expected(text: &str) -> String {
    text.replacen("Usage: P ", &format!("Usage: {PROGRAM_NAME} "), 1)
}

#[test]
fn callers_and_callees_list_path_file_limit_json_and_help() {
    // commander 14 documented behaviour (inferred, not in the fork): the flag column is padded to the longest flag
    // plus two, a default prints as ` (default: "20")`, and a description is wrapped at 80 columns with its
    // continuation under the description column.
    let body = "\n\nOptions:\n\
        \x20 -p, --path <path>     Project path\n\
        \x20 -f, --file <path>     Narrow definitions by file path or suffix (no match:\n\
        \x20                       show all with a note)\n\
        \x20 -l, --limit <number>  Maximum results per definition (also caps the JSON\n\
        \x20                       union) (default: \"20\")\n\
        \x20 -j, --json            Output as JSON\n\
        \x20 -h, --help            display help for command\n";
    assert_eq!(
        nav_command_help("callers"),
        expected(&format!("Usage: P callers [options] <symbol>\n\nFind all functions/methods that call a specific symbol{body}"))
    );
    assert_eq!(
        nav_command_help("callees"),
        expected(&format!("Usage: P callees [options] <symbol>\n\nFind all functions/methods called by a specific symbol{body}"))
    );
}

#[test]
fn impact_lists_a_depth_with_its_default() {
    // commander 14 documented behaviour (inferred, not in the fork): padding, default and wrapping as above. The
    // edge-confidence paragraph is SPEC-ting-server rule 51's one line, not the fork's.
    assert_eq!(
        nav_command_help("impact"),
        expected(
            "Usage: P impact [options] <symbol>\n\nAnalyze what code is affected by changing a symbol\n\n\
             Edge confidence is a ranking of how the edge was bound, not a probability.\n\nOptions:\n\
             \x20 -p, --path <path>     Project path\n\
             \x20 -f, --file <path>     Narrow definitions by file path or suffix (no match:\n\
             \x20                       show all with a note)\n\
             \x20 -d, --depth <number>  Traversal depth (default: \"2\")\n\
             \x20 -j, --json            Output as JSON\n\
             \x20 -h, --help            display help for command\n"
        )
    );
}

#[test]
fn node_has_an_optional_name_and_a_wrapped_description() {
    // commander 14 documented behaviour (inferred, not in the fork): `[name]` in the usage for an optional argument,
    // the command description wrapped at 80 columns, no Arguments section when no argument has a description.
    assert_eq!(
        nav_command_help("node"),
        expected(
            "Usage: P node [options] [name]\n\n\
             One symbol's source + caller/callee trail, or read a file with line numbers +\n\
             dependents (same output as the node MCP tool)\n\nOptions:\n\
             \x20 -p, --path <path>  Project path\n\
             \x20 -f, --file <file>  Treat as file mode (or disambiguate a symbol to this file)\n\
             \x20 --offset <number>  File mode: 1-based start line\n\
             \x20 --limit <number>   File mode: maximum lines\n\
             \x20 --symbols-only     File mode: just the symbol map + dependents\n\
             \x20 -h, --help         display help for command\n"
        )
    );
}

#[test]
fn files_has_no_argument_and_lists_the_negated_metadata_flag_as_declared() {
    // commander 14 documented behaviour (inferred, not in the fork): no argument means no usage argument; a `--no-`
    // flag shows no default.
    assert_eq!(
        nav_command_help("files"),
        expected(
            "Usage: P files [options]\n\nShow project file structure from the index\n\nOptions:\n\
             \x20 -p, --path <path>     Project path\n\
             \x20 --filter <dir>        Filter to files under this directory\n\
             \x20 --pattern <glob>      Filter files matching this glob pattern\n\
             \x20 --format <format>     Output format (tree, flat, grouped) (default: \"tree\")\n\
             \x20 --max-depth <number>  Maximum directory depth for tree format\n\
             \x20 --no-metadata         Hide file metadata (language, symbol count)\n\
             \x20 -j, --json            Output as JSON\n\
             \x20 -h, --help            display help for command\n"
        )
    );
}

#[test]
fn query_lists_path_limit_kind_and_json() {
    // commander 14 documented behaviour (inferred, not in the fork): padding and default as above.
    assert_eq!(
        nav_command_help("query"),
        expected(
            "Usage: P query [options] <search>\n\nSearch for symbols in the codebase\n\nOptions:\n\
             \x20 -p, --path <path>     Project path\n\
             \x20 -l, --limit <number>  Maximum results (default: \"10\")\n\
             \x20 -k, --kind <kind>     Filter by node kind (function, class, etc.)\n\
             \x20 -j, --json            Output as JSON\n\
             \x20 -h, --help            display help for command\n"
        )
    );
}

#[test]
fn no_help_names_the_flags_this_port_leaves_out() {
    for command in ["node", "files", "callers", "callees", "impact", "query"] {
        let help = nav_command_help(command);
        assert!(!help.contains("--fresh") && !help.contains("--checkpoint"), "{command}");
        // Commander 14's documented wrapping (not in the fork) keeps these help lines within 80 columns.
        assert!(help.lines().all(|line| line.chars().count() <= 80), "{command}: {help}");
    }
}
