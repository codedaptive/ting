pub(crate) const GREP_OPTIONS: [(&str, &str); 8] = [
    ("--in <path>", "Repo-relative path prefix to search under, e.g. \"src/db\""),
    ("--fixed", "Treat the pattern as a literal string, not a regex"),
    ("-i, --ignore-case", "Case-insensitive match"),
    ("--strict", "Leave name-matched (questionable) incoming calls out of the in-edge counts and ranking"),
    ("--json", "Print the structured result as JSON instead of text"),
    ("--limit <n>", "Most hits to show (default: 300)"),
    ("-p, --path <path>", "Project root to search (default: the nearest indexed project at or above the current directory)"),
    ("-h, --help", "display help for command"),
];
