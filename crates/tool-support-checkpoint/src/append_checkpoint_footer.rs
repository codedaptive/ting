//! `append_checkpoint_footer`: end a successful answer with its Checkpoint line (fork 4fdda779 checkpoint.ts:415-423).

use ::server_core::protocol::ToolResult;
use serde_json::{Map, Value};

use crate::{format_checkpoint_text, AnswerCheckpoint};

/// Only when a `fresh` wait's checkpoint is given or `checkpoint` is exactly `true`: an error result, or one whose
/// first item is missing or not text, is returned unchanged. The footer ends that first item with `fresh`, or else
/// with what `read` returns; `read` runs only when there is no `fresh` and the footer is appended.
pub fn append_checkpoint_footer(
    mut result: ToolResult,
    args: &Map<String, Value>,
    fresh: Option<AnswerCheckpoint>,
    read: impl FnOnce() -> AnswerCheckpoint,
) -> ToolResult {
    if result.is_error || (fresh.is_none() && args.get("checkpoint") != Some(&Value::Bool(true))) {
        return result;
    }
    let Some(first) = result.content.first_mut().filter(|first| first.kind == "text") else {
        return result;
    };
    first.text = format!("{}\n\n{}", first.text, format_checkpoint_text(&fresh.unwrap_or_else(read)));
    result
}
