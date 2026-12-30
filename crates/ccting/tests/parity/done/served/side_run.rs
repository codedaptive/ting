//! One side's run of a command, as done-7.sh recorded it. A type with no behaviour has no sibling test;
//! judge_command's tests prove how it is read.

/// The exit code, stdout and stderr of one run, plain or under the profile.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SideRun {
    pub code: i32,
    pub stdout: String,
    pub stderr: String,
}
