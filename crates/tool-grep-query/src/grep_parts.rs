//! `grep_parts`: the parts of a `grep` answer, read in one state of the index.

use tool_grep_render::format_grep_result;
use tool_grep_render::grep_result_json;
use tool_grep_render::zero_hit_note;
use tool_grep_index::grep_index;
use tool_grep_index::result::GrepResult;
use super::pattern_refusal::pattern_refusal;
use ::server_core::projects::ProjectHandle;
use ::server_core::protocol::ToolResult;
use ::tool_support::completeness::used_records;
use ::tool_support::folder::{is_outside_folder, outside_folder_text};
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

/// Port of grep-mcp.ts `handleGrepTool`'s answer for `pattern`, as `handle_grep` runs it: the grouped hits are the
/// `body` and their files are the used files (`used_records`). As text the body may be cut; when `json` is true it is
/// the hits object (`grep_result_json`), even with no hit, which is never cut and gains `indexState` and `staleFiles`.
/// No hit in a text answer is the `tail` with an empty body: the focus fallback (`nothing_in_focus_text`) when hits
/// exist only outside the focus, else `zero_hit_note`. An `in` prefix with nothing indexed under it is a `tail` too: `outside_folder_text`
/// when it lies outside a partial folder (`is_outside_folder`), else how to pass a prefix; with `json` that `tail` is
/// answered as the object `message` (`one_state_json`). `handle_grep` checks the pattern before the read; a pattern
/// the search's regex compile still refuses is `Failed` with `pattern_refusal`'s success-shaped text, which names no
/// state. A failed search is `Failed` (`error_result`). The answer has no completeness line of its own.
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
                Some(scope) if is_outside_folder(ProjectHandle::root(project), scope) => outside_folder_text(scope),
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
