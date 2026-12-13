//! `SuspectsCliArgs`: the parsed `<program> suspects` command line (fork resolution/extension.ts
//! `SuspectsCommandOptions`).

/// The options given after `suspects`, values as typed (checked later); `None` or `false` when absent.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SuspectsCliArgs {
    /// `-p|--path`: where the index is looked for, resolved against the working directory.
    pub path: Option<String>,
    pub json: bool,
    /// `-l|--limit`: how many targets, or `all`.
    pub limit: Option<String>,
    /// `-e|--edges`: sample edges per target.
    pub edges: Option<String>,
    /// `-h|--help`: print the help instead of running.
    pub help: bool,
}
