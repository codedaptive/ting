//! `OrphansCliArgs`: the parsed `<program> orphans` command line (fork orphans/extension.ts:41-43, its three
//! options).

/// The options given after `orphans`, values as typed; `None` or `false` when absent.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct OrphansCliArgs {
    /// `-b|--base`: the ref whose merge base with HEAD the additions are counted from.
    pub base: Option<String>,
    pub json: bool,
    /// `-p|--path`: where the index is looked for, resolved against the working directory.
    pub path: Option<String>,
}
