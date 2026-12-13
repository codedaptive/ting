//! `answer_noting_in_one_state`: a tool's answer read in one state of the index, noting the files a settled answer
//! shows for the tokens-saved baseline.
//! No sibling test: it reads a real store. crates/tessera/tests/tools/tool_tokens_saved_noting.rs proves it.

use std::cell::RefCell;

use ::server_core::protocol::ToolResult;

use crate::printed_files::printed_files;
use crate::settled_files::settled_files;
use tool_support_answers::{one_state_json, one_state_text, read_one_state, OneStateAnswer};
use tool_support_project::IndexedProject;
use tool_support_text::truncate_output;

/// Reads `read` in one state of `project`'s index (`read_one_state`, `judged` as it takes it), each try starting
/// from an empty `noted` list that `read` fills with the files its answer shows, and answers with `one_state_json`
/// when `json`, else `one_state_text`. `files` is replaced, for the tokens-saved baseline (server spec rule 25), with
/// the settled try's noted files only when the read settled on an `Answer` and no overlay layer is behind its base
/// (`settled_files`): all of them for JSON, and for text those whose path the body shows after
/// the output cap (`printed_files` over `truncate_output` of the body). An unsettled read, a failed one and the
/// catch-up guidance print no rows, so they leave `files` empty.
pub fn answer_noting_in_one_state(
    project: &IndexedProject,
    judged: bool,
    json: bool,
    files: &RefCell<Vec<String>>,
    mut read: impl FnMut(&IndexedProject, &mut Vec<String>) -> OneStateAnswer,
) -> ToolResult {
    let mut noted = Vec::new();
    let outcome = read_one_state(project, judged, |p| {
        noted.clear();
        read(p, &mut noted)
    });
    let (outcome, stale) = match outcome {
        Ok(read) => read,
        Err(failure) => {
            files.replace(Vec::new());
            return failure;
        }
    };
    files.replace(settled_files(project, &outcome, |body, _| {
        if json {
            noted
        } else {
            printed_files(&truncate_output(body), &noted)
        }
    }));
    if json {
        one_state_json(outcome, &stale)
    } else {
        one_state_text(outcome, &stale)
    }
}
