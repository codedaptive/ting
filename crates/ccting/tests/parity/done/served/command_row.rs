//! One row of commands.tsv. A type with no behaviour has no sibling test; read_commands' tests prove how it is read.

use super::CommandClass;

/// One command done-7 judges, as commands.tsv gives it; a `-` cell is `None` or no arguments.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandRow {
    /// The row's id, `[a-z0-9-]+`: the evidence folder's name and the verdict's answer.
    pub id: String,
    /// The command word exactly as typed, e.g. `status`, `daemons`, `-V`.
    pub word: String,
    /// How the row is run and judged.
    pub class: CommandClass,
    /// The arguments after the word; `<repo>` in one stands for the fixture root, which done-7.sh fills in.
    pub args: Vec<String>,
    /// The file fed as stdin, relative to done/served/; `None` is /dev/null.
    pub stdin: Option<String>,
    /// A text the unsandboxed stdout must hold, whitespace ignored on both sides, proving the command reached the
    /// index.
    pub expect: Option<String>,
    /// `<repo-relative path>:<line>` of the dispatch arm that routes the word.
    pub site: String,
    /// Why the row is not `same`; required for `exit`, `fresh` and `not-run`.
    pub reason: Option<String>,
}
