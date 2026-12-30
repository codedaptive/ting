//! How done-7 runs and judges one commands.tsv row. A type with no behaviour has no sibling test; read_commands'
//! and judge_command's tests prove how it is read.

/// The class column of commands.tsv.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommandClass {
    /// `same`: run plain, then sandboxed, on the shared fixture; equal exit codes and byte-equal stdout.
    Same,
    /// `exit`: as `same`, but stdout is not compared, since the answer carries a time, pid, size or path.
    Exit,
    /// `fresh`: each side runs on its own copy of the fixture; judged as `exit`.
    Fresh,
    /// `not-run`: never run; judged NOT RUN with the row's reason.
    NotRun,
}
