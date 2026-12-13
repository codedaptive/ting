use super::{blast_parts, check_blast, focus_dirs_text, read_blast_args, BlastArgs, BlastFocus};
use repo_state_worktrees::WorktreeIndexMismatch;
use ::server_core::projects::ProjectHandle;
use ::server_core::protocol::ToolResult;
use shared_git::default_vcs;
use ::tool_support::handlers::focus::{focus_prefixes_of_call, SESSION_FOCUS_ARG};
use ::tool_support::handlers::{answer_in_one_state, answer_json_in_one_state};
use ::tool_support::project::IndexedProject;
use serde_json::{Map, Value};

/// Port of extension.ts `blastTool.handle` and blast/index.ts `blastToolHandler`: inputs of the wrong type, a bad
/// value, an unknown base and a directory with no readable diff are all success-shaped guidance, never an error
/// (the fork's "errors teach abandonment"); only a failed store read, other than for a stale layer (`stale_layer_answer`'s guidance), is a tool failure. The report is read in one
/// state of the index (`blast_parts`; SPEC-codegraph-server rules 53 and 54) and ends with a blank line, a
/// `Stale: <path>` line for each file it names that differs on disk, and the `Index:` lines of the state read; a
/// json report carries `indexState` and, when any file is stale, `staleFiles` instead. Refusals before the read (the
/// guidance above) carry none of these. The worktree notice is the caller's (`_mismatch` is unread).
pub fn handle_blast(
    project: &IndexedProject,
    args: &Map<String, Value>,
    _mismatch: Option<&WorktreeIndexMismatch>,
) -> ToolResult {
    let blast_args = match read_blast_args(args) {
        Ok(blast_args) => BlastArgs { focus: focus_of_call(project, args), ..blast_args },
        Err(guidance) => return ToolResult::text(guidance),
    };
    let checked = match check_blast(&default_vcs(), project.root(), &blast_args) {
        Ok(checked) => checked,
        Err(guidance) => return ToolResult::text(guidance),
    };
    let read = |p: &IndexedProject| blast_parts(p, &checked, &blast_args);
    match checked.format {
        "json" => answer_json_in_one_state(project, read),
        _ => answer_in_one_state(project, read),
    }
}

/// The session focus as it applies to this index, or `None` when the session has none. A session with a focus
/// keeps it even when the focus holds the whole index (prefixes `None`): json then carries an empty `outsideFocus`.
fn focus_of_call(project: &IndexedProject, args: &Map<String, Value>) -> Option<BlastFocus> {
    let entries: Vec<String> = args
        .get(SESSION_FOCUS_ARG)
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::to_string)
        .collect();
    if entries.is_empty() {
        return None;
    }
    let prefixes = focus_prefixes_of_call(project, args, false);
    let dirs = focus_dirs_text(prefixes.as_deref().unwrap_or_default(), &entries);
    Some(BlastFocus { prefixes, dirs })
}
