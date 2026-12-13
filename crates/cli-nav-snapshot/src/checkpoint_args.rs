//! `CheckpointArgs`: the `checkpoint` command's parsed arguments (fork 4fdda779 extension.ts:25-29).

/// The optional `[path]` operand and the `--fresh`, `-j, --json` and `-h, --help` flags.
pub struct CheckpointArgs {
    pub path: Option<String>,
    pub fresh: bool,
    pub json: bool,
    pub help: bool,
}
