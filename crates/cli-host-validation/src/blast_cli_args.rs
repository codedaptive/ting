//! `BlastCliArgs`: the parsed `<program> blast` command line (fork blast/index.ts `BlastArgs`, plus the project path).

/// The flags given after `blast`, each as typed (the handler checks the values); `None` or `false` when absent.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct BlastCliArgs {
    pub base: Option<String>,
    pub depth: Option<String>,
    pub format: Option<String>,
    /// `-p|--path`: where the index is looked for, resolved against the working directory.
    pub path: Option<String>,
    pub strict: bool,
    /// The whole stderr line of a flag with no value, or `--strict` given one; parsing stops at it.
    pub error: Option<String>,
}
