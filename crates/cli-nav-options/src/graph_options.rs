//! Graph command declarations shared by parsing and dispatch.

/// Callers and callees share options; impact replaces the limit with traversal depth.
pub(crate) fn graph_options(command: &str) -> &'static [&'static str] {
    match command {
        "impact" => &[
            "-p, --path <path>",
            "-f, --file <path>",
            "-d, --depth <number>",
            "-j, --json",
        ],
        _ => &[
            "-p, --path <path>",
            "-f, --file <path>",
            "-l, --limit <number>",
            "-j, --json",
        ],
    }
}
