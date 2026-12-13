//! `ContextArgs`: the `context` command's words, parsed and validated.

/// `-p, --path` as given, the task (the operands joined by spaces), whether `--format` asks for JSON, the
/// `--max-nodes` limit (`None`: the retrieval's default) and whether code blocks are included (no `--no-code`).
pub(super) struct ContextArgs {
    pub path: Option<String>,
    pub task: String,
    pub json: bool,
    pub max_nodes: Option<usize>,
    pub include_code: bool,
}
