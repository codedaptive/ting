//! `StatusArgs`: the parsed `status` command line.

/// The `status` options: the optional project path and whether to print JSON.
#[derive(Debug, Default, PartialEq)]
pub(crate) struct StatusArgs {
    /// The one positional argument, if given.
    pub path: Option<String>,
    /// `-j` / `--json`: one JSON line instead of the text report.
    pub json: bool,
}
