//! Help text for the four fork index-maintenance commands.

use ::shared::PROGRAM_NAME;

/// Plain help keeps the pinned command descriptions and flags; the binary name is shared policy.
pub(crate) fn index_command_help(command: &str) -> String {
    let (description, options) = match command {
        "init" => ("Initialize Ting in a project directory and build the initial index",
            "  -i, --index    Deprecated: indexing now runs by default; flag accepted for backward compatibility\n  -f, --force    Initialize even if the path looks like your home directory or a filesystem root\n  -v, --verbose  Show detailed worker lifecycle and memory info\n  -y, --yes      Non-interactive: skip every prompt and take the defaults (for scripts / CI / container bootstraps)"),
        "index" => ("Rebuild the full index from scratch (same result as a fresh init)",
            "  -f, --force    Index even if the path looks like your home directory or a filesystem root\n  -q, --quiet    Suppress progress output\n  -v, --verbose  Show detailed worker lifecycle and memory info"),
        "uninit" => ("Remove Ting's files from this folder's index and keep anything else", "  -f, --force  Skip confirmation prompt"),
        "sync" => ("Sync changes since last index", "  -q, --quiet  Suppress output (for git hooks)"),
        _ => unreachable!("only maintenance commands have this help"),
    };
    format!("Usage: {PROGRAM_NAME} {command} [options] [path]\n\n{description}\n\nOptions:\n{options}\n  -h, --help     display help for command\n")
}
