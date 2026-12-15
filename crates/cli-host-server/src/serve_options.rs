//! The options of `serve`.

/// What `serve` was given, before any checking beyond the option syntax (`parse_serve_args`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ServeOptions {
    /// `-p, --path <path>`: the session's launch directory, which fixes the repository it answers for; the
    /// working directory when absent. A relative path resolves against the working directory.
    pub path: Option<String>,
    /// `--mcp`: run as the stdio MCP server. Without it `serve` only prints how to use it.
    pub mcp: bool,
    /// `--focus <dir>` values in the order given (repeatable), relative to the repository root.
    pub focus: Vec<String>,
    /// `--no-watch`: accepted for the fork's command line; this server runs no file watcher_policy, so it changes
    /// nothing.
    pub no_watch: bool,
}
