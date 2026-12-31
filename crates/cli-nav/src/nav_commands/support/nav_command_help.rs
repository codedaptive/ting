use ::shared::PROGRAM_NAME;

pub(crate) fn nav_command_help(command: &str) -> String {
    let (argument, description, options) = match command {
        "node" => (
            " [name]",
            "One symbol's source + caller/callee trail, or read a file with line numbers +\n\
             dependents (same output as the node MCP tool)",
            "  -p, --path <path>  Project path\n\
             \x20 -f, --file <file>  Treat as file mode (or disambiguate a symbol to this file)\n\
             \x20 --offset <number>  File mode: 1-based start line\n\
             \x20 --limit <number>   File mode: maximum lines\n\
             \x20 --symbols-only     File mode: just the symbol map + dependents\n\
             \x20 -h, --help         display help for command\n",
        ),
        "tests" => (
            "",
            "List indexed test files and levels",
            "  -p, --path <path>  Project path\n\
             \x20 --level <word>     Keep only this declared level\n\
             \x20 -j, --json         Output as JSON\n\
             \x20 -h, --help         display help for command\n",
        ),
        "files" => (
            "",
            "Show project file structure from the index",
            "  -p, --path <path>     Project path\n\
             \x20 --filter <dir>        Filter to files under this directory\n\
             \x20 --pattern <glob>      Filter files matching this glob pattern\n\
             \x20 --format <format>     Output format (tree, flat, grouped) (default: \"tree\")\n\
             \x20 --max-depth <number>  Maximum directory depth for tree format\n\
             \x20 --no-metadata         Hide file metadata (language, symbol count)\n\
             \x20 -j, --json            Output as JSON\n\
             \x20 -h, --help            display help for command\n",
        ),
        "callers" | "callees" => (
            " <symbol>",
            if command == "callers" {
                "Find all functions/methods that call a specific symbol"
            } else {
                "Find all functions/methods called by a specific symbol"
            },
            "  -p, --path <path>     Project path\n\
             \x20 -f, --file <path>     Narrow definitions by file path or suffix (no match:\n\
             \x20                       show all with a note)\n\
             \x20 -l, --limit <number>  Maximum results per definition (also caps the JSON\n\
             \x20                       union) (default: \"20\")\n\
             \x20 -j, --json            Output as JSON\n\
             \x20 -h, --help            display help for command\n",
        ),
        "impact" => (
            " <symbol>",
            "Analyze what code is affected by changing a symbol\n\n\
             Edge confidence is a ranking of how the edge was bound, not a probability.",
            "  -p, --path <path>     Project path\n\
             \x20 -f, --file <path>     Narrow definitions by file path or suffix (no match:\n\
             \x20                       show all with a note)\n\
             \x20 -d, --depth <number>  Traversal depth (default: \"2\")\n\
             \x20 -j, --json            Output as JSON\n\
             \x20 -h, --help            display help for command\n",
        ),
        "query" => (
            " <search>",
            "Search for symbols in the codebase",
            "  -p, --path <path>     Project path\n\
             \x20 -l, --limit <number>  Maximum results (default: \"10\")\n\
             \x20 -k, --kind <kind>     Filter by node kind (function, class, etc.)\n\
             \x20 -j, --json            Output as JSON\n\
             \x20 -h, --help            display help for command\n",
        ),
        _ => return String::new(),
    };
    let savings = if matches!(command, "node" | "query" | "callers") {
        format!("\n\nTokens saved: when the line is on, a text answer opens with\n\
                `[ccting] saved ≈ N tokens (estimate)`, an estimate of the reading it replaced\n\
                (the files holding the symbols it shows, at characters / 4, less the answer).\n\
                It is off by default; `savings_line = true` in ~/.config/ccting/config.toml,\n\
                CCTING_TOKENS_SAVED=1 or a session key turns it on.\n\
                --json carries the numbers in `saved`. Every estimate is logged to\n\
                ~/.local/state/ccting/savings.jsonl; `{PROGRAM_NAME} stats` sums them.")
    } else {
        String::new()
    };
    format!("Usage: {PROGRAM_NAME} {command} [options]{argument}\n\n{description}{savings}\n\nOptions:\n{options}")
}
