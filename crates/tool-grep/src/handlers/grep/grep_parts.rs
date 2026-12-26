//! `grep_parts`: the parts of a `grep` answer, read in one state of the index.
//! No sibling test: it reads a real store and the files on disk. The grep rows of
//! crates/tessera/tests/tools/tool_index_state_all.rs and crates/tessera/tests/tools/tool_grep.rs prove it.

use crate::grep::format::format_grep_result;
use crate::grep::format::grep_result_json;
use crate::grep::format::zero_hit_note;
use crate::grep::grep_index;
use crate::grep::result::GrepResult;
use super::pattern_refusal::pattern_refusal;
use ::server_core::protocol::ToolResult;
use ::tool_support::completeness::used_records;
use ::tool_support::folder::{is_outside_index, outside_folder_text};
use ::tool_support::handlers::error_result;
use ::tool_support::handlers::focus::focus_prefixes_of_call;
use ::tool_support::handlers::focus::nothing_in_focus_text;
use ::tool_support::handlers::OneStateAnswer;
use ::tool_support::project::IndexedProject;
use ::tool_support::text_search::{GrepError, GrepOptions};
use serde_json::{Map, Value};

/// What one grep found: its hits, or the sentence that stands for none.
enum Found {
    Hits(GrepResult),
    Note(String),
}

pub(crate) fn grep_parts(project: &IndexedProject, args: &Map<String, Value>, pattern: &str) -> OneStateAnswer {
    let answer = |body: String, tail: String, used| OneStateAnswer::Answer { body, tail, completeness: None, used };
    match search(project, args, pattern) {
        Ok(Found::Hits(result)) => {
            let used = used_records(project, result.groups.iter().map(|group| group.path.as_str()));
            let body = if args.get("json").and_then(Value::as_bool) == Some(true) {
                grep_result_json(&result)
            } else {
                format_grep_result(&result)
            };
            answer(body, String::new(), used)
        }
        Ok(Found::Note(note)) => answer(String::new(), note, Vec::new()),
        Err(GrepError::Pattern(message)) => OneStateAnswer::Failed(ToolResult::text(pattern_refusal(pattern, &message))),
        Err(GrepError::Scope(message)) => {
            let tail = match args.get("in").and_then(Value::as_str) {
                Some(scope) if is_outside_index(project, scope) => outside_folder_text(scope),
                _ => format!("{message}. Pass a repo-relative path prefix that holds indexed files, or omit `in`."),
            };
            answer(String::new(), tail, Vec::new())
        }
        Err(error) => OneStateAnswer::Failed(error_result(&format!(
            "grep failed: {error}. Retry once; if it fails again, grep is unavailable here."
        ))),
    }
}

fn search(project: &IndexedProject, args: &Map<String, Value>, pattern: &str) -> Result<Found, GrepError> {
    let mut options = GrepOptions {
        in_prefix: args.get("in").and_then(Value::as_str).map(str::to_owned),
        fixed: args.get("fixed").and_then(Value::as_bool) == Some(true),
        ignore_case: args.get("ignore_case").and_then(Value::as_bool) == Some(true),
        strict: args.get("strict").and_then(Value::as_bool) == Some(true),
        focus: focus_prefixes_of_call(project, args, true),
        ..Default::default()
    };
    let result = grep_index(project, pattern, &options)?;
    if result.total_hits > 0 || args.get("json").and_then(Value::as_bool) == Some(true) {
        return Ok(Found::Hits(result));
    }
    let Some(prefixes) = options.focus.take() else {
        return Ok(Found::Note(zero_hit_note(&result)));
    };
    // A zero-cap unfocused search counts every hit without freshness or symbol lookups.
    options.max_hits = 0;
    let whole = grep_index(project, pattern, &options)?;
    if whole.truncated.hits > 0 {
        return Ok(Found::Note(nothing_in_focus_text(args, &prefixes)));
    }
    Ok(Found::Note(zero_hit_note(&whole)))
}
