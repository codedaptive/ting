pub const BASE: &str = "-b, --base <ref>";
pub const JSON: &str = "--json";
pub const PATH: &str = "-p, --path <path>";
pub const HELP: &str = "-h, --help";

pub const ORPHANS_OPTIONS: [(&str, &str); 4] = [
    (BASE, "Git ref the branch is compared against, e.g. \"origin/main\" or a tag (required)"),
    (JSON, "Output as JSON"),
    (PATH, "Project path (default: the nearest indexed project at or above the current directory)"),
    (HELP, "display help for command"),
];
