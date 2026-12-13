//! `GrepCliArgs`: the parsed `<program> grep` command line (fork grep-command.ts `ParsedArgs`).

/// The one pattern and the options given after `grep`; an option not given is `None` or `false`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct GrepCliArgs {
    pub pattern: String,
    /// `--in`: the indexed path prefix the search is limited to.
    pub in_prefix: Option<String>,
    pub fixed: bool,
    pub ignore_case: bool,
    /// `--strict`: name-matched calls left out of the in-edge counts.
    pub strict: bool,
    pub json: bool,
    /// `-p|--path`: the project root, as given (resolved against the working directory later).
    pub project_path: Option<String>,
}
