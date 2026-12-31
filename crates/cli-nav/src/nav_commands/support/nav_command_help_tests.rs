// codechi:test zut
use super::nav_command_help;
use ::shared::PROGRAM_NAME;

fn expected(text: &str) -> String {
    let savings = format!("\n\nTokens saved: when the line is on, a text answer opens with\n\
        `[ccting] saved ≈ N tokens (estimate)`, an estimate of the reading it replaced\n\
        (the files holding the symbols it shows, at characters / 4, less the answer).\n\
        It is off by default; `savings_line = true` in ~/.config/ccting/config.toml,\n\
        CCTING_TOKENS_SAVED=1 or a session key turns it on.\n\
        --json carries the numbers in `saved`. Every estimate is logged to\n\
        ~/.local/state/ccting/savings.jsonl; `{PROGRAM_NAME} stats` sums them.");
    text.replace("<savings>", &savings).replacen("Usage: P ", &format!("Usage: {PROGRAM_NAME} "), 1)
}

#[test]
fn callers_and_callees_list_path_file_limit_json_and_help() {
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
        expected(&format!("Usage: P callers [options] <symbol>\n\nFind all functions/methods that call a specific symbol<savings>{body}"))
    );
    assert_eq!(
        nav_command_help("callees"),
        expected(&format!("Usage: P callees [options] <symbol>\n\nFind all functions/methods called by a specific symbol{body}"))
    );
}

#[test]
fn impact_lists_a_depth_with_its_default() {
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
    assert_eq!(
        nav_command_help("node"),
        expected(
            "Usage: P node [options] [name]\n\n\
             One symbol's source + caller/callee trail, or read a file with line numbers +\n\
             dependents (same output as the node MCP tool)<savings>\n\nOptions:\n\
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
    assert_eq!(
        nav_command_help("query"),
        expected(
            "Usage: P query [options] <search>\n\nSearch for symbols in the codebase<savings>\n\nOptions:\n\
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
        assert!(help.lines().all(|line| line.chars().count() <= 80), "{command}: {help}");
    }
}
